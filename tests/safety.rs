use echelon::storage::Store;

fn state(store: &Store) -> String {
    format!(
        "{:?}\n{:?}\n{:?}\n{:?}",
        store.load_people().unwrap(),
        store.all_links().unwrap(),
        store.load_events().unwrap(),
        store.load_sources().unwrap()
    )
}

#[test]
fn grouped_actions_undo_and_redo_all_fields_and_survive_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("family.ech");
    let mut store = Store::open(&path).unwrap();
    let empty = state(&store);
    let person = store
        .edit("Add complete profile", |store| {
            let person = store.add_person("José O'Neil\n\0Piña", Some("Montréal"))?;
            store.update_profile(
                &person.id,
                &person.name,
                Some("M"),
                Some("Montréal"),
                Some("1900"),
                Some("1970"),
                Some("Paris"),
            )?;
            store.add_alias(&person.id, "Joe's \0nickname")?;
            Ok(person)
        })
        .unwrap();
    let full = state(&store);
    assert_eq!(store.undo_label(), Some("Add complete profile"));
    assert_eq!(
        store.undo().unwrap().as_deref(),
        Some("Add complete profile")
    );
    assert_eq!(state(&store), empty);
    assert!(store.undo().unwrap().is_none());
    drop(store);
    let mut store = Store::open_existing(&path).unwrap();
    assert_eq!(store.redo_label(), Some("Add complete profile"));
    store.redo().unwrap();
    assert_eq!(state(&store), full);
    store.remove_alias(&person.id, "Joe's \0nickname").unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), full);
    store
        .update_profile(&person.id, "Changed", None, None, None, None, None)
        .unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), full);
}

#[test]
fn failed_compound_actions_roll_back_and_preserve_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("tree.ech")).unwrap();
    store.add_person("Keep", None).unwrap();
    store.add_person("Redo me", None).unwrap();
    store.undo().unwrap();
    let before = state(&store);
    assert!(
        store
            .edit("Failed edit", |store| {
                store.add_person("Must roll back", None)?;
                store.add_parent("I999", "I1000")
            })
            .is_err()
    );
    assert_eq!(state(&store), before);
    assert_eq!(store.redo_label(), Some("Add person"));
    store.redo().unwrap();
    assert_eq!(store.load_people().unwrap().len(), 2);
    store.undo().unwrap();
    store.add_person("New branch", None).unwrap();
    assert!(store.redo_label().is_none());
    assert!(store.redo().unwrap().is_none());
}

#[test]
fn deleting_a_person_restores_aliases_links_events_and_source_citations() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("family.ech")).unwrap();
    let a = store.add_person("Parent", None).unwrap();
    let b = store.add_person("Spouse", None).unwrap();
    let child = store.add_person("Child", None).unwrap();
    store.add_parent(&a.id, &child.id).unwrap();
    store.add_parent(&b.id, &child.id).unwrap();
    store.add_alias(&a.id, "Nickname").unwrap();
    let source = store
        .add_source("Marriage register", Some("Page 2's record"))
        .unwrap();
    let marriage = store
        .add_event(
            "Marriage",
            &a.id,
            Some(&b.id),
            Some("2000"),
            Some("Phoenix"),
            Some(&source.id),
        )
        .unwrap();
    let before = state(&store);
    store.delete_person(&a.id).unwrap();
    let deleted = state(&store);
    assert_ne!(before, deleted);
    store.undo().unwrap();
    assert_eq!(state(&store), before);
    store.redo().unwrap();
    assert_eq!(state(&store), deleted);
    store.undo().unwrap();
    store.delete_source(&source.id).unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), before);
    store
        .update_event(&marriage.id, "Marriage", Some(&b.id), None, None, None)
        .unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), before);
    store.delete_event(&marriage.id).unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), before);
    store.remove_parent(&a.id, &child.id).unwrap();
    store.undo().unwrap();
    assert_eq!(state(&store), before);
}

#[test]
fn import_is_one_undo_step_and_redo_uses_the_same_ids() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("tree.ech")).unwrap();
    store.add_person("Existing", None).unwrap();
    let before = state(&store);
    let text = "0 @A@ INDI\n1 NAME Alex /One/\n1 NAME Alias\n0 @B@ INDI\n1 NAME Blair /Two/\n0 @C@ INDI\n1 NAME Child\n0 @F@ FAM\n1 HUSB @A@\n1 WIFE @B@\n1 MARR\n2 DATE 2000\n1 CHIL @C@\n0 TRLR\n";
    store
        .import_gedcom(&echelon::gedcom::parse(text).unwrap())
        .unwrap();
    let imported = state(&store);
    assert_eq!(store.undo_label(), Some("Import GEDCOM"));
    store.undo().unwrap();
    assert_eq!(state(&store), before);
    store.redo().unwrap();
    assert_eq!(state(&store), imported);
    assert!(store.backups().unwrap().len() >= 2);
}

#[test]
fn history_is_bounded_to_fifty_actions() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("tree.ech")).unwrap();
    for i in 0..60 {
        store.add_person(&format!("Person {i}"), None).unwrap();
    }
    let mut count = 0;
    while store.undo().unwrap().is_some() {
        count += 1;
    }
    assert_eq!(count, 50);
    assert_eq!(store.load_people().unwrap().len(), 10);
}

#[test]
fn backups_capture_wal_and_restore_to_a_new_file_with_original_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("family.ech");
    let mut store = Store::open(&path).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("PRAGMA journal_mode=WAL;")
        .unwrap();
    store.add_person("Before", None).unwrap();
    let before = state(&store);
    let backup = store.backup_now().unwrap();
    store.add_person("After", None).unwrap();
    let after = state(&store);
    let restored = store.restore_copy(&backup).unwrap();
    assert_ne!(restored, path);
    let recovered = Store::open_existing(&restored).unwrap();
    assert_eq!(state(&recovered), before);
    assert_eq!(state(&store), after);
    assert_eq!(state(&Store::open_existing(&path).unwrap()), after);
}

#[test]
fn backup_retention_keeps_ten_and_leaves_unrelated_files_alone() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("tree.ech")).unwrap();
    store.add_person("Person", None).unwrap();
    let unrelated = store
        .backup_directory()
        .join("echelon-backup-my-manual-copy.ech");
    std::fs::write(&unrelated, "keep me").unwrap();
    for _ in 0..12 {
        store.backup_now().unwrap();
    }
    assert_eq!(store.backups().unwrap().len(), 10);
    assert_eq!(std::fs::read_to_string(unrelated).unwrap(), "keep me");
}

#[test]
fn backup_failure_prevents_the_change_and_leaves_no_undo_record() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("blocked.ech")).unwrap();
    std::fs::write(store.backup_directory(), "not a directory").unwrap();
    assert!(store.add_person("Must not be saved", None).is_err());
    assert!(store.load_people().unwrap().is_empty());
    assert!(store.undo_label().is_none());
}

#[test]
fn version_four_is_backed_up_before_migration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.ech");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE person(id INTEGER PRIMARY KEY,name TEXT,birth_place TEXT,birth_date TEXT,death_date TEXT,death_place TEXT,sex TEXT);
        CREATE TABLE parent_child(parent_id INTEGER,child_id INTEGER,PRIMARY KEY(parent_id,child_id));
        CREATE TABLE alias(person_id INTEGER,value TEXT,PRIMARY KEY(person_id,value));
        CREATE TABLE source(id INTEGER PRIMARY KEY,title TEXT,detail TEXT);
        CREATE TABLE event(id INTEGER PRIMARY KEY,kind TEXT,person_id INTEGER,partner_id INTEGER,date TEXT,place TEXT,source_id INTEGER);
        INSERT INTO person(id,name) VALUES (1,'Legacy Person'); PRAGMA user_version=4;").unwrap();
    drop(db);
    let store = Store::open_existing(&path).unwrap();
    assert_eq!(store.load_people().unwrap()[0].name, "Legacy Person");
    assert!(store.undo_label().is_none());
    let backups = store.backups().unwrap();
    assert_eq!(backups.len(), 1);
    let snapshot = rusqlite::Connection::open(&backups[0]).unwrap();
    assert_eq!(
        snapshot
            .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        4
    );
    assert_eq!(
        snapshot
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name='_undo_action'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[test]
fn undo_history_stays_with_its_database() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.ech");
    let b = dir.path().join("b.ech");
    let mut first = Store::open(&a).unwrap();
    first.add_person("First", None).unwrap();
    let mut second = Store::open(&b).unwrap();
    second.add_person("Second", None).unwrap();
    second.undo().unwrap();
    assert!(second.load_people().unwrap().is_empty());
    assert_eq!(first.load_people().unwrap()[0].name, "First");
    first.undo().unwrap();
    assert!(first.load_people().unwrap().is_empty());
    second.redo().unwrap();
    assert_eq!(second.load_people().unwrap()[0].name, "Second");
    assert!(first.load_people().unwrap().is_empty());
}

#[test]
fn failed_redo_rolls_back_the_whole_group_and_can_be_retried() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("atomic.ech");
    let mut store = Store::open(&path).unwrap();
    store
        .edit("Two people", |store| {
            store.add_person("First", None)?;
            store.add_person("Second", None)
        })
        .unwrap();
    store.undo().unwrap();
    let external = rusqlite::Connection::open(&path).unwrap();
    external
        .execute(
            "INSERT INTO person(id,name) VALUES (2,'Conflicting row')",
            [],
        )
        .unwrap();
    assert!(store.redo().is_err());
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Conflicting row");
    assert_eq!(store.redo_label(), Some("Two people"));
    external
        .execute("DELETE FROM person WHERE id=2", [])
        .unwrap();
    store.redo().unwrap();
    assert_eq!(store.load_people().unwrap().len(), 2);
}

#[test]
fn recent_edits_describe_changes_and_keep_timestamps_and_status_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.ech");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("Alex", None).unwrap();
    store
        .update_profile(
            &person.id,
            "Alex Updated",
            None,
            Some("Phoenix"),
            None,
            None,
            None,
        )
        .unwrap();
    let history = store.recent_edits().to_vec();
    assert_eq!(history.len(), 2);
    assert!(history[0].summary.contains("Alex Updated"));
    assert!(history[1].summary.contains("Alex"));
    assert!(
        history
            .iter()
            .all(|entry| entry.created_at.is_some() && entry.applied && entry.record_count > 0)
    );
    let detail = store.edit_details(history[0].id).unwrap().join("\n");
    assert!(detail.contains("Name: Alex → Alex Updated"));
    assert!(detail.contains("Birth place: Not recorded → Phoenix"));
    drop(store);
    let mut store = Store::open_existing(&path).unwrap();
    assert_eq!(store.recent_edits(), history);
    store.undo().unwrap();
    assert!(!store.recent_edits()[0].applied);
    assert!(store.recent_edits()[1].applied);
    store.redo().unwrap();
    assert_eq!(store.recent_edits(), history);
}

#[test]
fn undo_and_redo_through_a_history_entry_preserve_dependency_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("range.ech")).unwrap();
    let a = store.add_person("Parent", None).unwrap();
    let b = store.add_person("Child", None).unwrap();
    let selected = store.recent_edits()[0].id;
    store.add_parent(&a.id, &b.id).unwrap();
    let newest = store.recent_edits()[0].id;
    let before = state(&store);
    assert_eq!(store.undo_through(selected).unwrap(), 2);
    assert_eq!(store.load_people().unwrap().len(), 1);
    assert!(store.all_links().unwrap().is_empty());
    assert_eq!(
        store
            .recent_edits()
            .iter()
            .filter(|entry| !entry.applied)
            .count(),
        2
    );
    assert_eq!(store.redo_through(newest).unwrap(), 2);
    assert_eq!(state(&store), before);
    assert!(store.undo_through(i64::MAX).is_err());
    assert_eq!(state(&store), before);
    assert!(store.redo_through(newest).is_err());
    assert_eq!(state(&store), before);
}

#[test]
fn multi_action_redo_is_atomic_if_a_later_action_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("range-atomic.ech");
    let mut store = Store::open(&path).unwrap();
    store.add_person("First", None).unwrap();
    let first = store.recent_edits()[0].id;
    store.add_person("Second", None).unwrap();
    let last = store.recent_edits()[0].id;
    store.undo_through(first).unwrap();
    let external = rusqlite::Connection::open(&path).unwrap();
    external
        .execute("INSERT INTO person(id,name) VALUES (2,'Conflict')", [])
        .unwrap();
    assert!(store.redo_through(last).is_err());
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Conflict");
    assert!(store.recent_edits().iter().all(|entry| !entry.applied));
    external
        .execute("DELETE FROM person WHERE id=2", [])
        .unwrap();
    assert_eq!(store.redo_through(last).unwrap(), 2);
    assert_eq!(store.load_people().unwrap().len(), 2);
}

#[test]
fn undo_person_deletion_restores_research_checklist_items() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("delete-research.ech")).unwrap();
    let person = store.add_person("Research Person", None).unwrap();
    let item = store
        .add_research_item(&person.id, "Locate a birth record")
        .unwrap();
    store.set_research_item_done(&item.id, true).unwrap();
    let source = store.add_source("County register", None).unwrap();
    let fact = store
        .add_fact(
            &person.id,
            "Birth",
            None,
            Some("1880"),
            None,
            None,
            Some(&source.id),
            Some("page 3"),
        )
        .unwrap();

    store.delete_person(&person.id).unwrap();
    assert!(store.load_research_items(&person.id).unwrap().is_empty());
    assert!(store.load_facts(&person.id).unwrap().is_empty());
    store.undo().unwrap();
    let restored = store.load_research_items(&person.id).unwrap();
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].text, "Locate a birth record");
    assert!(restored[0].done);
    let restored_facts = store.load_facts(&person.id).unwrap();
    assert_eq!(restored_facts[0].id, fact.id);
    assert_eq!(restored_facts[0].citations[0].source, source.id);
}

#[test]
fn schema_five_history_migration_keeps_old_edits_undoable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old-history.ech");
    let mut store = Store::open(&path).unwrap();
    store.add_person("Old edit", None).unwrap();
    drop(store);
    let external = rusqlite::Connection::open(&path).unwrap();
    let triggers = external
        .prepare("SELECT name FROM sqlite_master WHERE type='trigger' AND name LIKE '_undo_%'")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    for name in triggers {
        external
            .execute_batch(&format!("DROP TRIGGER {name};"))
            .unwrap();
    }
    external
        .execute_batch(
            "ALTER TABLE _undo_action DROP COLUMN created_at;
        ALTER TABLE _undo_action DROP COLUMN summary;
        ALTER TABLE _undo_action DROP COLUMN record_count;
        ALTER TABLE _undo_change DROP COLUMN detail;
        ALTER TABLE _undo_change DROP COLUMN table_name;
        PRAGMA user_version=5;",
        )
        .unwrap();
    drop(external);
    let mut store = Store::open_existing(&path).unwrap();
    assert_eq!(store.recent_edits().len(), 1);
    let entry = &store.recent_edits()[0];
    assert!(entry.created_at.is_none());
    assert_eq!(entry.summary, "Add person");
    assert!(store.edit_details(entry.id).unwrap().is_empty());
    store.undo().unwrap();
    assert!(store.load_people().unwrap().is_empty());
    store.redo().unwrap();
    assert_eq!(store.load_people().unwrap()[0].name, "Old edit");
    store.add_person("New detailed edit", None).unwrap();
    assert!(store.recent_edits()[0].created_at.is_some());
    assert!(
        store.recent_edits()[0]
            .summary
            .contains("New detailed edit")
    );
}
