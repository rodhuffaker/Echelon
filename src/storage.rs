use crate::Person;
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};

pub struct Store {
    connection: Connection,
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
        if version > 3 {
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
        if version > 3 {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Unsupported database version: {version}"
            )));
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
        Ok(Self { connection })
    }

    pub fn add_person(&mut self, name: &str, place: Option<&str>) -> rusqlite::Result<Person> {
        self.connection.execute(
            "INSERT INTO person(name, birth_place) VALUES (?1, ?2)",
            params![name.trim(), place.map(str::trim).filter(|p| !p.is_empty())],
        )?;
        Ok(Person {
            id: format!("I{}", self.connection.last_insert_rowid()),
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
        let db_id = parse_id(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Name cannot be empty".into(),
            ));
        }
        let updated = self.connection.execute(
            "UPDATE person SET name = ?1, sex = ?2, birth_place = ?3, birth_date = ?4, death_date = ?5, death_place = ?6 WHERE id = ?7",
            params![name, clean_optional(sex), clean_optional(birth_place), clean_optional(birth_date), clean_optional(death_date), clean_optional(death_place), db_id],
        )?;
        if updated != 1 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.load_people()?
            .into_iter()
            .find(|p| p.id == id)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn remove_parent(&mut self, parent: &str, child: &str) -> rusqlite::Result<()> {
        let removed = self.connection.execute(
            "DELETE FROM parent_child WHERE parent_id = ?1 AND child_id = ?2",
            params![parse_id(parent)?, parse_id(child)?],
        )?;
        if removed != 1 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    /// Permanently delete a person along with their aliases and every
    /// parent/child link they are part of. Atomic: nothing changes unless the
    /// person existed and the whole deletion succeeds.
    pub fn delete_person(&mut self, id: &str) -> rusqlite::Result<()> {
        let db_id = parse_id(id)?;
        let tx = self.connection.transaction()?;
        tx.execute(
            "DELETE FROM parent_child WHERE parent_id = ?1 OR child_id = ?1",
            params![db_id],
        )?;
        tx.execute("DELETE FROM alias WHERE person_id = ?1", params![db_id])?;
        let removed = tx.execute("DELETE FROM person WHERE id = ?1", params![db_id])?;
        if removed != 1 {
            // Dropping `tx` without commit rolls back the link/alias deletes.
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.commit()?;
        Ok(())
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
        let tx = self.connection.transaction()?;
        let mut id_of: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::with_capacity(tree.people.len());
        for person in &tree.people {
            let name = person.name.trim();
            let name = if name.is_empty() { "Unknown" } else { name };
            tx.execute(
                "INSERT INTO person(name, birth_place, birth_date, death_date, death_place, sex)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    name,
                    clean_optional(person.birth_place.as_deref()),
                    clean_optional(person.birth_date.as_deref()),
                    clean_optional(person.death_date.as_deref()),
                    clean_optional(person.death_place.as_deref()),
                    clean_optional(person.sex.as_deref()),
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
        for (parent_xref, child_xref) in &tree.links {
            if let (Some(&parent_id), Some(&child_id)) = (
                id_of.get(parent_xref.as_str()),
                id_of.get(child_xref.as_str()),
            ) {
                if parent_id != child_id {
                    tx.execute(
                        "INSERT OR IGNORE INTO parent_child(parent_id, child_id) VALUES (?1, ?2)",
                        params![parent_id, child_id],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(tree.people.len())
    }

    pub fn add_alias(&mut self, person: &str, value: &str) -> rusqlite::Result<()> {
        let value = value.trim();
        if value.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Alias cannot be empty".into(),
            ));
        }
        self.connection.execute(
            "INSERT INTO alias(person_id, value) VALUES (?1, ?2)",
            params![parse_id(person)?, value],
        )?;
        Ok(())
    }

    pub fn remove_alias(&mut self, person: &str, value: &str) -> rusqlite::Result<()> {
        let removed = self.connection.execute(
            "DELETE FROM alias WHERE person_id = ?1 AND value = ?2",
            params![parse_id(person)?, value],
        )?;
        if removed != 1 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    pub fn load_people(&self) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self
            .connection
            .prepare("SELECT id, name, birth_place, birth_date, death_date, death_place, sex FROM person ORDER BY id")?;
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
        Ok(people)
    }
    pub fn add_parent(&mut self, parent: &str, child: &str) -> rusqlite::Result<()> {
        let parent_id = parse_id(parent)?;
        let child_id = parse_id(child)?;
        if parent_id == child_id {
            return Err(rusqlite::Error::InvalidParameterName(
                "A person cannot be their own parent".into(),
            ));
        }
        let creates_cycle: bool = self.connection.query_row(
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
        self.connection.execute(
            "INSERT INTO parent_child(parent_id, child_id) VALUES (?1, ?2)",
            params![parent_id, child_id],
        )?;
        Ok(())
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
}

fn clean_optional(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

fn parse_id(id: &str) -> rusqlite::Result<i64> {
    id.strip_prefix('I')
        .and_then(|number| number.parse::<i64>().ok())
        .filter(|number| *number > 0)
        .ok_or_else(|| rusqlite::Error::InvalidParameterName(format!("Invalid person ID: {id}")))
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
