//! Transactional row journals keep undo proportional to the actual change.
//! SQLite's backup API creates consistent snapshots, including WAL contents.
use crate::storage::{HistoryEntry, Store};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const HISTORY_LIMIT: i64 = 50;
const BACKUP_LIMIT: usize = 10;
const BACKUP_INTERVAL: Duration = Duration::from_secs(15 * 60);

fn io_error(error: std::io::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(error))
}

pub(crate) fn initialize_history(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch("BEGIN IMMEDIATE;
        CREATE TABLE IF NOT EXISTS _undo_action (
            id INTEGER PRIMARY KEY AUTOINCREMENT, label TEXT NOT NULL, applied INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS _undo_change (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            action_id INTEGER NOT NULL REFERENCES _undo_action(id) ON DELETE CASCADE,
            undo_sql TEXT NOT NULL, redo_sql TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS _undo_change_action ON _undo_change(action_id, id);
        CREATE TABLE IF NOT EXISTS _undo_state (
            id INTEGER PRIMARY KEY CHECK(id=1), action_id INTEGER, replaying INTEGER NOT NULL DEFAULT 0
        );
        INSERT OR IGNORE INTO _undo_state(id) VALUES (1);
        CREATE TABLE IF NOT EXISTS _undo_meta (
            id INTEGER PRIMARY KEY CHECK(id=1), trigger_version INTEGER NOT NULL DEFAULT 0
        );
        INSERT OR IGNORE INTO _undo_meta(id) VALUES (1);
    ")?;
    let result = (|| {
        let trigger_version: i64 = connection.query_row(
            "SELECT trigger_version FROM _undo_meta WHERE id=1",
            [],
            |row| row.get(0),
        )?;
        for (table, column, kind) in [
            ("_undo_action", "created_at", "TEXT"),
            ("_undo_action", "summary", "TEXT"),
            ("_undo_action", "record_count", "INTEGER"),
            ("_undo_change", "detail", "TEXT"),
            ("_undo_change", "table_name", "TEXT"),
        ] {
            let present: bool = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name=?2)",
                params![table, column],
                |row| row.get(0),
            )?;
            if !present {
                connection
                    .execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind};"))?;
            }
        }
        connection.execute("UPDATE _undo_action SET record_count=(SELECT count(*) FROM _undo_change WHERE action_id=_undo_action.id) WHERE record_count IS NULL", [])?;
        for (table, columns, keys) in [
            (
                "person",
                "id,name,birth_place,birth_date,death_date,death_place,sex,favorite,notes",
                "id",
            ),
            (
                "parent_child",
                "parent_id,child_id,relationship_type,date,place,note",
                "parent_id,child_id",
            ),
            ("alias", "person_id,value", "person_id,value"),
            (
                "source",
                "id,title,detail,source_type,creator,publication,repository,source_date,transcription,research_notes,quality,repository_id,collection_id",
                "id",
            ),
            ("repository", "id,name,address,url,contact,notes", "id"),
            ("collection", "id,repository_id,name,description", "id"),
            ("gedcom_opaque_record", "id,record_text", "id"),
            (
                "event",
                "id,kind,person_id,partner_id,date,place,source_id,partnership_type",
                "id",
            ),
            (
                "research_item",
                "id,person_id,text,done,priority,due_date,completion_note,related_person_id,place,source_id",
                "id",
            ),
            (
                "media",
                "id,path,kind,caption,media_date,place,source_id,notes",
                "id",
            ),
            ("media_person", "media_id,person_id", "media_id,person_id"),
            (
                "fact",
                "id,person_id,kind,value,date,place,note,status,date_qualifier",
                "id",
            ),
            (
                "fact_source",
                "fact_id,source_id,detail",
                "fact_id,source_id",
            ),
            (
                "fact_place",
                "fact_id,locality,region,country,latitude,longitude",
                "fact_id",
            ),
            (
                "parent_child_source",
                "parent_id,child_id,source_id,detail",
                "parent_id,child_id,source_id",
            ),
        ] {
            let value = |row: &str, column: &str| {
                format!(
                    "CASE WHEN typeof({row}.{column})='text' THEN 'CAST(X''' || hex({row}.{column}) || ''' AS TEXT)' ELSE quote({row}.{column}) END"
                )
            };
            let values = |row: &str| {
                columns
                    .split(',')
                    .map(|column| value(row, column))
                    .collect::<Vec<_>>()
                    .join(" || ',' || ")
            };
            let predicate = |row: &str| {
                keys.split(',')
                    .map(|key| format!("'{key}=' || {}", value(row, key)))
                    .collect::<Vec<_>>()
                    .join(" || ' AND ' || ")
            };
            let insert = |row: &str| {
                format!(
                    "'INSERT INTO {table}({columns}) VALUES (' || {} || ');'",
                    values(row)
                )
            };
            let delete =
                |row: &str| format!("'DELETE FROM {table} WHERE ' || {} || ';'", predicate(row));
            let update = |row: &str, key_row: &str| {
                let assignments = columns
                    .split(',')
                    .map(|column| format!("'{column}=' || {}", value(row, column)))
                    .collect::<Vec<_>>()
                    .join(" || ',' || ");
                format!(
                    "'UPDATE {table} SET ' || {assignments} || ' WHERE ' || {} || ';'",
                    predicate(key_row)
                )
            };
            for (operation, undo, redo) in [
                ("INSERT", delete("NEW"), insert("NEW")),
                ("DELETE", insert("OLD"), delete("OLD")),
                ("UPDATE", update("OLD", "NEW"), update("NEW", "OLD")),
            ] {
                if trigger_version < 13 {
                    connection.execute_batch(&format!(
                        "DROP TRIGGER IF EXISTS _undo_{table}_{operation};"
                    ))?;
                }
                let detail = change_description(table, operation);
                connection.execute_batch(&format!(
                    "CREATE TRIGGER IF NOT EXISTS _undo_{table}_{operation} AFTER {operation} ON {table}
                     WHEN (SELECT action_id IS NOT NULL AND replaying = 0 FROM _undo_state WHERE id=1)
                     BEGIN
                       INSERT INTO _undo_change(action_id,undo_sql,redo_sql,detail,table_name)
                       VALUES ((SELECT action_id FROM _undo_state WHERE id=1), {undo}, {redo}, {detail}, '{table}');
                     END;"
                ))?;
            }
        }
        connection.execute("UPDATE _undo_meta SET trigger_version=13 WHERE id=1", [])?;
        connection.execute_batch("COMMIT;")
    })();
    if result.is_err() {
        let _ = connection.execute_batch("ROLLBACK;");
    }
    result
}

fn change_description(table: &str, operation: &str) -> String {
    let row = if operation == "DELETE" { "OLD" } else { "NEW" };
    let verb = match operation {
        "INSERT" => "Added",
        "DELETE" => "Removed",
        _ => "Edited",
    };
    let person = |column: &str| {
        format!(
            "COALESCE((SELECT name FROM person WHERE id={row}.{column}), 'I' || {row}.{column})"
        )
    };
    let differences = |fields: &[(&str, &str)]| {
        fields.iter().map(|(column, label)| format!(
        " || CASE WHEN OLD.{column} IS NOT NEW.{column} THEN char(10) || '{label}: ' || COALESCE(CAST(OLD.{column} AS TEXT),'Not recorded') || ' → ' || COALESCE(CAST(NEW.{column} AS TEXT),'Not recorded') ELSE '' END"
    )).collect::<String>()
    };
    match table {
        "person" => {
            let mut text = format!("'{verb} person: ' || {row}.name || ' (I' || {row}.id || ')'");
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("name", "Name"),
                    ("sex", "Sex"),
                    ("birth_date", "Birth date"),
                    ("birth_place", "Birth place"),
                    ("death_date", "Death date"),
                    ("death_place", "Death place"),
                    ("favorite", "Favorite"),
                    ("notes", "Notes"),
                ]));
            }
            text
        }
        "parent_child" => {
            let mut text = format!(
                "'{verb} parent link: ' || {} || ' → ' || {}",
                person("parent_id"),
                person("child_id")
            );
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("relationship_type", "Relationship type"),
                    ("date", "Date"),
                    ("place", "Place"),
                    ("note", "Note"),
                ]));
            }
            text
        }
        "alias" => format!(
            "'{verb} alternate name: ' || {row}.value || ' for ' || {}",
            person("person_id")
        ),
        "source" => {
            let mut text = format!("'{verb} source: ' || {row}.title");
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("title", "Title"),
                    ("detail", "Details"),
                    ("source_type", "Type"),
                    ("creator", "Creator"),
                    ("publication", "Publication"),
                    ("repository", "Repository"),
                    ("source_date", "Date"),
                    ("transcription", "Transcription"),
                    ("research_notes", "Research notes"),
                    ("quality", "Quality"),
                    ("repository_id", "Repository ID"),
                    ("collection_id", "Collection ID"),
                ]));
            }
            text
        }
        "event" => {
            let mut text = format!(
                "'{verb} ' || {row}.kind || ': ' || {} || CASE WHEN {row}.partner_id IS NOT NULL THEN ' + ' || {} ELSE '' END",
                person("person_id"),
                person("partner_id")
            );
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("kind", "Event"),
                    ("partner_id", "Partner ID"),
                    ("date", "Date"),
                    ("place", "Place"),
                    ("source_id", "Source ID"),
                    ("partnership_type", "Partnership type"),
                ]));
            }
            text
        }
        "research_item" => {
            let mut text = format!(
                "'{verb} research item: ' || {row}.text || ' for ' || {}",
                person("person_id")
            );
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("text", "Question"),
                    ("done", "Completed"),
                    ("priority", "Priority"),
                    ("due_date", "Due date"),
                    ("completion_note", "Completion note"),
                    ("related_person_id", "Related person ID"),
                    ("place", "Place"),
                    ("source_id", "Source ID"),
                ]));
            }
            text
        }
        "fact" => {
            let mut text = format!(
                "'{verb} fact: ' || {row}.kind || ' for ' || {}",
                person("person_id")
            );
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("kind", "Type"),
                    ("value", "Value"),
                    ("date", "Date"),
                    ("place", "Place"),
                    ("note", "Note"),
                    ("status", "Conclusion status"),
                    ("date_qualifier", "Date qualifier"),
                ]));
            }
            text
        }
        "fact_source" => format!(
            "'{verb} fact citation: ' || COALESCE((SELECT title FROM source WHERE id={row}.source_id), 'S' || {row}.source_id) || ' on ' || COALESCE((SELECT kind FROM fact WHERE id={row}.fact_id), 'fact')"
        ),
        "parent_child_source" => format!(
            "'{verb} relationship citation: ' || COALESCE((SELECT title FROM source WHERE id={row}.source_id), 'S' || {row}.source_id) || ' for ' || {} || ' → ' || {}",
            person("parent_id"),
            person("child_id")
        ),
        "fact_place" => {
            let mut text = format!(
                "'{verb} structured place for ' || COALESCE((SELECT p.name FROM person p JOIN fact f ON f.person_id=p.id WHERE f.id={row}.fact_id), 'fact')"
            );
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("locality", "Locality"),
                    ("region", "Region"),
                    ("country", "Country"),
                    ("latitude", "Latitude"),
                    ("longitude", "Longitude"),
                ]));
            }
            text
        }
        "repository" => {
            let mut text = format!("'{verb} repository: ' || {row}.name");
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("name", "Name"),
                    ("address", "Address"),
                    ("url", "URL"),
                    ("contact", "Contact"),
                    ("notes", "Notes"),
                ]));
            }
            text
        }
        "collection" => {
            let mut text = format!("'{verb} collection: ' || {row}.name");
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("repository_id", "Repository ID"),
                    ("name", "Name"),
                    ("description", "Description"),
                ]));
            }
            text
        }
        "gedcom_opaque_record" => {
            format!("'{verb} preserved GEDCOM record: ' || substr({row}.record_text, 1, 120)")
        }
        "media" => {
            let mut text = format!("'{verb} media: ' || COALESCE({row}.caption, {row}.path)");
            if operation == "UPDATE" {
                text.push_str(&differences(&[
                    ("caption", "Caption"),
                    ("media_date", "Date"),
                    ("place", "Place"),
                    ("source_id", "Source ID"),
                    ("notes", "Notes"),
                ]));
            }
            text
        }
        "media_person" => format!(
            "'{verb} media link: ' || COALESCE((SELECT caption FROM media WHERE id={row}.media_id), 'a media record') || ' ↔ ' || {}",
            person("person_id")
        ),
        _ => unreachable!(),
    }
}

impl Store {
    pub fn undo_label(&self) -> Option<&str> {
        self.undo_label.as_deref()
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo_label.as_deref()
    }

    pub(crate) fn refresh_history(&mut self) -> rusqlite::Result<()> {
        self.undo_label = self
            .connection
            .query_row(
                "SELECT label FROM _undo_action WHERE applied=1 ORDER BY id DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        self.redo_label = self
            .connection
            .query_row(
                "SELECT label FROM _undo_action WHERE applied=0 ORDER BY id LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        self.history = self.connection.prepare(
            "SELECT a.id,a.label,COALESCE(a.summary,a.label),datetime(a.created_at,'localtime'),a.applied,
             a.record_count FROM _undo_action a ORDER BY a.id DESC"
        )?.query_map([], |row| Ok(HistoryEntry { id: row.get(0)?, label: row.get(1)?, summary: row.get(2)?,
            created_at: row.get(3)?, applied: row.get(4)?, record_count: row.get::<_, i64>(5)? as usize }))?.collect::<rusqlite::Result<_>>()?;
        Ok(())
    }

    pub fn recent_edits(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn edit_details(&self, id: i64) -> rusqlite::Result<Vec<String>> {
        self.connection.prepare("SELECT detail FROM _undo_change WHERE action_id=?1 AND detail IS NOT NULL ORDER BY id LIMIT 200")?
            .query_map([id], |row| row.get(0))?.collect()
    }

    pub fn undo_through(&mut self, id: i64) -> rusqlite::Result<usize> {
        self.replay_through(id, false)
    }
    pub fn redo_through(&mut self, id: i64) -> rusqlite::Result<usize> {
        self.replay_through(id, true)
    }

    fn replay_through(&mut self, id: i64, redo: bool) -> rusqlite::Result<usize> {
        if self.inside_action {
            return Err(rusqlite::Error::InvalidParameterName(
                "Finish the current edit first".into(),
            ));
        }
        self.automatic_backup(false)?;
        self.connection
            .execute_batch("SAVEPOINT echelon_history_range;")?;
        let result = (|| {
            let applied: bool = self.connection.query_row(
                "SELECT applied FROM _undo_action WHERE id=?1",
                [id],
                |row| row.get(0),
            )?;
            if applied == redo {
                return Err(rusqlite::Error::InvalidParameterName(
                    "That edit is already in the requested state".into(),
                ));
            }
            let query = if redo {
                "SELECT count(*) FROM _undo_action WHERE applied=0 AND id<=?1"
            } else {
                "SELECT count(*) FROM _undo_action WHERE applied=1 AND id>=?1"
            };
            let count: usize = self
                .connection
                .query_row(query, [id], |row| Ok(row.get::<_, i64>(0)? as usize))?;
            for _ in 0..count {
                self.replay(redo)?;
            }
            self.connection
                .execute_batch("RELEASE echelon_history_range;")?;
            Ok(count)
        })();
        if result.is_err() {
            let _ = self
                .connection
                .execute_batch("ROLLBACK TO echelon_history_range; RELEASE echelon_history_range;");
        }
        self.refresh_history()?;
        result
    }

    /// One user action can contain several storage operations (e.g. name + sex).
    /// Failed actions roll back their data and journal and preserve the redo branch.
    pub fn edit<T>(
        &mut self,
        label: &str,
        operation: impl FnOnce(&mut Self) -> rusqlite::Result<T>,
    ) -> rusqlite::Result<T> {
        if self.inside_action {
            return operation(self);
        }
        self.automatic_backup(matches!(label, "Import GEDCOM" | "Delete person"))?;
        self.connection.execute_batch("SAVEPOINT echelon_edit;")?;
        let result = (|| {
            self.connection
                .execute("INSERT INTO _undo_action(label,created_at) VALUES (?1,strftime('%Y-%m-%d %H:%M:%f','now'))", [label])?;
            let action = self.connection.last_insert_rowid();
            self.connection
                .execute("UPDATE _undo_state SET action_id=?1 WHERE id=1", [action])?;
            self.inside_action = true;
            let result = operation(self);
            self.inside_action = false;
            let value = result?;
            self.connection
                .execute("UPDATE _undo_state SET action_id=NULL WHERE id=1", [])?;
            let count: i64 = self.connection.query_row(
                "SELECT count(*) FROM _undo_change WHERE action_id=?1",
                [action],
                |row| row.get(0),
            )?;
            if count == 0 {
                self.connection
                    .execute("DELETE FROM _undo_action WHERE id=?1", [action])?;
            } else {
                let detail: Option<String> = self.connection.query_row(
                    "SELECT detail FROM _undo_change WHERE action_id=?1 ORDER BY (table_name='person') DESC,id LIMIT 1",
                    [action], |row| row.get(0))?;
                let summary = if label == "Import GEDCOM" {
                    format!("Imported GEDCOM ({count} record changes)")
                } else {
                    detail
                        .as_deref()
                        .and_then(|detail| detail.lines().next())
                        .unwrap_or(label)
                        .to_owned()
                };
                self.connection.execute(
                    "UPDATE _undo_action SET summary=?1,record_count=?2 WHERE id=?3",
                    params![summary, count, action],
                )?;
                self.connection
                    .execute("DELETE FROM _undo_action WHERE applied=0", [])?;
                self.connection.execute("DELETE FROM _undo_action WHERE id NOT IN (SELECT id FROM _undo_action ORDER BY id DESC LIMIT ?1)", [HISTORY_LIMIT])?;
            }
            self.connection.execute_batch("RELEASE echelon_edit;")?;
            Ok(value)
        })();
        if result.is_err() {
            self.inside_action = false;
            let _ = self
                .connection
                .execute_batch("ROLLBACK TO echelon_edit; RELEASE echelon_edit;");
        }
        self.refresh_history()?;
        result
    }

    pub fn undo(&mut self) -> rusqlite::Result<Option<String>> {
        self.replay(false)
    }
    pub fn redo(&mut self) -> rusqlite::Result<Option<String>> {
        self.replay(true)
    }

    fn replay(&mut self, redo: bool) -> rusqlite::Result<Option<String>> {
        if self.inside_action {
            return Err(rusqlite::Error::InvalidParameterName(
                "Finish the current edit before undoing".into(),
            ));
        }
        if self.connection.is_autocommit() {
            self.automatic_backup(false)?;
        }
        self.connection.execute_batch("SAVEPOINT echelon_replay;")?;
        let result = (|| {
            let query = if redo {
                "SELECT id,label FROM _undo_action WHERE applied=0 ORDER BY id LIMIT 1"
            } else {
                "SELECT id,label FROM _undo_action WHERE applied=1 ORDER BY id DESC LIMIT 1"
            };
            let action: Option<(i64, String)> = self
                .connection
                .query_row(query, [], |row| Ok((row.get(0)?, row.get(1)?)))
                .optional()?;
            let Some((id, label)) = action else {
                self.connection.execute_batch("RELEASE echelon_replay;")?;
                return Ok(None);
            };
            let sql = if redo {
                "SELECT redo_sql FROM _undo_change WHERE action_id=?1 ORDER BY id"
            } else {
                "SELECT undo_sql FROM _undo_change WHERE action_id=?1 ORDER BY id DESC"
            };
            let statements = self
                .connection
                .prepare(sql)?
                .query_map([id], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            self.connection
                .execute("UPDATE _undo_state SET replaying=1 WHERE id=1", [])?;
            for statement in statements {
                self.connection.execute_batch(&statement)?;
            }
            self.connection.execute(
                "UPDATE _undo_action SET applied=?1 WHERE id=?2",
                params![redo, id],
            )?;
            self.connection.execute_batch(
                "UPDATE _undo_state SET replaying=0 WHERE id=1; RELEASE echelon_replay;",
            )?;
            Ok(Some(label))
        })();
        if result.is_err() {
            let _ = self
                .connection
                .execute_batch("ROLLBACK TO echelon_replay; RELEASE echelon_replay;");
        }
        self.refresh_history()?;
        result
    }

    fn automatic_backup(&mut self, force: bool) -> rusqlite::Result<()> {
        if force
            || self
                .last_backup
                .is_none_or(|last| last.elapsed() >= BACKUP_INTERVAL)
        {
            create_backup(&self.connection, &self.database_path)?;
            self.last_backup = Some(Instant::now());
        }
        Ok(())
    }

    pub fn backup_directory(&self) -> PathBuf {
        backup_directory(&self.database_path)
    }

    pub fn backups(&self) -> rusqlite::Result<Vec<PathBuf>> {
        list_backups(&self.database_path)
    }

    pub fn backup_now(&mut self) -> rusqlite::Result<PathBuf> {
        let path = create_backup(&self.connection, &self.database_path)?;
        self.last_backup = Some(Instant::now());
        Ok(path)
    }

    /// Recovery always creates a fresh database; the current one is left intact.
    pub fn restore_copy(&self, backup: &Path) -> rusqlite::Result<PathBuf> {
        if !self.backups()?.contains(&backup.to_path_buf()) {
            return Err(rusqlite::Error::InvalidPath(backup.to_path_buf()));
        }
        let source =
            Connection::open_with_flags(backup, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        source.prepare("SELECT id,name FROM person LIMIT 0")?;
        let stem = self
            .database_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let name = format!("{stem}-recovered-{}.ech", timestamp(&source)?);
        let target = self.database_path.with_file_name(name);
        copy_database(&source, &target)?;
        Ok(target)
    }
}

fn backup_directory(database: &Path) -> PathBuf {
    let mut name = database.file_name().unwrap_or_default().to_os_string();
    name.push(".backups");
    database.with_file_name(name)
}

fn timestamp(connection: &Connection) -> rusqlite::Result<String> {
    let date: String = connection.query_row(
        "SELECT strftime('%Y-%m-%d_%H-%M-%S','now','localtime')",
        [],
        |row| row.get(0),
    )?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    Ok(format!("{date}-{nanos:09}"))
}

fn copy_database(connection: &Connection, target: &Path) -> rusqlite::Result<()> {
    // Reserve exclusively so neither backup nor restore can overwrite a file.
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(io_error)?;
    if let Err(error) = connection.backup(rusqlite::MAIN_DB, target, None) {
        let _ = std::fs::remove_file(target);
        return Err(error);
    }
    Ok(())
}

pub(crate) fn create_backup(connection: &Connection, database: &Path) -> rusqlite::Result<PathBuf> {
    let directory = backup_directory(database);
    std::fs::create_dir_all(&directory).map_err(io_error)?;
    let target = directory.join(format!("echelon-backup-{}.ech", timestamp(connection)?));
    copy_database(connection, &target)?;
    // Only retire our own snapshots after a new one has completed successfully.
    let backups = list_backups(database)?;
    for old in backups
        .into_iter()
        .filter(|path| path != &target)
        .skip(BACKUP_LIMIT - 1)
    {
        std::fs::remove_file(old).map_err(io_error)?;
    }
    Ok(target)
}

fn list_backups(database: &Path) -> rusqlite::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(backup_directory(database)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(io_error(error)),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(io_error)?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let owned = name
            .strip_prefix("echelon-backup-")
            .and_then(|name| name.strip_suffix(".ech"))
            .is_some_and(|stamp| {
                stamp.len() == 29
                    && stamp.bytes().enumerate().all(|(index, byte)| match index {
                        4 | 7 | 13 | 16 | 19 => byte == b'-',
                        10 => byte == b'_',
                        _ => byte.is_ascii_digit(),
                    })
            });
        if entry.file_type().map_err(io_error)?.is_file() && owned {
            paths.push(entry.path());
        }
    }
    paths.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_edits_share_a_backup_until_the_interval_expires() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("interval.ech")).unwrap();
        store.add_person("First", None).unwrap();
        store.add_person("Second", None).unwrap();
        assert_eq!(store.backups().unwrap().len(), 1);
        store.last_backup = Some(Instant::now() - BACKUP_INTERVAL - Duration::from_secs(1));
        store.add_person("Third", None).unwrap();
        let backups = store.backups().unwrap();
        assert_eq!(backups.len(), 2);
        let snapshot =
            Connection::open_with_flags(&backups[0], rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            snapshot
                .query_row("SELECT count(*) FROM person", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
    }
}
