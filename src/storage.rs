use crate::{
    Collection, Event, Fact, FactCitation, Media, Person, Relationship, Repository, ResearchItem,
    Source, StructuredPlace,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: i64,
    pub label: String,
    pub summary: String,
    pub created_at: Option<String>,
    pub applied: bool,
    pub record_count: usize,
}

#[derive(Clone, Debug)]
pub struct PersonMergePreview {
    pub keep: Person,
    pub merge: Person,
    pub fill_fields: Vec<&'static str>,
    pub combine_notes: bool,
    pub relationship_moves: usize,
    pub relationship_coalesces: usize,
    pub relationship_citations: usize,
    pub facts: usize,
    pub fact_citations: usize,
    pub events: usize,
    pub research_items: usize,
    pub media_links: usize,
    pub blockers: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignKeyViolation {
    pub table: String,
    pub rowid: Option<i64>,
    pub parent_table: String,
    pub constraint_index: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatabaseValidationReport {
    pub integrity_messages: Vec<String>,
    pub foreign_key_violations: Vec<ForeignKeyViolation>,
}

impl DatabaseValidationReport {
    pub fn is_clean(&self) -> bool {
        self.integrity_messages == ["ok"] && self.foreign_key_violations.is_empty()
    }
}

pub struct Store {
    pub(crate) connection: Connection,
    pub(crate) database_path: PathBuf,
    pub(crate) last_backup: Option<std::time::Instant>,
    pub(crate) inside_action: bool,
    pub(crate) undo_label: Option<String>,
    pub(crate) redo_label: Option<String>,
    pub(crate) history: Vec<HistoryEntry>,
}

/// Adds a column during a migration only if it is not already present, so a
/// database whose `user_version` lags behind its actual columns (for example
/// a prior upgrade that applied the column but failed before recording the
/// new version) can still be migrated without an "duplicate column" error.
fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    add_column_sql: &str,
) -> rusqlite::Result<()> {
    let exists: bool = connection.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM pragma_table_info('{table}') WHERE name=?1)"),
        [column],
        |row| row.get(0),
    )?;
    if !exists {
        connection.execute_batch(add_column_sql)?;
    }
    Ok(())
}

impl Store {
    /// Open only a recognizable Echelon database; never create one by typo.
    pub fn open_existing(path: &Path) -> rusqlite::Result<Self> {
        if !path.is_file() {
            return Err(rusqlite::Error::InvalidPath(path.to_path_buf()));
        }
        let check = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        check.prepare("SELECT id, name, birth_place FROM person LIMIT 0")?;
        check.prepare("SELECT parent_id, child_id FROM parent_child LIMIT 0")?;
        let version: i64 = check.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > 22 {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Unsupported database version: {version}"
            )));
        }
        drop(check);
        Self::open(path)
    }

    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        }
        let connection = Connection::open(path)?;
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > 22 {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Unsupported database version: {version}"
            )));
        }
        // Preserve the original file before any schema upgrade.
        if version < 22 && path.metadata().is_ok_and(|meta| meta.len() > 0) {
            crate::safety::create_backup(&connection, path)?;
        }
        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS person (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL CHECK (length(trim(name)) > 0),
                birth_place TEXT
             );
             CREATE TABLE IF NOT EXISTS parent_child (
                parent_id INTEGER NOT NULL REFERENCES person(id),
                child_id INTEGER NOT NULL REFERENCES person(id),
                PRIMARY KEY (parent_id, child_id),
                CHECK (parent_id <> child_id)
             );",
        )?;
        if version == 0 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 ALTER TABLE person ADD COLUMN birth_date TEXT;
                 ALTER TABLE person ADD COLUMN death_date TEXT;
                 ALTER TABLE person ADD COLUMN death_place TEXT;
                 PRAGMA user_version = 1;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 2 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE alias (
                    person_id INTEGER NOT NULL REFERENCES person(id),
                    value TEXT NOT NULL CHECK (length(trim(value)) > 0),
                    PRIMARY KEY (person_id, value)
                 );
                 PRAGMA user_version = 2;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 3 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 ALTER TABLE person ADD COLUMN sex TEXT;
                 PRAGMA user_version = 3;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 4 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE source (
                    id INTEGER PRIMARY KEY,
                    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
                    detail TEXT
                 );
                 CREATE TABLE event (
                    id INTEGER PRIMARY KEY,
                    kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
                    person_id INTEGER NOT NULL REFERENCES person(id),
                    partner_id INTEGER REFERENCES person(id),
                    date TEXT,
                    place TEXT,
                    source_id INTEGER REFERENCES source(id),
                    CHECK (partner_id IS NULL OR partner_id <> person_id)
                 );
                 PRAGMA user_version = 4;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 7 {
            let has_favorite: bool = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('person') WHERE name='favorite')",
                [],
                |row| row.get(0),
            )?;
            connection
                .execute_batch(if has_favorite {
                    "PRAGMA user_version = 7;"
                } else {
                    "BEGIN IMMEDIATE;
                         ALTER TABLE person ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0;
                         PRAGMA user_version = 7;
                         COMMIT;"
                })
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 8 {
            let has_notes: bool = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('person') WHERE name='notes')",
                [],
                |row| row.get(0),
            )?;
            connection
                .execute_batch(if has_notes {
                    "PRAGMA user_version = 8;"
                } else {
                    "BEGIN IMMEDIATE;
                 ALTER TABLE person ADD COLUMN notes TEXT;
                 PRAGMA user_version = 8;
                 COMMIT;"
                })
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 9 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE IF NOT EXISTS research_item (
                    id INTEGER PRIMARY KEY,
                    person_id INTEGER NOT NULL REFERENCES person(id) ON DELETE CASCADE,
                    text TEXT NOT NULL CHECK (length(trim(text)) > 0),
                    done INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1))
                 );
                 PRAGMA user_version = 9;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 10 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE IF NOT EXISTS fact (
                    id INTEGER PRIMARY KEY,
                    person_id INTEGER NOT NULL REFERENCES person(id) ON DELETE CASCADE,
                    kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
                    value TEXT,
                    date TEXT,
                    place TEXT,
                    note TEXT
                 );
                 CREATE TABLE IF NOT EXISTS fact_source (
                    fact_id INTEGER NOT NULL REFERENCES fact(id) ON DELETE CASCADE,
                    source_id INTEGER NOT NULL REFERENCES source(id) ON DELETE CASCADE,
                    detail TEXT,
                    PRIMARY KEY (fact_id, source_id)
                 );
                 PRAGMA user_version = 10;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 11 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                for (column, add_sql) in [
                    (
                        "source_type",
                        "ALTER TABLE source ADD COLUMN source_type TEXT;",
                    ),
                    ("creator", "ALTER TABLE source ADD COLUMN creator TEXT;"),
                    (
                        "publication",
                        "ALTER TABLE source ADD COLUMN publication TEXT;",
                    ),
                    (
                        "repository",
                        "ALTER TABLE source ADD COLUMN repository TEXT;",
                    ),
                    (
                        "source_date",
                        "ALTER TABLE source ADD COLUMN source_date TEXT;",
                    ),
                    (
                        "transcription",
                        "ALTER TABLE source ADD COLUMN transcription TEXT;",
                    ),
                    (
                        "research_notes",
                        "ALTER TABLE source ADD COLUMN research_notes TEXT;",
                    ),
                ] {
                    ensure_column(&connection, "source", column, add_sql)?;
                }
                connection.execute_batch("PRAGMA user_version = 11; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 12 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "fact",
                    "status",
                    "ALTER TABLE fact ADD COLUMN status TEXT NOT NULL DEFAULT 'Working'
                        CHECK (status IN ('Working','Supported','Disputed','Rejected'));",
                )?;
                connection.execute_batch("PRAGMA user_version = 12; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 13 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "fact",
                    "date_qualifier",
                    "ALTER TABLE fact ADD COLUMN date_qualifier TEXT NOT NULL DEFAULT 'Exact'
                        CHECK (date_qualifier IN ('Exact','About','Before','After','Between','Year only'));",
                )?;
                connection.execute_batch("PRAGMA user_version = 13; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 14 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                 CREATE TABLE IF NOT EXISTS fact_place (
                    fact_id INTEGER PRIMARY KEY REFERENCES fact(id) ON DELETE CASCADE,
                    locality TEXT,
                    region TEXT,
                    country TEXT,
                    latitude REAL CHECK (latitude IS NULL OR latitude BETWEEN -90 AND 90),
                    longitude REAL CHECK (longitude IS NULL OR longitude BETWEEN -180 AND 180)
                 );
                 PRAGMA user_version = 14;
                 COMMIT;",
                )
                .or_else(|error| {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                })?;
        }
        if version < 15 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "source",
                    "quality",
                    "ALTER TABLE source ADD COLUMN quality TEXT
                        CHECK (quality IS NULL OR quality IN ('Original','Derivative','Authored','Uncertain'));",
                )?;
                connection.execute_batch("PRAGMA user_version = 15; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 16 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "parent_child",
                    "relationship_type",
                    "ALTER TABLE parent_child ADD COLUMN relationship_type TEXT NOT NULL DEFAULT 'Biological'
                        CHECK (relationship_type IN ('Biological','Adoptive','Step','Foster','Guardian','Other'));",
                )?;
                connection.execute_batch("PRAGMA user_version = 16; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 17 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "parent_child",
                    "date",
                    "ALTER TABLE parent_child ADD COLUMN date TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "parent_child",
                    "place",
                    "ALTER TABLE parent_child ADD COLUMN place TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "parent_child",
                    "note",
                    "ALTER TABLE parent_child ADD COLUMN note TEXT;",
                )?;
                connection.execute_batch(
                    "CREATE TABLE IF NOT EXISTS parent_child_source (
                        parent_id INTEGER NOT NULL,
                        child_id INTEGER NOT NULL,
                        source_id INTEGER NOT NULL REFERENCES source(id) ON DELETE CASCADE,
                        detail TEXT,
                        PRIMARY KEY (parent_id, child_id, source_id),
                        FOREIGN KEY (parent_id, child_id) REFERENCES parent_child(parent_id, child_id) ON DELETE CASCADE
                    );",
                )?;
                connection.execute_batch("PRAGMA user_version = 17; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 18 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "event",
                    "partnership_type",
                    "ALTER TABLE event ADD COLUMN partnership_type TEXT
                        CHECK (partnership_type IS NULL OR partnership_type IN
                            ('Marriage','Civil union','Religious union','Informal','Unknown'));",
                )?;
                connection.execute_batch("PRAGMA user_version = 18; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 19 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                connection.execute_batch(
                    "CREATE TABLE IF NOT EXISTS repository (
                        id INTEGER PRIMARY KEY,
                        name TEXT NOT NULL CHECK (length(trim(name)) > 0),
                        address TEXT,
                        url TEXT,
                        contact TEXT,
                        notes TEXT
                     );
                     CREATE TABLE IF NOT EXISTS collection (
                        id INTEGER PRIMARY KEY,
                        repository_id INTEGER REFERENCES repository(id),
                        name TEXT NOT NULL CHECK (length(trim(name)) > 0),
                        description TEXT
                     );",
                )?;
                ensure_column(
                    &connection,
                    "source",
                    "repository_id",
                    "ALTER TABLE source ADD COLUMN repository_id INTEGER REFERENCES repository(id);",
                )?;
                ensure_column(
                    &connection,
                    "source",
                    "collection_id",
                    "ALTER TABLE source ADD COLUMN collection_id INTEGER REFERENCES collection(id);",
                )?;
                connection.execute_batch("PRAGMA user_version = 19; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 20 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                ensure_column(
                    &connection,
                    "research_item",
                    "priority",
                    "ALTER TABLE research_item ADD COLUMN priority TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "research_item",
                    "due_date",
                    "ALTER TABLE research_item ADD COLUMN due_date TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "research_item",
                    "completion_note",
                    "ALTER TABLE research_item ADD COLUMN completion_note TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "research_item",
                    "related_person_id",
                    "ALTER TABLE research_item ADD COLUMN related_person_id INTEGER REFERENCES person(id);",
                )?;
                ensure_column(
                    &connection,
                    "research_item",
                    "place",
                    "ALTER TABLE research_item ADD COLUMN place TEXT;",
                )?;
                ensure_column(
                    &connection,
                    "research_item",
                    "source_id",
                    "ALTER TABLE research_item ADD COLUMN source_id INTEGER REFERENCES source(id);",
                )?;
                connection.execute_batch("PRAGMA user_version = 20; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 21 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                connection.execute_batch(
                    "CREATE TABLE IF NOT EXISTS media (
                        id INTEGER PRIMARY KEY,
                        path TEXT NOT NULL CHECK (length(trim(path)) > 0),
                        kind TEXT NOT NULL CHECK (kind IN ('Image', 'Document', 'Audio', 'Video')),
                        caption TEXT,
                        media_date TEXT,
                        place TEXT,
                        source_id INTEGER REFERENCES source(id),
                        notes TEXT
                     );
                     CREATE TABLE IF NOT EXISTS media_person (
                        media_id INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
                        person_id INTEGER NOT NULL REFERENCES person(id) ON DELETE CASCADE,
                        PRIMARY KEY (media_id, person_id)
                     );",
                )?;
                connection.execute_batch("PRAGMA user_version = 21; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        if version < 22 {
            (|| -> rusqlite::Result<()> {
                connection.execute_batch("BEGIN IMMEDIATE;")?;
                connection.execute_batch(
                    "CREATE TABLE IF NOT EXISTS gedcom_opaque_record (
                        id INTEGER PRIMARY KEY,
                        record_text TEXT NOT NULL UNIQUE
                     );",
                )?;
                connection.execute_batch("PRAGMA user_version = 22; COMMIT;")
            })()
            .or_else(|error| {
                let _ = connection.execute_batch("ROLLBACK;");
                Err(error)
            })?;
        }
        crate::safety::initialize_history(&connection)?;
        let mut store = Self {
            connection,
            database_path: path.canonicalize().unwrap_or_else(|_| path.to_path_buf()),
            last_backup: None,
            inside_action: false,
            undo_label: None,
            redo_label: None,
            history: Vec::new(),
        };
        store.refresh_history()?;
        Ok(store)
    }

    pub fn add_person(&mut self, name: &str, place: Option<&str>) -> rusqlite::Result<Person> {
        self.edit("Add person", |store| {
            store.connection.execute(
                "INSERT INTO person(name, birth_place) VALUES (?1, ?2)",
                params![name.trim(), place.map(str::trim).filter(|p| !p.is_empty())],
            )?;
            Ok(Person {
                id: format!("I{}", store.connection.last_insert_rowid()),
                name: name.trim().to_owned(),
                aliases: Vec::new(),
                sex: None,
                birth_place: place
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(str::to_owned),
                birth_date: None,
                death_date: None,
                death_place: None,
                favorite: false,
                notes: None,
                research_items: Vec::new(),
                fact_texts: Vec::new(),
            })
        })
    }

    pub fn update_profile(
        &mut self,
        id: &str,
        name: &str,
        sex: Option<&str>,
        birth_place: Option<&str>,
        birth_date: Option<&str>,
        death_date: Option<&str>,
        death_place: Option<&str>,
    ) -> rusqlite::Result<Person> {
        self.edit("Edit person", |store| {
        let db_id = parse_id(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Name cannot be empty".into(),
            ));
        }
        let updated = store.connection.execute(
            "UPDATE person SET name = ?1, sex = ?2, birth_place = ?3, birth_date = ?4, death_date = ?5, death_place = ?6 WHERE id = ?7",
            params![name, clean_optional(sex), clean_optional(birth_place), clean_optional(birth_date), clean_optional(death_date), clean_optional(death_place), db_id],
        )?;
        if updated != 1 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        store.load_people()?
            .into_iter()
            .find(|p| p.id == id)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)

        })
    }

    pub fn remove_parent(&mut self, parent: &str, child: &str) -> rusqlite::Result<()> {
        self.edit("Unlink parent", |store| {
            let removed = store.connection.execute(
                "DELETE FROM parent_child WHERE parent_id = ?1 AND child_id = ?2",
                params![parse_id(parent)?, parse_id(child)?],
            )?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    /// Permanently delete a person along with their aliases and every
    /// parent/child link they are part of. Atomic: nothing changes unless the
    /// person existed and the whole deletion succeeds.
    pub fn delete_person(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Delete person", |store| {
            let db_id = parse_id(id)?;
            let tx = store.connection.savepoint()?;
            tx.execute(
                "DELETE FROM event WHERE person_id = ?1 OR partner_id = ?1",
                params![db_id],
            )?;
            tx.execute(
                "DELETE FROM parent_child WHERE parent_id = ?1 OR child_id = ?1",
                params![db_id],
            )?;
            tx.execute("DELETE FROM alias WHERE person_id = ?1", params![db_id])?;
            tx.execute(
                "UPDATE research_item SET related_person_id = NULL WHERE related_person_id = ?1",
                params![db_id],
            )?;
            let removed = tx.execute("DELETE FROM person WHERE id = ?1", params![db_id])?;
            if removed != 1 {
                // Dropping `tx` without commit rolls back the link/alias deletes.
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn preview_person_merge(
        &self,
        keep_id: &str,
        merge_id: &str,
    ) -> rusqlite::Result<PersonMergePreview> {
        let keep_id_num = parse_id(keep_id)?;
        let merge_id_num = parse_id(merge_id)?;
        if keep_id_num == merge_id_num {
            return Err(rusqlite::Error::InvalidParameterName(
                "Choose two different people to compare".into(),
            ));
        }
        let people = self.load_people()?;
        let keep = people
            .iter()
            .find(|person| person.id == keep_id)
            .cloned()
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        let merge = people
            .iter()
            .find(|person| person.id == merge_id)
            .cloned()
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        let person_name = |id: &str| {
            people
                .iter()
                .find(|person| person.id == id)
                .map(|person| person.name.clone())
                .unwrap_or_else(|| id.to_owned())
        };
        let present =
            |value: &Option<String>| value.as_deref().is_some_and(|v| !v.trim().is_empty());
        let fields = [
            ("sex", &keep.sex, &merge.sex),
            ("birth date", &keep.birth_date, &merge.birth_date),
            ("birth place", &keep.birth_place, &merge.birth_place),
            ("death date", &keep.death_date, &merge.death_date),
            ("death place", &keep.death_place, &merge.death_place),
        ];
        let fill_fields = fields
            .iter()
            .filter_map(|(label, destination, source)| {
                (!present(destination) && present(source)).then_some(*label)
            })
            .collect();
        let combine_notes = present(&keep.notes)
            && present(&merge.notes)
            && keep.notes.as_deref() != merge.notes.as_deref();
        let mut blockers = Vec::new();
        let all_relationships = self.load_relationships()?;
        let hypothetical_links = self
            .all_links()?
            .into_iter()
            .map(|(parent, child)| {
                (
                    if parent == merge_id {
                        keep_id.to_owned()
                    } else {
                        parent
                    },
                    if child == merge_id {
                        keep_id.to_owned()
                    } else {
                        child
                    },
                )
            })
            .collect::<Vec<_>>();
        if crate::validation::check(&people, &hypothetical_links, &[], &[])
            .iter()
            .any(|issue| issue.kind == crate::validation::IssueKind::Cycle)
        {
            blockers.push("Merging would create or preserve a parent-child cycle.".into());
        }
        let mut relationship_moves = 0;
        let mut relationship_coalesces = 0;
        let mut relationship_citations = 0;
        for source in all_relationships.iter().filter(|relationship| {
            relationship.parent == merge_id || relationship.child == merge_id
        }) {
            let parent = if source.parent == merge_id {
                keep_id
            } else {
                &source.parent
            };
            let child = if source.child == merge_id {
                keep_id
            } else {
                &source.child
            };
            if parent == child {
                blockers.push(format!(
                    "Merging would create a self relationship for {}.",
                    keep.name
                ));
                continue;
            }
            let source_detail = self.relationship(&source.parent, &source.child)?;
            relationship_citations += source_detail.citations.len();
            if let Some(existing) = all_relationships
                .iter()
                .find(|relationship| relationship.parent == parent && relationship.child == child)
            {
                relationship_coalesces += 1;
                let existing_detail = self.relationship(&existing.parent, &existing.child)?;
                if existing_detail.relationship_type != source_detail.relationship_type
                    || existing_detail.date != source_detail.date
                    || existing_detail.place != source_detail.place
                    || existing_detail.note != source_detail.note
                {
                    blockers.push(format!(
                        "The relationship between {} and {} has different recorded details.",
                        person_name(parent),
                        person_name(child)
                    ));
                }
                for citation in &source_detail.citations {
                    if let Some(other) = existing_detail
                        .citations
                        .iter()
                        .find(|other| other.source == citation.source)
                        && other.detail != citation.detail
                    {
                        blockers.push(format!(
                            "The relationship citation to {} has different page details.",
                            citation.source
                        ));
                    }
                }
            } else {
                relationship_moves += 1;
            }
        }
        let has_self_partnership: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM event WHERE (person_id=?1 AND partner_id=?2) OR (person_id=?2 AND partner_id=?1))",
            params![keep_id_num, merge_id_num],
            |row| row.get(0),
        )?;
        if has_self_partnership {
            blockers.push("These people are already linked as partners; merging would create a person partnered with themself.".into());
        }
        let count = |sql: &str| {
            self.connection
                .query_row(sql, params![merge_id_num], |row| row.get::<_, i64>(0))
                .map(|value| value as usize)
        };
        Ok(PersonMergePreview {
            keep,
            merge,
            fill_fields,
            combine_notes,
            relationship_moves,
            relationship_coalesces,
            relationship_citations,
            facts: count("SELECT count(*) FROM fact WHERE person_id=?1")?,
            fact_citations: count(
                "SELECT count(*) FROM fact_source fs JOIN fact f ON f.id=fs.fact_id WHERE f.person_id=?1",
            )?,
            events: count("SELECT count(*) FROM event WHERE person_id=?1 OR partner_id=?1")?,
            research_items: count(
                "SELECT count(*) FROM research_item WHERE person_id=?1 OR related_person_id=?1",
            )?,
            media_links: count("SELECT count(*) FROM media_person WHERE person_id=?1")?,
            blockers,
        })
    }

    /// Merge one person into another as one undoable database action.
    /// Conflicting parent-child details or a self-link block the merge.
    pub fn merge_person(&mut self, keep_id: &str, merge_id: &str) -> rusqlite::Result<()> {
        self.edit("Merge people", |store| {
            let preview = store.preview_person_merge(keep_id, merge_id)?;
            if let Some(blocker) = preview.blockers.first() {
                return Err(rusqlite::Error::InvalidParameterName(blocker.clone()));
            }
            let keep = parse_id(keep_id)?;
            let merge = parse_id(merge_id)?;
            let tx = store.connection.savepoint()?;
            let relationships = tx
                .prepare("SELECT parent_id, child_id, relationship_type, date, place, note FROM parent_child WHERE parent_id=?1 OR child_id=?1 ORDER BY parent_id, child_id")?
                .query_map([merge], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, String>(2)?, row.get::<_, Option<String>>(3)?, row.get::<_, Option<String>>(4)?, row.get::<_, Option<String>>(5)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut citations = Vec::new();
            for (parent, child, _, _, _, _) in &relationships {
                let mut statement = tx.prepare("SELECT source_id, detail FROM parent_child_source WHERE parent_id=?1 AND child_id=?2")?;
                citations.extend(statement.query_map(params![parent, child], |row| Ok((*parent, *child, row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?);
            }
            tx.execute("DELETE FROM parent_child WHERE parent_id=?1 OR child_id=?1", [merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move family links: {error}")))?;
            for (old_parent, old_child, relationship_type, date, place, note) in relationships {
                let parent = if old_parent == merge { keep } else { old_parent };
                let child = if old_child == merge { keep } else { old_child };
                let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM parent_child WHERE parent_id=?1 AND child_id=?2)", params![parent, child], |row| row.get(0))?;
                if !exists {
                    tx.execute("INSERT INTO parent_child(parent_id, child_id, relationship_type, date, place, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![parent, child, relationship_type, date, place, note]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move family link: {error}")))?;
                }
            }
            for (old_parent, old_child, source, detail) in citations {
                let parent = if old_parent == merge { keep } else { old_parent };
                let child = if old_child == merge { keep } else { old_child };
                tx.execute("INSERT OR IGNORE INTO parent_child_source(parent_id, child_id, source_id, detail) VALUES (?1, ?2, ?3, ?4)", params![parent, child, source, detail]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move relationship citation: {error}")))?;
            }
            tx.execute("UPDATE event SET person_id=?1 WHERE person_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move events: {error}")))?;
            tx.execute("UPDATE event SET partner_id=?1 WHERE partner_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move partnerships: {error}")))?;
            tx.execute("UPDATE fact SET person_id=?1 WHERE person_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move facts: {error}")))?;
            tx.execute("UPDATE research_item SET person_id=?1 WHERE person_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move research tasks: {error}")))?;
            tx.execute("UPDATE research_item SET related_person_id=?1 WHERE related_person_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move related-person references: {error}")))?;
            tx.execute("INSERT OR IGNORE INTO media_person(media_id, person_id) SELECT media_id, ?1 FROM media_person WHERE person_id=?2", params![keep, merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not move media links: {error}")))?;
            tx.execute("DELETE FROM media_person WHERE person_id=?1", [merge])?;
            tx.execute("INSERT OR IGNORE INTO alias(person_id, value) SELECT ?1, value FROM alias WHERE person_id=?2 AND lower(trim(value)) <> lower(trim((SELECT name FROM person WHERE id=?1)))", params![keep, merge])?;
            let merge_person = tx.query_row("SELECT name, sex, birth_date, birth_place, death_date, death_place, favorite, notes FROM person WHERE id=?1", [merge], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, Option<String>>(2)?, row.get::<_, Option<String>>(3)?, row.get::<_, Option<String>>(4)?, row.get::<_, Option<String>>(5)?, row.get::<_, bool>(6)?, row.get::<_, Option<String>>(7)?)))?;
            if !merge_person.0.trim().eq_ignore_ascii_case(&preview.keep.name) {
                tx.execute("INSERT OR IGNORE INTO alias(person_id, value) VALUES (?1, ?2)", params![keep, merge_person.0])?;
            }
            tx.execute("UPDATE person SET sex=COALESCE(NULLIF(trim(sex),''), ?1), birth_date=COALESCE(NULLIF(trim(birth_date),''), ?2), birth_place=COALESCE(NULLIF(trim(birth_place),''), ?3), death_date=COALESCE(NULLIF(trim(death_date),''), ?4), death_place=COALESCE(NULLIF(trim(death_place),''), ?5), favorite=MAX(favorite, ?6), notes=CASE WHEN NULLIF(trim(notes),'') IS NULL THEN ?7 WHEN NULLIF(trim(?7),'') IS NULL OR notes=?7 THEN notes ELSE notes || char(10) || char(10) || ?7 END WHERE id=?8", params![merge_person.1, merge_person.2, merge_person.3, merge_person.4, merge_person.5, merge_person.6, merge_person.7, keep])?;
            tx.execute("DELETE FROM alias WHERE person_id=?1", [merge])?;
            tx.execute("DELETE FROM person WHERE id=?1", [merge]).map_err(|error| rusqlite::Error::InvalidParameterName(format!("Could not remove merged person: {error}")))?;
            tx.commit()?;
            Ok(())
        })
    }

    pub fn validate_database(&self) -> rusqlite::Result<DatabaseValidationReport> {
        database_validation_report(&self.connection)
    }

    /// Make the supported safe reference repairs after taking a full snapshot.
    /// Corrupt SQLite pages and unknown FK shapes are reported without edits.
    pub fn repair_database_references(&mut self) -> rusqlite::Result<PathBuf> {
        let backup = self.backup_now()?;
        let before = self.validate_database()?;
        if before.integrity_messages != ["ok"] {
            return Err(rusqlite::Error::InvalidParameterName(
                "SQLite integrity check failed; the database was not repaired. The backup was retained.".into(),
            ));
        }
        if before.foreign_key_violations.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "No broken references were found to repair. The backup was retained.".into(),
            ));
        }
        const REPAIRABLE: [&str; 10] = [
            "alias",
            "parent_child",
            "parent_child_source",
            "event",
            "fact",
            "fact_source",
            "fact_place",
            "research_item",
            "source",
            "collection",
        ];
        let unsupported = before
            .foreign_key_violations
            .iter()
            .filter(|violation| {
                !REPAIRABLE.contains(&violation.table.as_str())
                    && violation.table != "media"
                    && violation.table != "media_person"
            })
            .map(|violation| violation.table.clone())
            .collect::<std::collections::BTreeSet<_>>();
        if !unsupported.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Repair is not available for foreign-key violations in: {}. The backup was retained and no changes were made.",
                unsupported.into_iter().collect::<Vec<_>>().join(", ")
            )));
        }

        let tx = self.connection.savepoint()?;
        tx.execute_batch(
            "DELETE FROM alias WHERE NOT EXISTS (SELECT 1 FROM person WHERE person.id=alias.person_id);
             DELETE FROM parent_child
             WHERE NOT EXISTS (SELECT 1 FROM person WHERE person.id=parent_child.parent_id)
                OR NOT EXISTS (SELECT 1 FROM person WHERE person.id=parent_child.child_id);
             DELETE FROM event WHERE NOT EXISTS (SELECT 1 FROM person WHERE person.id=event.person_id);
             UPDATE event SET partner_id=NULL WHERE partner_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM person WHERE person.id=event.partner_id);
             UPDATE event SET source_id=NULL WHERE source_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM source WHERE source.id=event.source_id);
             DELETE FROM fact WHERE NOT EXISTS (SELECT 1 FROM person WHERE person.id=fact.person_id);
             DELETE FROM research_item WHERE NOT EXISTS (SELECT 1 FROM person WHERE person.id=research_item.person_id);
             UPDATE research_item SET related_person_id=NULL WHERE related_person_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM person WHERE person.id=research_item.related_person_id);
             UPDATE research_item SET source_id=NULL WHERE source_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM source WHERE source.id=research_item.source_id);
             UPDATE source SET repository_id=NULL WHERE repository_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM repository WHERE repository.id=source.repository_id);
             UPDATE source SET collection_id=NULL WHERE collection_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM collection WHERE collection.id=source.collection_id);
             UPDATE collection SET repository_id=NULL WHERE repository_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM repository WHERE repository.id=collection.repository_id);
             UPDATE media SET source_id=NULL WHERE source_id IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM source WHERE source.id=media.source_id);
             DELETE FROM media_person
             WHERE NOT EXISTS (SELECT 1 FROM media WHERE media.id=media_person.media_id)
                OR NOT EXISTS (SELECT 1 FROM person WHERE person.id=media_person.person_id);
             DELETE FROM fact_source
             WHERE NOT EXISTS (SELECT 1 FROM fact WHERE fact.id=fact_source.fact_id)
                OR NOT EXISTS (SELECT 1 FROM source WHERE source.id=fact_source.source_id);
             DELETE FROM fact_place
             WHERE NOT EXISTS (SELECT 1 FROM fact WHERE fact.id=fact_place.fact_id);
             DELETE FROM parent_child_source
             WHERE NOT EXISTS (SELECT 1 FROM parent_child WHERE parent_child.parent_id=parent_child_source.parent_id AND parent_child.child_id=parent_child_source.child_id)
                OR NOT EXISTS (SELECT 1 FROM source WHERE source.id=parent_child_source.source_id);",
        )?;
        let after = database_validation_report(&tx)?;
        if after.integrity_messages != ["ok"] || !after.foreign_key_violations.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Safe repairs did not clear every database error; all repair changes were rolled back and the backup was retained.".into(),
            ));
        }
        tx.commit()?;
        Ok(backup)
    }

    /// Import a parsed GEDCOM tree into this database in one transaction.
    ///
    /// Every INDI becomes a new person (fresh ids are assigned; GEDCOM xrefs are
    /// NOT reused as Echelon ids), aliases are carried over, and each
    /// parent/child link is recreated between the newly inserted people. The
    /// whole import is atomic: on any error nothing is written. Returns the
    /// number of people imported. People with no usable name are stored as
    /// "Unknown"; self-links and duplicate links are skipped.
    pub fn import_gedcom(&mut self, tree: &crate::gedcom::GedcomTree) -> rusqlite::Result<usize> {
        self.import_gedcom_filtered(tree, None)
    }

    /// Import only the people in `tree` whose GEDCOM xref is in `keep`,
    /// along with every relationship, partnership, event, fact, and media
    /// link that resolves against that subset; a record that refers to an
    /// excluded person is skipped the same way one that refers to an
    /// unresolvable xref already is. Returns the number of people imported.
    pub fn import_gedcom_selected(
        &mut self,
        tree: &crate::gedcom::GedcomTree,
        keep: &std::collections::HashSet<String>,
    ) -> rusqlite::Result<usize> {
        self.import_gedcom_filtered(tree, Some(keep))
    }

    fn import_gedcom_filtered(
        &mut self,
        tree: &crate::gedcom::GedcomTree,
        keep: Option<&std::collections::HashSet<String>>,
    ) -> rusqlite::Result<usize> {
        self.edit("Import GEDCOM", |store| {
        let tx = store.connection.savepoint()?;
        let mut id_of: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::with_capacity(tree.people.len());
        let mut source_id_of: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::with_capacity(tree.sources.len());
        let mut repository_id_of: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::with_capacity(tree.repositories.len());
        let mut collection_id_of: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::with_capacity(tree.collections.len());
        for person in &tree.people {
            if let Some(keep) = keep {
                if !keep.contains(&person.xref) {
                    continue;
                }
            }
            let name = person.name.trim();
            let name = if name.is_empty() { "Unknown" } else { name };
            tx.execute(
                "INSERT INTO person(name, birth_place, birth_date, death_date, death_place, sex, notes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    name,
                    clean_optional(person.birth_place.as_deref()),
                    clean_optional(person.birth_date.as_deref()),
                    clean_optional(person.death_date.as_deref()),
                    clean_optional(person.death_place.as_deref()),
                    clean_optional(person.sex.as_deref()),
                    clean_optional(person.notes.as_deref()),
                ],
            )?;
            let new_id = tx.last_insert_rowid();
            id_of.insert(person.xref.as_str(), new_id);
            for alias in &person.aliases {
                let alias = alias.trim();
                if !alias.is_empty() {
                    tx.execute(
                        "INSERT OR IGNORE INTO alias(person_id, value) VALUES (?1, ?2)",
                        params![new_id, alias],
                    )?;
                }
            }
        }
        let relationship_type_of: std::collections::HashMap<(&str, &str), &str> = tree
            .relationship_types
            .iter()
            .map(|(parent, child, kind)| {
                (
                    (parent.as_str(), child.as_str()),
                    crate::gedcom::normalize_relationship_type(kind),
                )
            })
            .collect();
        for (parent_xref, child_xref) in &tree.links {
            if let (Some(&parent_id), Some(&child_id)) = (
                id_of.get(parent_xref.as_str()),
                id_of.get(child_xref.as_str()),
            ) {
                if parent_id != child_id {
                    let relationship_type = relationship_type_of
                        .get(&(parent_xref.as_str(), child_xref.as_str()))
                        .copied()
                        .unwrap_or("Biological");
                    tx.execute(
                        "INSERT OR IGNORE INTO parent_child(parent_id, child_id, relationship_type) VALUES (?1, ?2, ?3)",
                        params![parent_id, child_id, relationship_type],
                    )?;
                }
            }
        }
        for repository in &tree.repositories {
            tx.execute(
                "INSERT INTO repository(name, address, url, contact, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![if repository.name.trim().is_empty() { "Unnamed repository" } else { repository.name.trim() }, clean_optional(repository.address.as_deref()), clean_optional(repository.url.as_deref()), clean_optional(repository.contact.as_deref()), clean_optional(repository.notes.as_deref())],
            )?;
            repository_id_of.insert(repository.xref.as_str(), tx.last_insert_rowid());
        }
        for collection in &tree.collections {
            let repository_id = collection.repository_xref.as_deref().and_then(|xref| repository_id_of.get(xref).copied());
            tx.execute(
                "INSERT INTO collection(repository_id, name, description) VALUES (?1, ?2, ?3)",
                params![repository_id, if collection.name.trim().is_empty() { "Unnamed collection" } else { collection.name.trim() }, clean_optional(collection.description.as_deref())],
            )?;
            collection_id_of.insert(collection.xref.as_str(), tx.last_insert_rowid());
        }
        for source in &tree.sources {
            let repository_id = source.repository_xref.as_deref().and_then(|xref| repository_id_of.get(xref).copied());
            let mut collection_id = source.collection_xref.as_deref().and_then(|xref| collection_id_of.get(xref).copied());
            if collection_id.is_none() {
                if let (Some(repository_id), Some(name)) = (repository_id, source.collection_name.as_deref().map(str::trim).filter(|name| !name.is_empty())) {
                    tx.execute("INSERT INTO collection(repository_id, name, description) VALUES (?1, ?2, ?3)", params![repository_id, name, clean_optional(source.collection_description.as_deref())])?;
                    collection_id = Some(tx.last_insert_rowid());
                }
            }
            tx.execute(
                "INSERT INTO source(title, detail, source_type, creator, publication, repository, source_date, transcription, research_notes, quality, repository_id, collection_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    if source.title.trim().is_empty() { "Untitled source" } else { source.title.trim() },
                    clean_optional(source.detail.as_deref()),
                    clean_optional(source.source_type.as_deref()),
                    clean_optional(source.creator.as_deref()),
                    clean_optional(source.publication.as_deref()),
                    clean_optional(source.repository.as_deref()),
                    clean_optional(source.source_date.as_deref()),
                    clean_optional(source.transcription.as_deref()),
                    clean_optional(source.research_notes.as_deref()),
                    clean_optional(source.quality.as_deref()),
                    repository_id,
                    collection_id,
                ],
            )?;
            let source_id = tx.last_insert_rowid();
            source_id_of.insert(source.xref.as_str(), source_id);
        }
        for marriage in &tree.marriages {
            if let (Some(&person), Some(&partner)) = (
                id_of.get(marriage.first.as_str()),
                id_of.get(marriage.second.as_str()),
            ) {
                if person != partner {
                    let source_id = marriage.source.as_deref().and_then(|xref| source_id_of.get(xref).copied());
                    let partnership_type = marriage
                        .partnership_type
                        .as_deref()
                        .map(crate::gedcom::normalize_partnership_type)
                        .unwrap_or("Marriage");
                    tx.execute(
                        "INSERT INTO event(kind, person_id, partner_id, date, place, source_id, partnership_type) VALUES ('Marriage', ?1, ?2, ?3, ?4, ?5, ?6)",
                        params![person, partner, clean_optional(marriage.date.as_deref()), clean_optional(marriage.place.as_deref()), source_id, partnership_type],
                    )?;
                }
            }
        }
        for event in &tree.events {
            if let Some(&person_id) = id_of.get(event.person.as_str()) {
                let partner_id = event.partner.as_deref().and_then(|xref| id_of.get(xref).copied()).filter(|id| *id != person_id);
                let source_id = event.source.as_deref().and_then(|xref| source_id_of.get(xref).copied());
                tx.execute(
                    "INSERT INTO event(kind, person_id, partner_id, date, place, source_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![event.kind.trim(), person_id, partner_id, clean_optional(event.date.as_deref()), clean_optional(event.place.as_deref()), source_id],
                )?;
            }
        }
        for fact in &tree.facts {
            let Some(&person_id) = id_of.get(fact.person.as_str()) else {
                continue;
            };
            let kind = fact.kind.trim();
            if kind.is_empty() {
                continue;
            }
            let status = crate::gedcom::normalize_fact_status(fact.status.as_deref().unwrap_or(""));
            tx.execute(
                "INSERT INTO fact(person_id,kind,value,date,place,note,status,date_qualifier) VALUES (?1,?2,?3,?4,?5,?6,?7,'Exact')",
                params![
                    person_id,
                    kind,
                    clean_optional(fact.value.as_deref()),
                    clean_optional(fact.date.as_deref()),
                    clean_optional(fact.place.as_deref()),
                    clean_optional(fact.note.as_deref()),
                    status,
                ],
            )?;
            let fact_id = tx.last_insert_rowid();
            let structured_place = StructuredPlace {
                locality: fact.locality.clone(),
                region: fact.region.clone(),
                country: fact.country.clone(),
                latitude: fact.latitude,
                longitude: fact.longitude,
            };
            save_fact_place(&tx, fact_id, Some(&structured_place))?;
            for (source_xref, detail) in &fact.sources {
                if let Some(&source_id) = source_id_of.get(source_xref.as_str()) {
                    tx.execute(
                        "INSERT INTO fact_source(fact_id,source_id,detail) VALUES (?1,?2,?3)",
                        params![fact_id, source_id, clean_optional(detail.as_deref())],
                    )?;
                }
            }
        }
        for media in &tree.media {
            let path = media.path.trim();
            if path.is_empty() {
                continue;
            }
            let raw_kind = media.kind.as_deref().unwrap_or("").trim();
            let kind = if Self::MEDIA_KINDS.contains(&raw_kind) {
                raw_kind
            } else {
                match std::path::Path::new(path).extension().and_then(|ext| ext.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
                    "jpg" | "jpeg" | "png" | "gif" | "tif" | "tiff" | "bmp" | "webp" => "Image",
                    "mp3" | "wav" | "m4a" | "ogg" | "flac" => "Audio",
                    "mp4" | "mov" | "avi" | "mkv" | "webm" => "Video",
                    _ => "Document",
                }
            };
            let source_id = media.source_xref.as_deref().and_then(|xref| source_id_of.get(xref).copied());
            tx.execute(
                "INSERT INTO media(path, kind, caption, media_date, place, source_id, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![path, kind, clean_optional(media.caption.as_deref()), clean_optional(media.date.as_deref()), clean_optional(media.place.as_deref()), source_id, clean_optional(media.notes.as_deref())],
            )?;
            let media_id = tx.last_insert_rowid();
            for person_xref in &media.people {
                if let Some(&person_id) = id_of.get(person_xref.as_str()) {
                    tx.execute("INSERT OR IGNORE INTO media_person(media_id, person_id) VALUES (?1, ?2)", params![media_id, person_id])?;
                }
            }
        }
        for record in &tree.opaque_records {
            tx.execute(
                "INSERT OR IGNORE INTO gedcom_opaque_record(record_text) VALUES (?1)",
                [record],
            )?;
        }
        tx.commit()?;
        Ok(id_of.len())

        })
    }

    pub fn add_alias(&mut self, person: &str, value: &str) -> rusqlite::Result<()> {
        self.edit("Add alternate name", |store| {
            let value = value.trim();
            if value.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Alias cannot be empty".into(),
                ));
            }
            store.connection.execute(
                "INSERT INTO alias(person_id, value) VALUES (?1, ?2)",
                params![parse_id(person)?, value],
            )?;
            Ok(())
        })
    }

    pub fn remove_alias(&mut self, person: &str, value: &str) -> rusqlite::Result<()> {
        self.edit("Remove alternate name", |store| {
            let removed = store.connection.execute(
                "DELETE FROM alias WHERE person_id = ?1 AND value = ?2",
                params![parse_id(person)?, value],
            )?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn load_people(&self) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self
            .connection
            .prepare("SELECT id, name, birth_place, birth_date, death_date, death_place, sex, favorite, notes FROM person ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            Ok(Person {
                id: format!("I{id}"),
                name: row.get(1)?,
                aliases: Vec::new(),
                birth_place: row.get(2)?,
                birth_date: row.get(3)?,
                death_date: row.get(4)?,
                death_place: row.get(5)?,
                sex: row.get(6)?,
                favorite: row.get::<_, i64>(7)? != 0,
                notes: row.get(8)?,
                research_items: Vec::new(),
                fact_texts: Vec::new(),
            })
        })?;
        let mut people: Vec<Person> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let by_id: std::collections::HashMap<i64, usize> = people
            .iter()
            .enumerate()
            .filter_map(|(index, p)| parse_id(&p.id).ok().map(|id| (id, index)))
            .collect();
        let mut aliases = self
            .connection
            .prepare("SELECT person_id, value FROM alias ORDER BY person_id, value")?;
        let rows = aliases.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (id, alias) = row?;
            if let Some(&index) = by_id.get(&id) {
                people[index].aliases.push(alias);
            }
        }
        let mut research = self
            .connection
            .prepare("SELECT person_id, text FROM research_item ORDER BY person_id, id")?;
        let rows = research.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (id, text) = row?;
            if let Some(&index) = by_id.get(&id) {
                people[index].research_items.push(text);
            }
        }
        let mut facts = self.connection.prepare(
            "SELECT person_id, kind, value, date, place, note FROM fact ORDER BY person_id, id",
        )?;
        let rows = facts.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        })?;
        for row in rows {
            let (id, kind, value, date, place, note) = row?;
            if let Some(&index) = by_id.get(&id) {
                people[index].fact_texts.push(
                    [Some(kind), value, date, place, note]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        Ok(people)
    }

    pub fn set_favorite(&mut self, id: &str, favorite: bool) -> rusqlite::Result<()> {
        self.edit(
            if favorite {
                "Favorite person"
            } else {
                "Unfavorite person"
            },
            |store| {
                let changed = store.connection.execute(
                    "UPDATE person SET favorite = ?1 WHERE id = ?2",
                    params![favorite as i64, parse_id(id)?],
                )?;
                if changed == 0 {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
                Ok(())
            },
        )
    }

    pub fn update_notes(&mut self, id: &str, notes: Option<&str>) -> rusqlite::Result<()> {
        self.edit("Edit person notes", |store| {
            let notes = notes.map(str::trim).filter(|value| !value.is_empty());
            let changed = store.connection.execute(
                "UPDATE person SET notes = ?1 WHERE id = ?2",
                params![notes, parse_id(id)?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    fn research_item_from_row(row: &rusqlite::Row) -> rusqlite::Result<ResearchItem> {
        Ok(ResearchItem {
            id: format!("R{}", row.get::<_, i64>(0)?),
            person: format!("I{}", row.get::<_, i64>(1)?),
            text: row.get(2)?,
            done: row.get::<_, i64>(3)? != 0,
            priority: row.get(4)?,
            due_date: row.get(5)?,
            completion_note: row.get(6)?,
            related_person: row.get::<_, Option<i64>>(7)?.map(|id| format!("I{id}")),
            place: row.get(8)?,
            source_id: row.get::<_, Option<i64>>(9)?.map(|id| format!("S{id}")),
        })
    }

    const RESEARCH_ITEM_COLUMNS: &'static str = "id, person_id, text, done, priority, due_date, \
        completion_note, related_person_id, place, source_id";

    pub fn load_research_items(&self, person: &str) -> rusqlite::Result<Vec<ResearchItem>> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {} FROM research_item WHERE person_id=?1 ORDER BY done, id",
            Self::RESEARCH_ITEM_COLUMNS
        ))?;
        statement
            .query_map([parse_id(person)?], Self::research_item_from_row)?
            .collect()
    }

    /// All research items across every person, for the research queue.
    pub fn load_all_research_items(&self) -> rusqlite::Result<Vec<ResearchItem>> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {} FROM research_item ORDER BY done, \
             CASE priority WHEN 'High' THEN 0 WHEN 'Medium' THEN 1 WHEN 'Low' THEN 2 ELSE 3 END, \
             CASE WHEN due_date IS NULL OR trim(due_date) = '' THEN 1 ELSE 0 END, due_date, id",
            Self::RESEARCH_ITEM_COLUMNS
        ))?;
        statement
            .query_map([], Self::research_item_from_row)?
            .collect()
    }

    pub fn add_research_item(
        &mut self,
        person: &str,
        text: &str,
    ) -> rusqlite::Result<ResearchItem> {
        let text = text.trim();
        if text.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Research item cannot be empty".into(),
            ));
        }
        self.edit("Add research item", |store| {
            store.connection.execute(
                "INSERT INTO research_item(person_id, text) VALUES (?1, ?2)",
                params![parse_id(person)?, text],
            )?;
            Ok(ResearchItem {
                id: format!("R{}", store.connection.last_insert_rowid()),
                person: person.to_owned(),
                text: text.to_owned(),
                done: false,
                priority: None,
                due_date: None,
                completion_note: None,
                related_person: None,
                place: None,
                source_id: None,
            })
        })
    }

    pub fn set_research_item_done(&mut self, id: &str, done: bool) -> rusqlite::Result<()> {
        self.edit(
            if done {
                "Complete research item"
            } else {
                "Reopen research item"
            },
            |store| {
                let changed = store.connection.execute(
                    "UPDATE research_item SET done=?1 WHERE id=?2",
                    params![done as i64, parse_prefixed(id, 'R')?],
                )?;
                if changed == 0 {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
                Ok(())
            },
        )
    }

    pub fn set_research_item_completion_note(
        &mut self,
        id: &str,
        note: Option<&str>,
    ) -> rusqlite::Result<()> {
        let note = note.map(str::trim).filter(|note| !note.is_empty());
        self.edit("Set research completion note", |store| {
            let changed = store.connection.execute(
                "UPDATE research_item SET completion_note=?1 WHERE id=?2",
                params![note, parse_prefixed(id, 'R')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_research_item_details(
        &mut self,
        id: &str,
        priority: Option<&str>,
        due_date: Option<&str>,
        related_person: Option<&str>,
        place: Option<&str>,
        source_id: Option<&str>,
    ) -> rusqlite::Result<()> {
        let priority = priority.map(str::trim).filter(|value| !value.is_empty());
        let due_date = due_date.map(str::trim).filter(|value| !value.is_empty());
        let place = place.map(str::trim).filter(|value| !value.is_empty());
        let related_person = related_person
            .map(|id| parse_prefixed(id, 'I'))
            .transpose()?;
        let source_id = source_id.map(|id| parse_prefixed(id, 'S')).transpose()?;
        self.edit("Update research item details", |store| {
            let changed = store.connection.execute(
                "UPDATE research_item SET priority=?1, due_date=?2, related_person_id=?3, \
                 place=?4, source_id=?5 WHERE id=?6",
                params![
                    priority,
                    due_date,
                    related_person,
                    place,
                    source_id,
                    parse_prefixed(id, 'R')?
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn update_research_item(&mut self, id: &str, text: &str) -> rusqlite::Result<()> {
        let text = text.trim();
        if text.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Research item cannot be empty".into(),
            ));
        }
        self.edit("Edit research item", |store| {
            let changed = store.connection.execute(
                "UPDATE research_item SET text=?1 WHERE id=?2",
                params![text, parse_prefixed(id, 'R')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn delete_research_item(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Remove research item", |store| {
            let changed = store.connection.execute(
                "DELETE FROM research_item WHERE id=?1",
                [parse_prefixed(id, 'R')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn load_facts(&self, person: &str) -> rusqlite::Result<Vec<Fact>> {
        let person_id = parse_id(person)?;
        let mut statement = self.connection.prepare(
            "SELECT id, kind, value, date, place, note, status, date_qualifier FROM fact WHERE person_id=?1 ORDER BY id",
        )?;
        let rows = statement.query_map([person_id], |row| {
            Ok(Fact {
                id: format!("F{}", row.get::<_, i64>(0)?),
                person: person.to_owned(),
                kind: row.get(1)?,
                value: row.get(2)?,
                date: row.get(3)?,
                place: row.get(4)?,
                note: row.get(5)?,
                status: row.get(6)?,
                date_qualifier: row.get(7)?,
                structured_place: None,
                citations: Vec::new(),
            })
        })?;
        let mut facts = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let indexes: std::collections::HashMap<String, usize> = facts
            .iter()
            .enumerate()
            .map(|(index, fact)| (fact.id.clone(), index))
            .collect();
        let mut citations = self.connection.prepare(
            "SELECT fs.fact_id, fs.source_id, fs.detail FROM fact_source fs JOIN fact f ON f.id=fs.fact_id WHERE f.person_id=?1 ORDER BY fs.fact_id, fs.source_id",
        )?;
        let rows = citations.query_map([person_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })?;
        for row in rows {
            let (fact_id, source_id, detail) = row?;
            if let Some(&index) = indexes.get(&format!("F{fact_id}")) {
                facts[index].citations.push(FactCitation {
                    source: format!("S{source_id}"),
                    detail,
                });
            }
        }
        let mut places = self.connection.prepare(
            "SELECT fp.fact_id, fp.locality, fp.region, fp.country, fp.latitude, fp.longitude FROM fact_place fp JOIN fact f ON f.id=fp.fact_id WHERE f.person_id=?1 ORDER BY fp.fact_id",
        )?;
        let rows = places.query_map([person_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                StructuredPlace {
                    locality: row.get(1)?,
                    region: row.get(2)?,
                    country: row.get(3)?,
                    latitude: row.get(4)?,
                    longitude: row.get(5)?,
                },
            ))
        })?;
        for row in rows {
            let (fact_id, place) = row?;
            if let Some(&index) = indexes.get(&format!("F{fact_id}")) {
                facts[index].structured_place = Some(place);
            }
        }
        Ok(facts)
    }

    pub fn add_fact(
        &mut self,
        person: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        note: Option<&str>,
        source: Option<&str>,
        citation_detail: Option<&str>,
    ) -> rusqlite::Result<Fact> {
        self.add_fact_with_details(
            person,
            kind,
            value,
            date,
            "Exact",
            place,
            note,
            "Working",
            source,
            citation_detail,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_fact_with_status(
        &mut self,
        person: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        note: Option<&str>,
        status: &str,
        source: Option<&str>,
        citation_detail: Option<&str>,
    ) -> rusqlite::Result<Fact> {
        self.add_fact_with_details(
            person,
            kind,
            value,
            date,
            "Exact",
            place,
            note,
            status,
            source,
            citation_detail,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_fact_with_details(
        &mut self,
        person: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        date_qualifier: &str,
        place: Option<&str>,
        note: Option<&str>,
        status: &str,
        source: Option<&str>,
        citation_detail: Option<&str>,
    ) -> rusqlite::Result<Fact> {
        self.add_fact_with_place_details(
            person,
            kind,
            value,
            date,
            date_qualifier,
            place,
            None,
            note,
            status,
            source,
            citation_detail,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_fact_with_place_details(
        &mut self,
        person: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        date_qualifier: &str,
        place: Option<&str>,
        structured_place: Option<&StructuredPlace>,
        note: Option<&str>,
        status: &str,
        source: Option<&str>,
        citation_detail: Option<&str>,
    ) -> rusqlite::Result<Fact> {
        let kind = kind.trim();
        if kind.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Fact type cannot be empty".into(),
            ));
        }
        validate_fact_status(status)?;
        validate_date_qualifier(date_qualifier)?;
        validate_structured_place(structured_place)?;
        self.edit("Add fact", |store| {
            let person_id = parse_id(person)?;
            let source_id = source
                .map(|source| parse_prefixed(source, 'S'))
                .transpose()?;
            store.connection.execute(
                "INSERT INTO fact(person_id,kind,value,date,place,note,status,date_qualifier) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![
                    person_id,
                    kind,
                    clean_optional(value),
                    clean_optional(date),
                    clean_optional(place),
                    clean_optional(note),
                    status,
                    date_qualifier
                ],
            )?;
            let id = store.connection.last_insert_rowid();
            save_fact_place(&store.connection, id, structured_place)?;
            let mut citations = Vec::new();
            if let Some(source_id) = source_id {
                store.connection.execute(
                    "INSERT INTO fact_source(fact_id,source_id,detail) VALUES (?1,?2,?3)",
                    params![id, source_id, clean_optional(citation_detail)],
                )?;
                citations.push(FactCitation {
                    source: format!("S{source_id}"),
                    detail: clean_optional(citation_detail).map(str::to_owned),
                });
            }
            Ok(Fact {
                id: format!("F{id}"),
                person: person.to_owned(),
                kind: kind.to_owned(),
                value: clean_optional(value).map(str::to_owned),
                date: clean_optional(date).map(str::to_owned),
                place: clean_optional(place).map(str::to_owned),
                structured_place: structured_place.cloned(),
                note: clean_optional(note).map(str::to_owned),
                status: status.to_owned(),
                date_qualifier: date_qualifier.to_owned(),
                citations,
            })
        })
    }

    pub fn update_fact(
        &mut self,
        id: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        note: Option<&str>,
    ) -> rusqlite::Result<()> {
        let status: String = self.connection.query_row(
            "SELECT status FROM fact WHERE id=?1",
            [parse_prefixed(id, 'F')?],
            |row| row.get(0),
        )?;
        let date_qualifier: String = self.connection.query_row(
            "SELECT date_qualifier FROM fact WHERE id=?1",
            [parse_prefixed(id, 'F')?],
            |row| row.get(0),
        )?;
        self.update_fact_with_details(id, kind, value, date, &date_qualifier, place, note, &status)
    }

    pub fn update_fact_with_status(
        &mut self,
        id: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        note: Option<&str>,
        status: &str,
    ) -> rusqlite::Result<()> {
        let date_qualifier: String = self.connection.query_row(
            "SELECT date_qualifier FROM fact WHERE id=?1",
            [parse_prefixed(id, 'F')?],
            |row| row.get(0),
        )?;
        self.update_fact_with_details(id, kind, value, date, &date_qualifier, place, note, status)
    }

    pub fn update_fact_with_details(
        &mut self,
        id: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        date_qualifier: &str,
        place: Option<&str>,
        note: Option<&str>,
        status: &str,
    ) -> rusqlite::Result<()> {
        let fact_id = parse_prefixed(id, 'F')?;
        let structured_place = self.connection.query_row(
            "SELECT locality, region, country, latitude, longitude FROM fact_place WHERE fact_id=?1",
            [fact_id],
            |row| Ok(StructuredPlace {
                locality: row.get(0)?,
                region: row.get(1)?,
                country: row.get(2)?,
                latitude: row.get(3)?,
                longitude: row.get(4)?,
            }),
        ).optional()?;
        self.update_fact_with_place_details(
            id,
            kind,
            value,
            date,
            date_qualifier,
            place,
            structured_place.as_ref(),
            note,
            status,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_fact_with_place_details(
        &mut self,
        id: &str,
        kind: &str,
        value: Option<&str>,
        date: Option<&str>,
        date_qualifier: &str,
        place: Option<&str>,
        structured_place: Option<&StructuredPlace>,
        note: Option<&str>,
        status: &str,
    ) -> rusqlite::Result<()> {
        let kind = kind.trim();
        if kind.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Fact type cannot be empty".into(),
            ));
        }
        validate_fact_status(status)?;
        validate_date_qualifier(date_qualifier)?;
        validate_structured_place(structured_place)?;
        self.edit("Edit fact", |store| {
            let changed = store.connection.execute(
                "UPDATE fact SET kind=?1,value=?2,date=?3,date_qualifier=?4,place=?5,note=?6,status=?7 WHERE id=?8",
                params![
                    kind,
                    clean_optional(value),
                    clean_optional(date),
                    date_qualifier,
                    clean_optional(place),
                    clean_optional(note),
                    status,
                    parse_prefixed(id, 'F')?
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            save_fact_place(&store.connection, parse_prefixed(id, 'F')?, structured_place)?;
            Ok(())
        })
    }

    pub fn delete_fact(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Delete fact", |store| {
            let changed = store
                .connection
                .execute("DELETE FROM fact WHERE id=?1", [parse_prefixed(id, 'F')?])?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn add_fact_citation(
        &mut self,
        fact: &str,
        source: &str,
        detail: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Cite fact", |store| {
            store.connection.execute(
                "INSERT INTO fact_source(fact_id,source_id,detail) VALUES (?1,?2,?3)",
                params![
                    parse_prefixed(fact, 'F')?,
                    parse_prefixed(source, 'S')?,
                    clean_optional(detail)
                ],
            )?;
            Ok(())
        })
    }

    pub fn delete_fact_citation(&mut self, fact: &str, source: &str) -> rusqlite::Result<()> {
        self.edit("Remove fact citation", |store| {
            let removed = store.connection.execute(
                "DELETE FROM fact_source WHERE fact_id=?1 AND source_id=?2",
                params![parse_prefixed(fact, 'F')?, parse_prefixed(source, 'S')?],
            )?;
            if removed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }
    pub fn add_parent(&mut self, parent: &str, child: &str) -> rusqlite::Result<()> {
        self.add_parent_with_type(parent, child, "Biological")
    }

    /// `relationship_type` is one of Biological, Adoptive, Step, Foster,
    /// Guardian, or Other; the column's CHECK constraint rejects anything else.
    pub fn add_parent_with_type(
        &mut self,
        parent: &str,
        child: &str,
        relationship_type: &str,
    ) -> rusqlite::Result<()> {
        self.edit("Link parent", |store| {
            let parent_id = parse_id(parent)?;
            let child_id = parse_id(child)?;
            if parent_id == child_id {
                return Err(rusqlite::Error::InvalidParameterName(
                    "A person cannot be their own parent".into(),
                ));
            }
            let creates_cycle: bool = store.connection.query_row(
                "WITH RECURSIVE descendants(id) AS (
                SELECT child_id FROM parent_child WHERE parent_id = ?1
                UNION
                SELECT pc.child_id FROM parent_child pc JOIN descendants d ON pc.parent_id = d.id
             ) SELECT EXISTS(SELECT 1 FROM descendants WHERE id = ?2)",
                params![child_id, parent_id],
                |row| row.get(0),
            )?;
            if creates_cycle {
                return Err(rusqlite::Error::InvalidParameterName(
                    "This link would create a family-tree cycle".into(),
                ));
            }
            store.connection.execute(
                "INSERT INTO parent_child(parent_id, child_id, relationship_type) VALUES (?1, ?2, ?3)",
                params![parent_id, child_id, relationship_type],
            )?;
            Ok(())
        })
    }

    /// The recorded relationship type (Biological, Adoptive, Step, Foster,
    /// Guardian, or Other) for an existing parent/child link.
    pub fn relationship_type(&self, parent: &str, child: &str) -> rusqlite::Result<String> {
        self.connection.query_row(
            "SELECT relationship_type FROM parent_child WHERE parent_id = ?1 AND child_id = ?2",
            params![parse_id(parent)?, parse_id(child)?],
            |row| row.get(0),
        )
    }

    pub fn set_relationship_type(
        &mut self,
        parent: &str,
        child: &str,
        relationship_type: &str,
    ) -> rusqlite::Result<()> {
        self.edit("Change relationship type", |store| {
            let changed = store.connection.execute(
                "UPDATE parent_child SET relationship_type = ?1 WHERE parent_id = ?2 AND child_id = ?3",
                params![relationship_type, parse_id(parent)?, parse_id(child)?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    /// Full detail on one parent/child link, including its citations.
    pub fn relationship(&self, parent: &str, child: &str) -> rusqlite::Result<Relationship> {
        let parent_id = parse_id(parent)?;
        let child_id = parse_id(child)?;
        let (relationship_type, date, place, note) = self.connection.query_row(
            "SELECT relationship_type, date, place, note FROM parent_child WHERE parent_id = ?1 AND child_id = ?2",
            params![parent_id, child_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        )?;
        let mut statement = self.connection.prepare(
            "SELECT source_id, detail FROM parent_child_source WHERE parent_id = ?1 AND child_id = ?2 ORDER BY source_id",
        )?;
        let citations = statement
            .query_map(params![parent_id, child_id], |row| {
                Ok(FactCitation {
                    source: format!("S{}", row.get::<_, i64>(0)?),
                    detail: row.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Relationship {
            parent: parent.to_owned(),
            child: child.to_owned(),
            relationship_type,
            date,
            place,
            note,
            citations,
        })
    }

    pub fn update_relationship_details(
        &mut self,
        parent: &str,
        child: &str,
        date: Option<&str>,
        place: Option<&str>,
        note: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Edit relationship details", |store| {
            let changed = store.connection.execute(
                "UPDATE parent_child SET date = ?1, place = ?2, note = ?3 WHERE parent_id = ?4 AND child_id = ?5",
                params![
                    clean_optional(date),
                    clean_optional(place),
                    clean_optional(note),
                    parse_id(parent)?,
                    parse_id(child)?,
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn add_relationship_citation(
        &mut self,
        parent: &str,
        child: &str,
        source: &str,
        detail: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Cite relationship", |store| {
            store.connection.execute(
                "INSERT INTO parent_child_source(parent_id, child_id, source_id, detail) VALUES (?1, ?2, ?3, ?4)",
                params![
                    parse_id(parent)?,
                    parse_id(child)?,
                    parse_prefixed(source, 'S')?,
                    clean_optional(detail),
                ],
            )?;
            Ok(())
        })
    }

    pub fn remove_relationship_citation(
        &mut self,
        parent: &str,
        child: &str,
        source: &str,
    ) -> rusqlite::Result<()> {
        self.edit("Remove relationship citation", |store| {
            let removed = store.connection.execute(
                "DELETE FROM parent_child_source WHERE parent_id=?1 AND child_id=?2 AND source_id=?3",
                params![parse_id(parent)?, parse_id(child)?, parse_prefixed(source, 'S')?],
            )?;
            if removed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn all_links(&self) -> rusqlite::Result<Vec<(String, String)>> {
        let mut stmt = self
            .connection
            .prepare("SELECT parent_id, child_id FROM parent_child ORDER BY parent_id, child_id")?;
        stmt.query_map([], |row| {
            Ok((
                format!("I{}", row.get::<_, i64>(0)?),
                format!("I{}", row.get::<_, i64>(1)?),
            ))
        })?
        .collect()
    }

    /// Every parent/child link's type and date, without citations, for
    /// sibling display and relationship validation across the whole tree.
    pub fn load_relationships(&self) -> rusqlite::Result<Vec<Relationship>> {
        let mut stmt = self.connection.prepare(
            "SELECT parent_id, child_id, relationship_type, date, place, note
             FROM parent_child ORDER BY parent_id, child_id",
        )?;
        stmt.query_map([], |row| {
            Ok(Relationship {
                parent: format!("I{}", row.get::<_, i64>(0)?),
                child: format!("I{}", row.get::<_, i64>(1)?),
                relationship_type: row.get(2)?,
                date: row.get(3)?,
                place: row.get(4)?,
                note: row.get(5)?,
                citations: Vec::new(),
            })
        })?
        .collect()
    }

    pub fn parents_of(&self, child: &str) -> rusqlite::Result<Vec<String>> {
        self.relative_ids(
            "SELECT parent_id FROM parent_child WHERE child_id = ?1 ORDER BY parent_id",
            child,
        )
    }

    pub fn children_of(&self, parent: &str) -> rusqlite::Result<Vec<String>> {
        self.relative_ids(
            "SELECT child_id FROM parent_child WHERE parent_id = ?1 ORDER BY child_id",
            parent,
        )
    }

    fn relative_ids(&self, sql: &str, person: &str) -> rusqlite::Result<Vec<String>> {
        let id = parse_id(person)?;
        let mut stmt = self.connection.prepare(sql)?;
        stmt.query_map([id], |row| Ok(format!("I{}", row.get::<_, i64>(0)?)))?
            .collect()
    }

    /// A marriage is one shared event, visible from either spouse's profile.
    pub fn link_spouses(
        &mut self,
        person: &str,
        spouse: &str,
        date: Option<&str>,
        place: Option<&str>,
    ) -> rusqlite::Result<Event> {
        self.link_spouses_with_type(person, spouse, date, place, "Marriage")
    }

    /// `partnership_type` is one of Marriage, Civil union, Religious union,
    /// Informal, or Unknown; the event column's CHECK constraint rejects
    /// anything else.
    pub fn link_spouses_with_type(
        &mut self,
        person: &str,
        spouse: &str,
        date: Option<&str>,
        place: Option<&str>,
        partnership_type: &str,
    ) -> rusqlite::Result<Event> {
        self.edit("Link spouse", |store| {
            let first = parse_id(person)?;
            let second = parse_id(spouse)?;
            if first == second {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Choose a different person as spouse".into(),
                ));
            }
            let exists: bool = store.connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM event WHERE lower(trim(kind)) IN ('marriage', 'marr')
             AND ((person_id = ?1 AND partner_id = ?2) OR (person_id = ?2 AND partner_id = ?1)))",
                params![first, second],
                |row| row.get(0),
            )?;
            if exists {
                return Err(rusqlite::Error::InvalidParameterName(
                    "These people are already linked as spouses".into(),
                ));
            }
            store.add_event_with_partnership_type(
                "Marriage",
                person,
                Some(spouse),
                date,
                place,
                None,
                Some(partnership_type),
            )
        })
    }

    pub fn load_marriages(&self) -> rusqlite::Result<Vec<Event>> {
        Ok(self
            .load_events()?
            .into_iter()
            .filter(|event| {
                event.partner.is_some()
                    && (event.kind.trim().eq_ignore_ascii_case("marriage")
                        || event.kind.trim().eq_ignore_ascii_case("marr"))
            })
            .collect())
    }

    pub fn add_source(&mut self, title: &str, detail: Option<&str>) -> rusqlite::Result<Source> {
        self.add_source_with_metadata(
            title, detail, None, None, None, None, None, None, None, None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_source_with_metadata(
        &mut self,
        title: &str,
        detail: Option<&str>,
        source_type: Option<&str>,
        creator: Option<&str>,
        publication: Option<&str>,
        repository: Option<&str>,
        source_date: Option<&str>,
        transcription: Option<&str>,
        research_notes: Option<&str>,
        quality: Option<&str>,
    ) -> rusqlite::Result<Source> {
        self.edit("Add source", |store| {
            let title = title.trim();
            if title.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Source title cannot be empty".into(),
                ));
            }
            let quality = validated_source_quality(quality)?;
            store.connection.execute(
                "INSERT INTO source(title, detail, source_type, creator, publication, repository, source_date, transcription, research_notes, quality) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![title, clean_optional(detail), clean_optional(source_type), clean_optional(creator), clean_optional(publication), clean_optional(repository), clean_optional(source_date), clean_optional(transcription), clean_optional(research_notes), quality],
            )?;
            Ok(Source {
                id: format!("S{}", store.connection.last_insert_rowid()),
                title: title.to_owned(),
                detail: clean_optional(detail).map(str::to_owned),
                source_type: clean_optional(source_type).map(str::to_owned),
                creator: clean_optional(creator).map(str::to_owned),
                publication: clean_optional(publication).map(str::to_owned),
                repository: clean_optional(repository).map(str::to_owned),
                source_date: clean_optional(source_date).map(str::to_owned),
                transcription: clean_optional(transcription).map(str::to_owned),
                research_notes: clean_optional(research_notes).map(str::to_owned),
                quality: quality.map(str::to_owned),
                repository_id: None,
                collection_id: None,
            })
        })
    }

    pub fn update_source(
        &mut self,
        id: &str,
        title: &str,
        detail: Option<&str>,
    ) -> rusqlite::Result<Source> {
        let existing = self
            .load_sources()?
            .into_iter()
            .find(|source| source.id == id)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        self.update_source_with_metadata(
            id,
            title,
            detail,
            existing.source_type.as_deref(),
            existing.creator.as_deref(),
            existing.publication.as_deref(),
            existing.repository.as_deref(),
            existing.source_date.as_deref(),
            existing.transcription.as_deref(),
            existing.research_notes.as_deref(),
            existing.quality.as_deref(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_source_with_metadata(
        &mut self,
        id: &str,
        title: &str,
        detail: Option<&str>,
        source_type: Option<&str>,
        creator: Option<&str>,
        publication: Option<&str>,
        repository: Option<&str>,
        source_date: Option<&str>,
        transcription: Option<&str>,
        research_notes: Option<&str>,
        quality: Option<&str>,
    ) -> rusqlite::Result<Source> {
        self.edit("Edit source", |store| {
            let db_id = parse_prefixed(id, 'S')?;
            let title = title.trim();
            if title.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Source title cannot be empty".into(),
                ));
            }
            let quality = validated_source_quality(quality)?;
            let updated = store.connection.execute(
                "UPDATE source SET title=?1, detail=?2, source_type=?3, creator=?4, publication=?5, repository=?6, source_date=?7, transcription=?8, research_notes=?9, quality=?10 WHERE id=?11",
                params![title, clean_optional(detail), clean_optional(source_type), clean_optional(creator), clean_optional(publication), clean_optional(repository), clean_optional(source_date), clean_optional(transcription), clean_optional(research_notes), quality, db_id],
            )?;
            if updated != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            let (repository_id, collection_id): (Option<i64>, Option<i64>) = store.connection.query_row(
                "SELECT repository_id, collection_id FROM source WHERE id=?1",
                params![db_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            Ok(Source {
                id: id.to_owned(),
                title: title.to_owned(),
                detail: clean_optional(detail).map(str::to_owned),
                source_type: clean_optional(source_type).map(str::to_owned),
                creator: clean_optional(creator).map(str::to_owned),
                publication: clean_optional(publication).map(str::to_owned),
                repository: clean_optional(repository).map(str::to_owned),
                source_date: clean_optional(source_date).map(str::to_owned),
                transcription: clean_optional(transcription).map(str::to_owned),
                research_notes: clean_optional(research_notes).map(str::to_owned),
                quality: quality.map(str::to_owned),
                repository_id: repository_id.map(|id| format!("R{id}")),
                collection_id: collection_id.map(|id| format!("C{id}")),
            })
        })
    }

    /// Delete a source; events citing it keep their data but lose the citation.
    pub fn delete_source(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Delete source", |store| {
            let db_id = parse_prefixed(id, 'S')?;
            let tx = store.connection.savepoint()?;
            tx.execute(
                "UPDATE event SET source_id = NULL WHERE source_id = ?1",
                params![db_id],
            )?;
            tx.execute(
                "UPDATE research_item SET source_id = NULL WHERE source_id = ?1",
                params![db_id],
            )?;
            tx.execute(
                "UPDATE media SET source_id = NULL WHERE source_id = ?1",
                params![db_id],
            )?;
            let removed = tx.execute("DELETE FROM source WHERE id = ?1", params![db_id])?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn load_sources(&self) -> rusqlite::Result<Vec<Source>> {
        let mut stmt = self.connection.prepare(
            "SELECT id, title, detail, source_type, creator, publication, repository, source_date, transcription, research_notes, quality, repository_id, collection_id FROM source ORDER BY id",
        )?;
        stmt.query_map([], |row| {
            Ok(Source {
                id: format!("S{}", row.get::<_, i64>(0)?),
                title: row.get(1)?,
                detail: row.get(2)?,
                source_type: row.get(3)?,
                creator: row.get(4)?,
                publication: row.get(5)?,
                repository: row.get(6)?,
                source_date: row.get(7)?,
                transcription: row.get(8)?,
                research_notes: row.get(9)?,
                quality: row.get(10)?,
                repository_id: row.get::<_, Option<i64>>(11)?.map(|id| format!("R{id}")),
                collection_id: row.get::<_, Option<i64>>(12)?.map(|id| format!("C{id}")),
            })
        })?
        .collect()
    }

    pub fn set_source_repository(
        &mut self,
        id: &str,
        repository_id: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Change source repository", |store| {
            let repository_id = repository_id
                .map(|id| parse_prefixed(id, 'R'))
                .transpose()?;
            let changed = store.connection.execute(
                "UPDATE source SET repository_id = ?1 WHERE id = ?2",
                params![repository_id, parse_prefixed(id, 'S')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn set_source_collection(
        &mut self,
        id: &str,
        collection_id: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Change source collection", |store| {
            let collection_id = collection_id
                .map(|id| parse_prefixed(id, 'C'))
                .transpose()?;
            let changed = store.connection.execute(
                "UPDATE source SET collection_id = ?1 WHERE id = ?2",
                params![collection_id, parse_prefixed(id, 'S')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn add_repository(
        &mut self,
        name: &str,
        address: Option<&str>,
        url: Option<&str>,
        contact: Option<&str>,
        notes: Option<&str>,
    ) -> rusqlite::Result<Repository> {
        self.edit("Add repository", |store| {
            let name = name.trim();
            if name.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Repository name cannot be empty".into(),
                ));
            }
            store.connection.execute(
                "INSERT INTO repository(name, address, url, contact, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    name,
                    clean_optional(address),
                    clean_optional(url),
                    clean_optional(contact),
                    clean_optional(notes)
                ],
            )?;
            Ok(Repository {
                id: format!("R{}", store.connection.last_insert_rowid()),
                name: name.to_owned(),
                address: clean_optional(address).map(str::to_owned),
                url: clean_optional(url).map(str::to_owned),
                contact: clean_optional(contact).map(str::to_owned),
                notes: clean_optional(notes).map(str::to_owned),
            })
        })
    }

    pub fn update_repository(
        &mut self,
        id: &str,
        name: &str,
        address: Option<&str>,
        url: Option<&str>,
        contact: Option<&str>,
        notes: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Edit repository", |store| {
            let name = name.trim();
            if name.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Repository name cannot be empty".into(),
                ));
            }
            let changed = store.connection.execute(
                "UPDATE repository SET name=?1, address=?2, url=?3, contact=?4, notes=?5 WHERE id=?6",
                params![
                    name,
                    clean_optional(address),
                    clean_optional(url),
                    clean_optional(contact),
                    clean_optional(notes),
                    parse_prefixed(id, 'R')?
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    /// Deleting a repository detaches (never deletes) any collections and
    /// sources that referenced it.
    pub fn delete_repository(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Delete repository", |store| {
            let db_id = parse_prefixed(id, 'R')?;
            let tx = store.connection.savepoint()?;
            tx.execute(
                "UPDATE collection SET repository_id = NULL WHERE repository_id = ?1",
                params![db_id],
            )?;
            tx.execute(
                "UPDATE source SET repository_id = NULL WHERE repository_id = ?1",
                params![db_id],
            )?;
            let removed = tx.execute("DELETE FROM repository WHERE id = ?1", params![db_id])?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn load_repositories(&self) -> rusqlite::Result<Vec<Repository>> {
        let mut stmt = self.connection.prepare(
            "SELECT id, name, address, url, contact, notes FROM repository ORDER BY name",
        )?;
        stmt.query_map([], |row| {
            Ok(Repository {
                id: format!("R{}", row.get::<_, i64>(0)?),
                name: row.get(1)?,
                address: row.get(2)?,
                url: row.get(3)?,
                contact: row.get(4)?,
                notes: row.get(5)?,
            })
        })?
        .collect()
    }

    pub fn add_collection(
        &mut self,
        repository_id: Option<&str>,
        name: &str,
        description: Option<&str>,
    ) -> rusqlite::Result<Collection> {
        self.edit("Add collection", |store| {
            let name = name.trim();
            if name.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Collection name cannot be empty".into(),
                ));
            }
            let repository_db_id = repository_id
                .map(|id| parse_prefixed(id, 'R'))
                .transpose()?;
            store.connection.execute(
                "INSERT INTO collection(repository_id, name, description) VALUES (?1, ?2, ?3)",
                params![repository_db_id, name, clean_optional(description)],
            )?;
            Ok(Collection {
                id: format!("C{}", store.connection.last_insert_rowid()),
                repository: repository_id.map(str::to_owned),
                name: name.to_owned(),
                description: clean_optional(description).map(str::to_owned),
            })
        })
    }

    pub fn update_collection(
        &mut self,
        id: &str,
        repository_id: Option<&str>,
        name: &str,
        description: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Edit collection", |store| {
            let name = name.trim();
            if name.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Collection name cannot be empty".into(),
                ));
            }
            let repository_db_id = repository_id
                .map(|id| parse_prefixed(id, 'R'))
                .transpose()?;
            let changed = store.connection.execute(
                "UPDATE collection SET repository_id=?1, name=?2, description=?3 WHERE id=?4",
                params![
                    repository_db_id,
                    name,
                    clean_optional(description),
                    parse_prefixed(id, 'C')?
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    /// Deleting a collection detaches (never deletes) any sources that
    /// referenced it.
    pub fn delete_collection(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Delete collection", |store| {
            let db_id = parse_prefixed(id, 'C')?;
            let tx = store.connection.savepoint()?;
            tx.execute(
                "UPDATE source SET collection_id = NULL WHERE collection_id = ?1",
                params![db_id],
            )?;
            let removed = tx.execute("DELETE FROM collection WHERE id = ?1", params![db_id])?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn load_collections(&self) -> rusqlite::Result<Vec<Collection>> {
        let mut stmt = self
            .connection
            .prepare("SELECT id, repository_id, name, description FROM collection ORDER BY name")?;
        stmt.query_map([], |row| {
            Ok(Collection {
                id: format!("C{}", row.get::<_, i64>(0)?),
                repository: row.get::<_, Option<i64>>(1)?.map(|id| format!("R{id}")),
                name: row.get(2)?,
                description: row.get(3)?,
            })
        })?
        .collect()
    }

    pub const MEDIA_KINDS: [&'static str; 4] = ["Image", "Document", "Audio", "Video"];

    pub fn load_gedcom_opaque_records(&self) -> rusqlite::Result<Vec<String>> {
        let mut statement = self
            .connection
            .prepare("SELECT record_text FROM gedcom_opaque_record ORDER BY id")?;
        statement.query_map([], |row| row.get(0))?.collect()
    }

    pub fn load_media(&self) -> rusqlite::Result<Vec<Media>> {
        let mut stmt = self.connection.prepare(
            "SELECT id, path, kind, caption, media_date, place, source_id, notes \
             FROM media ORDER BY id DESC",
        )?;
        let mut media = stmt
            .query_map([], |row| {
                Ok(Media {
                    id: format!("M{}", row.get::<_, i64>(0)?),
                    path: row.get(1)?,
                    kind: row.get(2)?,
                    caption: row.get(3)?,
                    media_date: row.get(4)?,
                    place: row.get(5)?,
                    source_id: row.get::<_, Option<i64>>(6)?.map(|id| format!("S{id}")),
                    notes: row.get(7)?,
                    people: Vec::new(),
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut link_stmt = self
            .connection
            .prepare("SELECT media_id, person_id FROM media_person ORDER BY person_id")?;
        let links = link_stmt
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (media_id, person_id) in links {
            let media_id = format!("M{media_id}");
            if let Some(item) = media.iter_mut().find(|item| item.id == media_id) {
                item.people.push(format!("I{person_id}"));
            }
        }
        Ok(media)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_media(
        &mut self,
        path: &str,
        kind: &str,
        caption: Option<&str>,
        media_date: Option<&str>,
        place: Option<&str>,
        source_id: Option<&str>,
        notes: Option<&str>,
        people: &[String],
    ) -> rusqlite::Result<Media> {
        let path = path.trim();
        if path.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Media path cannot be empty".into(),
            ));
        }
        if !Self::MEDIA_KINDS.contains(&kind) {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Unknown media kind: {kind}"
            )));
        }
        let caption = clean_optional(caption);
        let media_date = clean_optional(media_date);
        let place = clean_optional(place);
        let notes = clean_optional(notes);
        let source_id = source_id.map(|id| parse_prefixed(id, 'S')).transpose()?;
        let person_ids = people
            .iter()
            .map(|id| parse_prefixed(id, 'I'))
            .collect::<rusqlite::Result<Vec<_>>>()?;
        self.edit("Add media", |store| {
            let tx = store.connection.savepoint()?;
            tx.execute(
                "INSERT INTO media(path, kind, caption, media_date, place, source_id, notes) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![path, kind, caption, media_date, place, source_id, notes],
            )?;
            let media_id = tx.last_insert_rowid();
            for person_id in &person_ids {
                tx.execute(
                    "INSERT OR IGNORE INTO media_person(media_id, person_id) VALUES (?1, ?2)",
                    params![media_id, person_id],
                )?;
            }
            tx.commit()?;
            Ok(Media {
                id: format!("M{media_id}"),
                path: path.to_owned(),
                kind: kind.to_owned(),
                caption: caption.map(str::to_owned),
                media_date: media_date.map(str::to_owned),
                place: place.map(str::to_owned),
                source_id: source_id.map(|id| format!("S{id}")),
                notes: notes.map(str::to_owned),
                people: people.to_vec(),
            })
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_media(
        &mut self,
        id: &str,
        caption: Option<&str>,
        media_date: Option<&str>,
        place: Option<&str>,
        source_id: Option<&str>,
        notes: Option<&str>,
    ) -> rusqlite::Result<()> {
        let caption = clean_optional(caption);
        let media_date = clean_optional(media_date);
        let place = clean_optional(place);
        let notes = clean_optional(notes);
        let source_id = source_id.map(|id| parse_prefixed(id, 'S')).transpose()?;
        self.edit("Update media", |store| {
            let changed = store.connection.execute(
                "UPDATE media SET caption=?1, media_date=?2, place=?3, source_id=?4, notes=?5 \
                 WHERE id=?6",
                params![
                    caption,
                    media_date,
                    place,
                    source_id,
                    notes,
                    parse_prefixed(id, 'M')?
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    /// Relocates a media record to a new file path, for when the original is
    /// found to have moved. The old path is replaced, never kept alongside.
    pub fn set_media_path(&mut self, id: &str, path: &str) -> rusqlite::Result<()> {
        let path = path.trim();
        if path.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Media path cannot be empty".into(),
            ));
        }
        self.edit("Relocate media file", |store| {
            let changed = store.connection.execute(
                "UPDATE media SET path=?1 WHERE id=?2",
                params![path, parse_prefixed(id, 'M')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn link_media_person(&mut self, media_id: &str, person_id: &str) -> rusqlite::Result<()> {
        let media_db_id = parse_prefixed(media_id, 'M')?;
        let person_db_id = parse_prefixed(person_id, 'I')?;
        self.edit("Link media to a person", |store| {
            store.connection.execute(
                "INSERT OR IGNORE INTO media_person(media_id, person_id) VALUES (?1, ?2)",
                params![media_db_id, person_db_id],
            )?;
            Ok(())
        })
    }

    pub fn unlink_media_person(&mut self, media_id: &str, person_id: &str) -> rusqlite::Result<()> {
        let media_db_id = parse_prefixed(media_id, 'M')?;
        let person_db_id = parse_prefixed(person_id, 'I')?;
        self.edit("Unlink media from a person", |store| {
            let changed = store.connection.execute(
                "DELETE FROM media_person WHERE media_id=?1 AND person_id=?2",
                params![media_db_id, person_db_id],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn delete_media(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Remove media", |store| {
            let changed = store
                .connection
                .execute("DELETE FROM media WHERE id=?1", [parse_prefixed(id, 'M')?])?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn add_event(
        &mut self,
        kind: &str,
        person: &str,
        partner: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        source: Option<&str>,
    ) -> rusqlite::Result<Event> {
        self.add_event_with_partnership_type(kind, person, partner, date, place, source, None)
    }

    /// `partnership_type` is only meaningful when `partner` is set (a
    /// marriage-like event): Marriage, Civil union, Religious union,
    /// Informal, or Unknown. Pass `None` for an ordinary life event.
    #[allow(clippy::too_many_arguments)]
    pub fn add_event_with_partnership_type(
        &mut self,
        kind: &str,
        person: &str,
        partner: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        source: Option<&str>,
        partnership_type: Option<&str>,
    ) -> rusqlite::Result<Event> {
        self.edit("Add event", |store| {
            let kind = kind.trim();
            if kind.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Event kind cannot be empty".into(),
                ));
            }
            let person_id = parse_id(person)?;
            let partner_id = partner.map(parse_id).transpose()?;
            if partner_id == Some(person_id) {
                return Err(rusqlite::Error::InvalidParameterName(
                    "An event partner cannot be the same person".into(),
                ));
            }
            let source_id = source.map(|s| parse_prefixed(s, 'S')).transpose()?;
            let partnership_type = clean_optional(partnership_type);
            store.connection.execute(
                "INSERT INTO event(kind, person_id, partner_id, date, place, source_id, partnership_type)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    kind,
                    person_id,
                    partner_id,
                    clean_optional(date),
                    clean_optional(place),
                    source_id,
                    partnership_type,
                ],
            )?;
            Ok(Event {
                id: format!("E{}", store.connection.last_insert_rowid()),
                kind: kind.to_owned(),
                person: person.to_owned(),
                partner: partner_id.map(|id| format!("I{id}")),
                date: clean_optional(date).map(str::to_owned),
                place: clean_optional(place).map(str::to_owned),
                source: source_id.map(|id| format!("S{id}")),
                partnership_type: partnership_type.map(str::to_owned),
            })
        })
    }

    pub fn set_partnership_type(
        &mut self,
        event_id: &str,
        partnership_type: &str,
    ) -> rusqlite::Result<()> {
        self.edit("Change partnership type", |store| {
            let changed = store.connection.execute(
                "UPDATE event SET partnership_type = ?1 WHERE id = ?2",
                params![partnership_type, parse_prefixed(event_id, 'E')?],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn update_event(
        &mut self,
        id: &str,
        kind: &str,
        partner: Option<&str>,
        date: Option<&str>,
        place: Option<&str>,
        source: Option<&str>,
    ) -> rusqlite::Result<()> {
        self.edit("Edit event", |store| {
            let db_id = parse_prefixed(id, 'E')?;
            let kind = kind.trim();
            if kind.is_empty() {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Event kind cannot be empty".into(),
                ));
            }
            let partner_id = partner.map(parse_id).transpose()?;
            let source_id = source.map(|s| parse_prefixed(s, 'S')).transpose()?;
            let updated = store.connection.execute(
                "UPDATE event SET kind = ?1, partner_id = ?2, date = ?3, place = ?4, source_id = ?5
             WHERE id = ?6 AND (?2 IS NULL OR ?2 <> person_id)",
                params![
                    kind,
                    partner_id,
                    clean_optional(date),
                    clean_optional(place),
                    source_id,
                    db_id
                ],
            )?;
            if updated != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn delete_event(&mut self, id: &str) -> rusqlite::Result<()> {
        self.edit("Remove event", |store| {
            let removed = store.connection.execute(
                "DELETE FROM event WHERE id = ?1",
                params![parse_prefixed(id, 'E')?],
            )?;
            if removed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
    }

    pub fn load_events(&self) -> rusqlite::Result<Vec<Event>> {
        let mut stmt = self.connection.prepare(
            "SELECT id, kind, person_id, partner_id, date, place, source_id, partnership_type FROM event ORDER BY id",
        )?;
        stmt.query_map([], |row| {
            Ok(Event {
                id: format!("E{}", row.get::<_, i64>(0)?),
                kind: row.get(1)?,
                person: format!("I{}", row.get::<_, i64>(2)?),
                partner: row.get::<_, Option<i64>>(3)?.map(|id| format!("I{id}")),
                date: row.get(4)?,
                place: row.get(5)?,
                source: row.get::<_, Option<i64>>(6)?.map(|id| format!("S{id}")),
                partnership_type: row.get(7)?,
            })
        })?
        .collect()
    }
}

fn clean_optional(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

fn database_validation_report(
    connection: &Connection,
) -> rusqlite::Result<DatabaseValidationReport> {
    let mut integrity_statement = connection.prepare("PRAGMA integrity_check")?;
    let integrity_messages = integrity_statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut foreign_key_statement = connection.prepare("PRAGMA foreign_key_check")?;
    let foreign_key_violations = foreign_key_statement
        .query_map([], |row| {
            Ok(ForeignKeyViolation {
                table: row.get(0)?,
                rowid: row.get(1)?,
                parent_table: row.get(2)?,
                constraint_index: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(DatabaseValidationReport {
        integrity_messages,
        foreign_key_violations,
    })
}

/// Cleans an optional source quality value and rejects anything outside the
/// fixed set, without touching the source's other free-text fields.
fn validated_source_quality(quality: Option<&str>) -> rusqlite::Result<Option<&str>> {
    match clean_optional(quality) {
        None => Ok(None),
        Some(value) if matches!(value, "Original" | "Derivative" | "Authored" | "Uncertain") => {
            Ok(Some(value))
        }
        Some(_) => Err(rusqlite::Error::InvalidParameterName(
            "Source quality must be Original, Derivative, Authored, or Uncertain".into(),
        )),
    }
}

fn validate_fact_status(status: &str) -> rusqlite::Result<()> {
    if matches!(status, "Working" | "Supported" | "Disputed" | "Rejected") {
        Ok(())
    } else {
        Err(rusqlite::Error::InvalidParameterName(
            "Fact conclusion status must be Working, Supported, Disputed, or Rejected".into(),
        ))
    }
}

fn validate_date_qualifier(qualifier: &str) -> rusqlite::Result<()> {
    if matches!(
        qualifier,
        "Exact" | "About" | "Before" | "After" | "Between" | "Year only"
    ) {
        Ok(())
    } else {
        Err(rusqlite::Error::InvalidParameterName(
            "Date qualifier must be Exact, About, Before, After, Between, or Year only".into(),
        ))
    }
}

fn validate_structured_place(place: Option<&StructuredPlace>) -> rusqlite::Result<()> {
    let Some(place) = place else {
        return Ok(());
    };
    if place
        .latitude
        .is_some_and(|value| !value.is_finite() || !(-90.0..=90.0).contains(&value))
        || place
            .longitude
            .is_some_and(|value| !value.is_finite() || !(-180.0..=180.0).contains(&value))
    {
        return Err(rusqlite::Error::InvalidParameterName(
            "Latitude must be between -90 and 90 and longitude between -180 and 180".into(),
        ));
    }
    Ok(())
}

fn save_fact_place(
    connection: &Connection,
    fact_id: i64,
    place: Option<&StructuredPlace>,
) -> rusqlite::Result<()> {
    let Some(place) = place else {
        connection.execute("DELETE FROM fact_place WHERE fact_id=?1", [fact_id])?;
        return Ok(());
    };
    let locality = clean_optional(place.locality.as_deref());
    let region = clean_optional(place.region.as_deref());
    let country = clean_optional(place.country.as_deref());
    if locality.is_none()
        && region.is_none()
        && country.is_none()
        && place.latitude.is_none()
        && place.longitude.is_none()
    {
        connection.execute("DELETE FROM fact_place WHERE fact_id=?1", [fact_id])?;
        return Ok(());
    }
    connection.execute(
        "INSERT INTO fact_place(fact_id,locality,region,country,latitude,longitude) VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT(fact_id) DO UPDATE SET locality=excluded.locality, region=excluded.region, country=excluded.country, latitude=excluded.latitude, longitude=excluded.longitude",
        params![fact_id, locality, region, country, place.latitude, place.longitude],
    )?;
    Ok(())
}

fn parse_id(id: &str) -> rusqlite::Result<i64> {
    parse_prefixed(id, 'I')
}

fn parse_prefixed(id: &str, prefix: char) -> rusqlite::Result<i64> {
    id.strip_prefix(prefix)
        .and_then(|number| number.parse::<i64>().ok())
        .filter(|number| *number > 0)
        .ok_or_else(|| rusqlite::Error::InvalidParameterName(format!("Invalid ID: {id}")))
}

pub fn default_database_path() -> Result<PathBuf, &'static str> {
    #[cfg(target_os = "windows")]
    let root = std::env::var_os("APPDATA").ok_or("APPDATA is not set")?;
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME").ok_or("HOME is not set")?;
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .ok_or("HOME and XDG_DATA_HOME are not set")?;
    let root = PathBuf::from(root);
    #[cfg(target_os = "macos")]
    let root = root.join("Library/Application Support");
    Ok(root.join("Echelon").join("family.ech"))
}
