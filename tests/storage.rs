use echelon::storage::Store;

#[test]
fn opening_existing_rejects_missing_or_unrelated_database_without_creating_tables() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.db");
    assert!(Store::open_existing(&missing).is_err());
    assert!(!missing.exists());
    let foreign = dir.path().join("foreign.db");
    let raw = rusqlite::Connection::open(&foreign).unwrap();
    raw.execute_batch("CREATE TABLE unrelated(value TEXT)")
        .unwrap();
    drop(raw);
    assert!(Store::open_existing(&foreign).is_err());
    let raw = rusqlite::Connection::open(&foreign).unwrap();
    let count: i64 = raw
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='person'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn opening_existing_accepts_origin_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("family.db");
    Store::open(&path).unwrap().add_person("Ada", None).unwrap();
    let store = Store::open_existing(&path).unwrap();
    assert_eq!(store.load_people().unwrap()[0].name, "Ada");
}

#[test]
fn loads_all_family_links_for_search_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let parent = store.add_person("Parent", None).unwrap();
    let child = store.add_person("Child", None).unwrap();
    store.add_parent(&parent.id, &child.id).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.all_links().unwrap(), vec![(parent.id, child.id)]);
}

#[test]
fn aliases_are_searchable_after_reopen_and_removable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("José Muñoz", None).unwrap();
    store.add_alias(&person.id, "Pepe Muñoz").unwrap();
    assert!(store.add_alias(&person.id, "Pepe Muñoz").is_err());
    drop(store);
    let mut store = Store::open(&path).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people[0].aliases, vec!["Pepe Muñoz"]);
    assert_eq!(echelon::search(&people, "pepe")[0].person.id, person.id);
    store.remove_alias(&person.id, "Pepe Muñoz").unwrap();
    assert!(store.load_people().unwrap()[0].aliases.is_empty());
}

#[test]
fn invalid_alias_cannot_change_person() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("origin.db")).unwrap();
    let person = store.add_person("Ada", None).unwrap();
    assert!(store.add_alias(&person.id, "  ").is_err());
    assert!(store.add_alias("I999", "A").is_err());
    assert!(store.load_people().unwrap()[0].aliases.is_empty());
}

#[test]
fn v1_database_gains_aliases_without_losing_tree() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("CREATE TABLE person(id INTEGER PRIMARY KEY, name TEXT, birth_place TEXT, birth_date TEXT, death_date TEXT, death_place TEXT); INSERT INTO person(id,name) VALUES(1,'Ada'),(2,'Byron'); CREATE TABLE parent_child(parent_id INTEGER,child_id INTEGER,PRIMARY KEY(parent_id,child_id)); INSERT INTO parent_child VALUES(1,2); PRAGMA user_version = 1;").unwrap();
    drop(raw);
    let mut store = Store::open(&path).unwrap();
    store.add_alias("I1", "Augusta Ada").unwrap();
    assert_eq!(store.load_people().unwrap().len(), 2);
    assert_eq!(store.parents_of("I2").unwrap(), vec!["I1"]);
    assert_eq!(store.load_people().unwrap()[0].aliases, vec!["Augusta Ada"]);
}

#[test]
fn v2_database_gains_sex_without_losing_people_or_links() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("CREATE TABLE person(id INTEGER PRIMARY KEY, name TEXT, birth_place TEXT, birth_date TEXT, death_date TEXT, death_place TEXT); INSERT INTO person(id,name) VALUES(1,'Ada'),(2,'Byron'); CREATE TABLE parent_child(parent_id INTEGER,child_id INTEGER,PRIMARY KEY(parent_id,child_id)); INSERT INTO parent_child VALUES(1,2); CREATE TABLE alias(person_id INTEGER, value TEXT, PRIMARY KEY(person_id,value)); PRAGMA user_version = 2;").unwrap();
    drop(raw);
    let mut store = Store::open(&path).unwrap();
    assert_eq!(store.load_people().unwrap()[0].sex, None);
    store
        .update_profile("I1", "Ada", Some("Female"), None, None, None, None)
        .unwrap();
    assert_eq!(store.parents_of("I2").unwrap(), vec!["I1"]);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(
        reopened.load_people().unwrap()[0].sex.as_deref(),
        Some("Female")
    );
}

#[test]
fn future_database_is_refused_without_schema_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("PRAGMA user_version = 99; CREATE TABLE person(id INTEGER PRIMARY KEY, name TEXT, birth_place TEXT);").unwrap();
    drop(raw);
    assert!(Store::open(&path).is_err());
    let raw = rusqlite::Connection::open(&path).unwrap();
    let count: i64 = raw
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='parent_child'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn old_database_migrates_without_losing_people_or_links() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("CREATE TABLE person(id INTEGER PRIMARY KEY, name TEXT NOT NULL, birth_place TEXT); INSERT INTO person VALUES(1,'Ada','London'); INSERT INTO person VALUES(2,'Byron',NULL); CREATE TABLE parent_child(parent_id INTEGER, child_id INTEGER, PRIMARY KEY(parent_id,child_id)); INSERT INTO parent_child VALUES(1,2);").unwrap();
    drop(raw);
    let store = Store::open(&path).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 2);
    assert_eq!(people[0].birth_date, None);
    assert_eq!(people[0].death_date, None);
    assert_eq!(people[0].death_place, None);
    assert_eq!(store.parents_of("I2").unwrap(), vec!["I1"]);
    assert_eq!(store.relationship_type("I1", "I2").unwrap(), "Biological");
}

#[test]
fn vital_dates_and_death_place_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("Ada", Some("London")).unwrap();
    store
        .update_profile(
            &person.id,
            "Ada Lovelace",
            Some("Female"),
            Some("London"),
            Some("10 DEC 1815"),
            Some("27 NOV 1852"),
            Some("Marylebone, London"),
        )
        .unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    let saved = &store.load_people().unwrap()[0];
    assert_eq!(saved.sex.as_deref(), Some("Female"));
    assert_eq!(saved.birth_date.as_deref(), Some("10 DEC 1815"));
    assert_eq!(saved.death_date.as_deref(), Some("27 NOV 1852"));
    assert_eq!(saved.death_place.as_deref(), Some("Marylebone, London"));
}

#[test]
fn editing_person_preserves_id_and_family_links_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let parent = store.add_person("Ada", Some("London")).unwrap();
    let child = store.add_person("Byron", None).unwrap();
    store.add_parent(&parent.id, &child.id).unwrap();
    let updated = store
        .update_profile(&parent.id, "Ada Lovelace", None, None, None, None, None)
        .unwrap();
    assert_eq!(updated.id, parent.id);
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.load_people().unwrap()[0].name, "Ada Lovelace");
    assert_eq!(store.load_people().unwrap()[0].birth_place, None);
    assert_eq!(store.parents_of(&child.id).unwrap(), vec![parent.id]);
}

#[test]
fn rejected_edit_does_not_change_existing_person() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("origin.db")).unwrap();
    let person = store.add_person("Ada", Some("London")).unwrap();
    assert!(
        store
            .update_profile(&person.id, "  ", None, None, None, None, None)
            .is_err()
    );
    assert!(
        store
            .update_profile("I999", "Other", None, None, None, None, None)
            .is_err()
    );
    assert_eq!(store.load_people().unwrap()[0].name, "Ada");
}

#[test]
fn deleting_person_removes_links_and_aliases_but_keeps_others() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let a = store.add_person("A", None).unwrap();
    let b = store.add_person("B", None).unwrap();
    let c = store.add_person("C", None).unwrap();
    store.add_parent(&a.id, &b.id).unwrap();
    store.add_parent(&b.id, &c.id).unwrap();
    store.add_alias(&b.id, "Bee").unwrap();
    store.delete_person(&b.id).unwrap();
    // Deleting an already-gone person fails without side effects.
    assert!(store.delete_person(&b.id).is_err());
    drop(store);
    let store = Store::open(&path).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 2);
    assert!(people.iter().all(|p| p.id != b.id));
    assert!(store.children_of(&a.id).unwrap().is_empty());
    assert!(store.parents_of(&c.id).unwrap().is_empty());
    assert!(store.all_links().unwrap().is_empty());
}

#[test]
fn unlinking_one_relationship_preserves_other_relatives() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let parent = store.add_person("Ada", None).unwrap();
    let child_a = store.add_person("A", None).unwrap();
    let child_b = store.add_person("B", None).unwrap();
    store.add_parent(&parent.id, &child_a.id).unwrap();
    store.add_parent(&parent.id, &child_b.id).unwrap();
    store.remove_parent(&parent.id, &child_a.id).unwrap();
    assert!(store.remove_parent(&parent.id, &child_a.id).is_err());
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.children_of(&parent.id).unwrap(), vec![child_b.id]);
    assert!(store.parents_of(&child_a.id).unwrap().is_empty());
}

#[test]
fn parent_child_link_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    let parent = store.add_person("Ada", None).unwrap();
    let child = store.add_person("Byron", None).unwrap();
    store.add_parent(&parent.id, &child.id).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.parents_of(&child.id).unwrap(),
        vec![parent.id.clone()]
    );
    assert_eq!(
        store.children_of(&parent.id).unwrap(),
        vec![child.id.clone()]
    );
}

#[test]
fn rejects_self_link_cycles_and_duplicate_links() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("origin.db")).unwrap();
    let a = store.add_person("A", None).unwrap();
    let b = store.add_person("B", None).unwrap();
    assert!(store.add_parent(&a.id, &a.id).is_err());
    store.add_parent(&a.id, &b.id).unwrap();
    assert!(store.add_parent(&a.id, &b.id).is_err());
    assert!(store.add_parent(&b.id, &a.id).is_err());
    assert_eq!(store.children_of(&a.id).unwrap(), vec![b.id]);
}

#[test]
fn rejects_cycle_across_multiple_generations() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("origin.db")).unwrap();
    let a = store.add_person("A", None).unwrap();
    let b = store.add_person("B", None).unwrap();
    let c = store.add_person("C", None).unwrap();
    store.add_parent(&a.id, &b.id).unwrap();
    store.add_parent(&b.id, &c.id).unwrap();
    assert!(store.add_parent(&c.id, &a.id).is_err());
    assert_eq!(store.parents_of(&a.id).unwrap(), Vec::<String>::new());
}

#[test]
fn relationship_type_defaults_round_trips_and_rejects_values_outside_the_fixed_set() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("relationships.ech")).unwrap();
    let parent = store.add_person("Parent", None).unwrap();
    let child = store.add_person("Child", None).unwrap();
    store.add_parent(&parent.id, &child.id).unwrap();
    assert_eq!(
        store.relationship_type(&parent.id, &child.id).unwrap(),
        "Biological"
    );

    let other_parent = store.add_person("Step-parent", None).unwrap();
    store
        .add_parent_with_type(&other_parent.id, &child.id, "Step")
        .unwrap();
    assert_eq!(
        store
            .relationship_type(&other_parent.id, &child.id)
            .unwrap(),
        "Step"
    );

    let third_child = store.add_person("Third child", None).unwrap();
    assert!(
        store
            .add_parent_with_type(&parent.id, &third_child.id, "Made up")
            .is_err()
    );
    assert!(store.children_of(&parent.id).unwrap().contains(&child.id));
    assert!(
        !store
            .children_of(&parent.id)
            .unwrap()
            .contains(&third_child.id)
    );

    store
        .set_relationship_type(&parent.id, &child.id, "Adoptive")
        .unwrap();
    assert_eq!(
        store.relationship_type(&parent.id, &child.id).unwrap(),
        "Adoptive"
    );

    assert!(
        store
            .set_relationship_type(&parent.id, &child.id, "Made up")
            .is_err()
    );
    // A rejected update must not have changed the stored value.
    assert_eq!(
        store.relationship_type(&parent.id, &child.id).unwrap(),
        "Adoptive"
    );

    // The last successful change was setting the type to Adoptive; undoing it
    // restores Biological without touching the unrelated earlier links.
    store.undo().unwrap();
    assert_eq!(
        store.relationship_type(&parent.id, &child.id).unwrap(),
        "Biological"
    );
    assert_eq!(
        store
            .relationship_type(&other_parent.id, &child.id)
            .unwrap(),
        "Step"
    );
}

#[test]
fn relationship_details_and_citations_round_trip_and_cascade_on_delete() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("relationship-details.ech")).unwrap();
    let parent = store.add_person("Parent", None).unwrap();
    let child = store.add_person("Child", None).unwrap();
    store.add_parent(&parent.id, &child.id).unwrap();

    let relationship = store.relationship(&parent.id, &child.id).unwrap();
    assert_eq!(relationship.relationship_type, "Biological");
    assert_eq!(relationship.date, None);
    assert_eq!(relationship.place, None);
    assert_eq!(relationship.note, None);
    assert!(relationship.citations.is_empty());

    store
        .update_relationship_details(
            &parent.id,
            &child.id,
            Some("3 MAY 1920"),
            Some("Phoenix, Arizona"),
            Some("Hospital birth record on file"),
        )
        .unwrap();
    let relationship = store.relationship(&parent.id, &child.id).unwrap();
    assert_eq!(relationship.date.as_deref(), Some("3 MAY 1920"));
    assert_eq!(relationship.place.as_deref(), Some("Phoenix, Arizona"));
    assert_eq!(
        relationship.note.as_deref(),
        Some("Hospital birth record on file")
    );

    // Blank input clears a previously recorded field.
    store
        .update_relationship_details(&parent.id, &child.id, Some("  "), None, None)
        .unwrap();
    let relationship = store.relationship(&parent.id, &child.id).unwrap();
    assert_eq!(relationship.date, None);

    let birth_record = store
        .add_source("Birth certificate", Some("County archive"))
        .unwrap();
    let hospital_record = store.add_source("Hospital register", None).unwrap();
    store
        .add_relationship_citation(&parent.id, &child.id, &birth_record.id, Some("Page 4"))
        .unwrap();
    store
        .add_relationship_citation(&parent.id, &child.id, &hospital_record.id, None)
        .unwrap();
    let relationship = store.relationship(&parent.id, &child.id).unwrap();
    assert_eq!(relationship.citations.len(), 2);
    assert_eq!(relationship.citations[0].source, birth_record.id);
    assert_eq!(relationship.citations[0].detail.as_deref(), Some("Page 4"));

    store
        .remove_relationship_citation(&parent.id, &child.id, &birth_record.id)
        .unwrap();
    let relationship = store.relationship(&parent.id, &child.id).unwrap();
    assert_eq!(relationship.citations.len(), 1);
    assert_eq!(relationship.citations[0].source, hospital_record.id);

    // Deleting a cited source cascades to its relationship citations.
    store.delete_source(&hospital_record.id).unwrap();
    assert!(
        store
            .relationship(&parent.id, &child.id)
            .unwrap()
            .citations
            .is_empty()
    );

    // Unlinking the parent cascades to the (now empty) citation rows and the
    // link itself; reopening the database still has no row to query.
    store.remove_parent(&parent.id, &child.id).unwrap();
    assert!(store.relationship(&parent.id, &child.id).is_err());
}

#[test]
fn missing_people_cannot_be_linked() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("origin.db")).unwrap();
    let a = store.add_person("A", None).unwrap();
    assert!(store.add_parent(&a.id, "I999").is_err());
    assert!(store.add_parent("not-an-id", &a.id).is_err());
}

#[test]
fn person_survives_close_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    {
        let mut store = Store::open(&path).unwrap();
        let person = store.add_person("Ada Lovelace", Some("London")).unwrap();
        assert_eq!(person.id, "I1");
    }
    let store = Store::open(&path).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Ada Lovelace");
    assert_eq!(people[0].birth_place.as_deref(), Some("London"));
}

#[test]
fn invalid_person_is_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("origin.db");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add_person("  ", None).is_err());
    assert!(store.load_people().unwrap().is_empty());
}

#[test]
fn import_gedcom_creates_people_aliases_and_links() {
    use echelon::gedcom;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("import.ech");
    let mut store = Store::open(&path).unwrap();
    let text = "\
0 HEAD
0 @I1@ INDI
1 NAME John /Smith/
1 SEX M
1 BIRT
2 DATE 1900
2 PLAC London
0 @I2@ INDI
1 NAME Mary /Jones/
1 NAME Mary /Smith/
0 @I3@ INDI
1 NAME Baby /Smith/
0 @F1@ FAM
1 HUSB @I1@
1 WIFE @I2@
1 CHIL @I3@
0 TRLR
";
    let tree = gedcom::parse(text).unwrap();
    let count = store.import_gedcom(&tree).unwrap();
    assert_eq!(count, 3);

    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 3);
    let john = people.iter().find(|p| p.name == "John Smith").unwrap();
    assert_eq!(john.sex.as_deref(), Some("M"));
    assert_eq!(john.birth_date.as_deref(), Some("1900"));
    assert_eq!(john.birth_place.as_deref(), Some("London"));
    let mary = people.iter().find(|p| p.name == "Mary Jones").unwrap();
    assert_eq!(mary.aliases, vec!["Mary Smith".to_string()]);

    let baby = people.iter().find(|p| p.name == "Baby Smith").unwrap();
    let parents = store.parents_of(&baby.id).unwrap();
    assert_eq!(parents.len(), 2);
    assert!(parents.contains(&john.id));
    assert!(parents.contains(&mary.id));
}

#[test]
fn import_gedcom_selected_only_writes_the_chosen_people_and_their_links() {
    use echelon::gedcom;
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("selected-import.ech")).unwrap();
    let text = "\
0 HEAD
0 @I1@ INDI
1 NAME John /Smith/
0 @I2@ INDI
1 NAME Mary /Jones/
0 @I3@ INDI
1 NAME Baby /Smith/
0 @F1@ FAM
1 HUSB @I1@
1 WIFE @I2@
1 CHIL @I3@
0 TRLR
";
    let tree = gedcom::parse(text).unwrap();
    let keep: std::collections::HashSet<String> =
        ["I1".to_string(), "I3".to_string()].into_iter().collect();
    let count = store.import_gedcom_selected(&tree, &keep).unwrap();
    assert_eq!(count, 2);

    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 2);
    assert!(people.iter().any(|p| p.name == "John Smith"));
    assert!(people.iter().any(|p| p.name == "Baby Smith"));
    assert!(!people.iter().any(|p| p.name == "Mary Jones"));

    let baby = people.iter().find(|p| p.name == "Baby Smith").unwrap();
    let parents = store.parents_of(&baby.id).unwrap();
    assert_eq!(
        parents.len(),
        1,
        "the excluded mother should not be linked in"
    );
    let john = people.iter().find(|p| p.name == "John Smith").unwrap();
    assert!(parents.contains(&john.id));
}

#[test]
fn enriched_source_metadata_round_trips_through_gedcom() {
    let dir = tempfile::tempdir().unwrap();
    let mut original = Store::open(&dir.path().join("source-export.ech")).unwrap();
    original.add_person("Source Test", None).unwrap();
    let source = original
        .add_source_with_metadata(
            "Parish register",
            Some("St Mary's, volume 4"),
            Some("Church register"),
            Some("J. Archivist"),
            Some("County Archives, 1998"),
            Some("County Archives"),
            Some("1890–1910"),
            Some("Entry transcribed from image"),
            Some("Check adjacent pages"),
            Some("Original"),
        )
        .unwrap();
    let repo = original
        .add_repository(
            "County Archives",
            Some("10 Archive Way"),
            Some("https://archive.example"),
            Some("555-0100"),
            Some("Reference desk"),
        )
        .unwrap();
    let collection = original
        .add_collection(Some(&repo.id), "Parish books", Some("Volume 4"))
        .unwrap();
    let unlinked_collection = original
        .add_collection(None, "Oral history interviews", Some("Recorded by family"))
        .unwrap();
    original
        .set_source_repository(&source.id, Some(&repo.id))
        .unwrap();
    original
        .set_source_collection(&source.id, Some(&collection.id))
        .unwrap();
    let people = original.load_people().unwrap();
    let text = echelon::gedcom::write_with_repository_data(
        &people,
        &[],
        &[],
        &[],
        &original.load_sources().unwrap(),
        &original.load_repositories().unwrap(),
        &original.load_collections().unwrap(),
        &[],
        &[],
        &[],
        &[],
    );
    let parsed = echelon::gedcom::parse(&text).unwrap();
    let mut imported = Store::open(&dir.path().join("source-import.ech")).unwrap();
    imported.import_gedcom(&parsed).unwrap();
    let restored = imported.load_sources().unwrap().remove(0);
    assert_eq!(restored.title, source.title);
    assert_eq!(restored.detail, source.detail);
    assert_eq!(restored.source_type, source.source_type);
    assert_eq!(restored.creator, source.creator);
    assert_eq!(restored.publication, source.publication);
    assert_eq!(restored.repository, source.repository);
    assert_eq!(restored.source_date, source.source_date);
    assert_eq!(restored.transcription, source.transcription);
    assert_eq!(restored.research_notes, source.research_notes);
    assert_eq!(restored.quality, source.quality);
    assert_eq!(imported.load_repositories().unwrap()[0].name, repo.name);
    let mut restored_collections = imported.load_collections().unwrap();
    assert_eq!(restored_collections.len(), 2);
    let standalone = restored_collections
        .iter()
        .find(|item| item.name == unlinked_collection.name)
        .unwrap();
    assert_eq!(standalone.description, unlinked_collection.description);
    assert_eq!(standalone.repository, None);
    let restored_collection = restored_collections
        .drain(..)
        .find(|item| item.name == collection.name)
        .unwrap();
    assert_eq!(restored_collection.name, collection.name);
    assert_eq!(restored_collection.description, collection.description);
    assert_eq!(
        restored.repository_id.as_deref(),
        Some(restored_collection.repository.as_deref().unwrap())
    );
    assert_eq!(
        restored.collection_id.as_deref(),
        Some(restored_collection.id.as_str())
    );
}

#[test]
fn media_references_round_trip_through_gedcom() {
    let dir = tempfile::tempdir().unwrap();
    let mut original = Store::open(&dir.path().join("media-export.ech")).unwrap();
    let person = original.add_person("Media subject", None).unwrap();
    let source = original.add_source("Photographer notes", None).unwrap();
    let media = original
        .add_media(
            "/archive/family-photo.jpg",
            "Image",
            Some("Three generations"),
            Some("about 1910"),
            Some("Flagstaff"),
            Some(&source.id),
            Some("Back of photograph identifies the family"),
            std::slice::from_ref(&person.id),
        )
        .unwrap();
    let text = echelon::gedcom::write_with_repository_data(
        &original.load_people().unwrap(),
        &[],
        &[],
        &[],
        &original.load_sources().unwrap(),
        &[],
        &[],
        &original.load_media().unwrap(),
        &[],
        &[],
        &[],
    );
    let parsed = echelon::gedcom::parse(&text).unwrap();
    assert_eq!(parsed.media.len(), 1);
    let mut imported = Store::open(&dir.path().join("media-import.ech")).unwrap();
    imported.import_gedcom(&parsed).unwrap();
    let restored = imported.load_media().unwrap().remove(0);
    assert_eq!(restored.path, media.path);
    assert_eq!(restored.kind, media.kind);
    assert_eq!(restored.caption, media.caption);
    assert_eq!(restored.media_date, media.media_date);
    assert_eq!(restored.place, media.place);
    assert_eq!(restored.notes, media.notes);
    assert_eq!(restored.people.len(), 1);
    assert_eq!(
        imported.load_sources().unwrap()[0].title,
        "Photographer notes"
    );
    assert_eq!(
        restored.source_id.as_deref(),
        Some(imported.load_sources().unwrap()[0].id.as_str())
    );
}

#[test]
fn unsupported_top_level_gedcom_records_survive_import_export_and_undo() {
    let dir = tempfile::tempdir().unwrap();
    let text = "0 HEAD\n1 SOUR OtherProgram\n0 @I1@ INDI\n1 NAME Ada /Lovelace/\n0 @V1@ _VENDOR\n1 DATA retained verbatim\n2 NOTE vendor extension detail\n0 TRLR\n";
    let tree = echelon::gedcom::parse(text).unwrap();
    assert_eq!(tree.opaque_records.len(), 1);
    assert!(tree.opaque_records[0].contains("2 NOTE vendor extension detail"));
    let mut store = Store::open(&dir.path().join("opaque-import.ech")).unwrap();
    store.import_gedcom(&tree).unwrap();
    assert_eq!(
        store.load_gedcom_opaque_records().unwrap(),
        tree.opaque_records
    );
    let output = echelon::gedcom::write_with_repository_data(
        &store.load_people().unwrap(),
        &store.all_links().unwrap(),
        &store.load_marriages().unwrap(),
        &store.load_events().unwrap(),
        &store.load_sources().unwrap(),
        &store.load_repositories().unwrap(),
        &store.load_collections().unwrap(),
        &store.load_media().unwrap(),
        &[],
        &[],
        &store.load_gedcom_opaque_records().unwrap(),
    );
    assert!(
        output
            .contains("0 @V1@ _VENDOR\n1 DATA retained verbatim\n2 NOTE vendor extension detail\n")
    );
    store.undo().unwrap();
    assert!(store.load_gedcom_opaque_records().unwrap().is_empty());
}

#[test]
fn person_merge_previews_and_moves_evidence_family_media_and_history_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("merge.ech")).unwrap();
    let keep = store.add_person("Alex Example", None).unwrap();
    let merge = store.add_person("Alexander Example", None).unwrap();
    let child = store.add_person("Casey Example", None).unwrap();
    store
        .update_profile(
            &merge.id,
            &merge.name,
            Some("M"),
            Some("Dover"),
            Some("1900"),
            None,
            None,
        )
        .unwrap();
    store.update_notes(&keep.id, Some("Target notes")).unwrap();
    store
        .update_notes(&merge.id, Some("Additional notes"))
        .unwrap();
    store.add_alias(&merge.id, "Alex").unwrap();
    let source = store.add_source("Birth register", None).unwrap();
    store.add_parent(&merge.id, &child.id).unwrap();
    store
        .update_relationship_details(&merge.id, &child.id, Some("1922"), Some("Dover"), None)
        .unwrap();
    store
        .add_relationship_citation(&merge.id, &child.id, &source.id, Some("page 8"))
        .unwrap();
    store
        .add_fact(
            &merge.id,
            "Birth",
            Some("1900"),
            Some("1900"),
            Some("Dover"),
            None,
            Some(&source.id),
            Some("page 8"),
        )
        .unwrap();
    store
        .add_event(
            "Census",
            &merge.id,
            None,
            Some("1921"),
            None,
            Some(&source.id),
        )
        .unwrap();
    store
        .add_research_item(&merge.id, "Check parish register")
        .unwrap();
    let media = store
        .add_media(
            "/family/alex.jpg",
            "Image",
            Some("Alex"),
            None,
            None,
            Some(&source.id),
            None,
            std::slice::from_ref(&merge.id),
        )
        .unwrap();

    let preview = store.preview_person_merge(&keep.id, &merge.id).unwrap();
    assert_eq!(preview.fill_fields, ["sex", "birth date", "birth place"]);
    assert!(preview.combine_notes);
    assert_eq!(preview.relationship_moves, 1);
    assert_eq!(preview.relationship_citations, 1);
    assert_eq!(preview.facts, 1);
    assert_eq!(preview.fact_citations, 1);
    assert_eq!(preview.events, 1);
    assert_eq!(preview.research_items, 1);
    assert_eq!(preview.media_links, 1);
    assert!(preview.blockers.is_empty());

    store.merge_person(&keep.id, &merge.id).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 2);
    let kept = people.iter().find(|person| person.id == keep.id).unwrap();
    assert_eq!(kept.name, "Alex Example");
    assert_eq!(kept.birth_date.as_deref(), Some("1900"));
    assert!(kept.aliases.contains(&"Alexander Example".to_owned()));
    assert_eq!(
        kept.notes.as_deref(),
        Some("Target notes\n\nAdditional notes")
    );
    assert_eq!(
        store
            .relationship(&keep.id, &child.id)
            .unwrap()
            .citations
            .len(),
        1
    );
    assert_eq!(store.load_facts(&keep.id).unwrap()[0].citations.len(), 1);
    assert_eq!(store.load_events().unwrap()[0].person, keep.id);
    assert_eq!(store.load_research_items(&keep.id).unwrap().len(), 1);
    let restored_media = store.load_media().unwrap().remove(0);
    assert_eq!(restored_media.id, media.id);
    assert!(restored_media.people.contains(&keep.id));
    assert!(!restored_media.people.contains(&merge.id));

    store.undo().unwrap();
    assert_eq!(store.load_people().unwrap().len(), 3);
    assert_eq!(
        store
            .relationship(&merge.id, &child.id)
            .unwrap()
            .citations
            .len(),
        1
    );
    assert_eq!(store.load_facts(&merge.id).unwrap().len(), 1);
    assert!(store.load_media().unwrap()[0].people.contains(&merge.id));
}

#[test]
fn person_merge_blocks_self_links_and_conflicting_relationship_details() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("merge-conflicts.ech")).unwrap();
    let keep = store.add_person("Alex", None).unwrap();
    let merge = store.add_person("Alex duplicate", None).unwrap();
    let child = store.add_person("Casey", None).unwrap();
    store.add_parent(&keep.id, &child.id).unwrap();
    store
        .add_parent_with_type(&merge.id, &child.id, "Adoptive")
        .unwrap();
    let preview = store.preview_person_merge(&keep.id, &merge.id).unwrap();
    assert!(!preview.blockers.is_empty());
    assert!(store.merge_person(&keep.id, &merge.id).is_err());
    assert_eq!(store.load_people().unwrap().len(), 3);
    assert_eq!(
        store.relationship_type(&merge.id, &child.id).unwrap(),
        "Adoptive"
    );

    store.remove_parent(&keep.id, &child.id).unwrap();
    store.add_parent(&merge.id, &keep.id).unwrap();
    let preview = store.preview_person_merge(&keep.id, &merge.id).unwrap();
    assert!(
        preview
            .blockers
            .iter()
            .any(|blocker| blocker.contains("self relationship"))
    );
    assert!(store.merge_person(&keep.id, &merge.id).is_err());
    assert_eq!(store.load_people().unwrap().len(), 3);
}

#[test]
fn person_merge_coalesces_identical_family_links_and_unions_citations() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("merge-coalesce.ech")).unwrap();
    let keep = store.add_person("Alex", None).unwrap();
    let merge = store.add_person("Alex duplicate", None).unwrap();
    let child = store.add_person("Casey", None).unwrap();
    let first = store.add_source("First record", None).unwrap();
    let second = store.add_source("Second record", None).unwrap();
    store.add_parent(&keep.id, &child.id).unwrap();
    store.add_parent(&merge.id, &child.id).unwrap();
    store
        .update_relationship_details(&keep.id, &child.id, Some("1920"), Some("Dover"), None)
        .unwrap();
    store
        .update_relationship_details(&merge.id, &child.id, Some("1920"), Some("Dover"), None)
        .unwrap();
    store
        .add_relationship_citation(&keep.id, &child.id, &first.id, Some("page 1"))
        .unwrap();
    store
        .add_relationship_citation(&merge.id, &child.id, &second.id, Some("page 2"))
        .unwrap();
    let preview = store.preview_person_merge(&keep.id, &merge.id).unwrap();
    assert_eq!(preview.relationship_coalesces, 1);
    assert_eq!(preview.relationship_citations, 1);
    assert!(preview.blockers.is_empty());
    store.merge_person(&keep.id, &merge.id).unwrap();
    let relationship = store.relationship(&keep.id, &child.id).unwrap();
    assert_eq!(relationship.citations.len(), 2);
    assert_eq!(relationship.date.as_deref(), Some("1920"));
    store.undo().unwrap();
    assert_eq!(
        store
            .relationship(&keep.id, &child.id)
            .unwrap()
            .citations
            .len(),
        1
    );
    assert_eq!(
        store
            .relationship(&merge.id, &child.id)
            .unwrap()
            .citations
            .len(),
        1
    );
}

#[test]
fn database_repair_creates_backup_then_removes_orphan_references() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("repair.ech");
    let mut store = Store::open(&path).unwrap();
    store.add_person("Valid person", None).unwrap();
    drop(store);
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch(
        "PRAGMA foreign_keys=OFF;
         INSERT INTO alias(person_id, value) VALUES (999, 'Orphan alias');
         INSERT INTO event(kind, person_id) VALUES ('Census', 999);",
    )
    .unwrap();
    drop(raw);

    let mut store = Store::open_existing(&path).unwrap();
    let report = store.validate_database().unwrap();
    assert_eq!(report.integrity_messages, ["ok"]);
    assert_eq!(report.foreign_key_violations.len(), 2);
    assert!(!report.is_clean());
    let backup = store.repair_database_references().unwrap();
    assert!(backup.exists());
    assert!(store.validate_database().unwrap().is_clean());
    assert_eq!(store.load_people().unwrap().len(), 1);
    assert!(store.load_events().unwrap().is_empty());
}

#[test]
fn events_and_sources_survive_reopen_with_citations_and_marriage_partner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("events.ech");
    let mut store = Store::open(&path).unwrap();
    let husband = store.add_person("Husband", None).unwrap();
    let wife = store.add_person("Wife", None).unwrap();
    let src = store
        .add_source("1900 US Census", Some("roll 42, p. 7"))
        .unwrap();
    // Marriage links both spouses through one event and cites a source.
    let marriage = store
        .add_event(
            "Marriage",
            &husband.id,
            Some(&wife.id),
            Some("12 Jun 1899"),
            Some("Boston"),
            Some(&src.id),
        )
        .unwrap();
    // Personal event, no partner, no source.
    store
        .add_event("Census", &husband.id, None, Some("1900"), None, None)
        .unwrap();
    drop(store);

    let store = Store::open_existing(&path).unwrap();
    let events = store.load_events().unwrap();
    assert_eq!(events.len(), 2);
    let m = events.iter().find(|e| e.kind == "Marriage").unwrap();
    assert_eq!(m.id, marriage.id);
    assert_eq!(m.person, husband.id);
    assert_eq!(m.partner.as_deref(), Some(wife.id.as_str()));
    assert_eq!(m.place.as_deref(), Some("Boston"));
    assert_eq!(m.source.as_deref(), Some(src.id.as_str()));
    assert_eq!(
        store.load_sources().unwrap()[0].detail.as_deref(),
        Some("roll 42, p. 7")
    );
}

#[test]
fn source_quality_round_trips_and_rejects_values_outside_the_fixed_set() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quality.ech");
    let mut store = Store::open(&path).unwrap();
    let source = store
        .add_source_with_metadata(
            "Parish register",
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("Original"),
        )
        .unwrap();
    assert_eq!(source.quality.as_deref(), Some("Original"));
    assert!(
        store
            .add_source_with_metadata(
                "Family story",
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some("Guess"),
            )
            .is_err()
    );
    let updated = store
        .update_source_with_metadata(
            &source.id,
            "Parish register",
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("Uncertain"),
        )
        .unwrap();
    assert_eq!(updated.quality.as_deref(), Some("Uncertain"));
    let cleared = store
        .update_source_with_metadata(
            &source.id,
            "Parish register",
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
    assert_eq!(cleared.quality, None);
    drop(store);

    let store = Store::open_existing(&path).unwrap();
    assert_eq!(store.load_sources().unwrap()[0].quality, None);
}

#[test]
fn repositories_and_collections_round_trip_and_link_to_a_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("repositories.ech");
    let mut store = Store::open(&path).unwrap();

    let repo = store
        .add_repository(
            "Family History Library",
            Some("35 N West Temple, Salt Lake City"),
            Some("https://familysearch.org"),
            Some("info@familysearch.org"),
            Some("Open to the public"),
        )
        .unwrap();
    assert_eq!(repo.name, "Family History Library");

    let collection = store
        .add_collection(Some(&repo.id), "1900 US Census", Some("Microfilm roll 42"))
        .unwrap();
    assert_eq!(collection.repository.as_deref(), Some(repo.id.as_str()));

    let source = store
        .add_source("1900 Census, Smith household", None)
        .unwrap();
    store
        .set_source_repository(&source.id, Some(&repo.id))
        .unwrap();
    store
        .set_source_collection(&source.id, Some(&collection.id))
        .unwrap();

    let reloaded = store
        .load_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == source.id)
        .unwrap();
    assert_eq!(reloaded.repository_id.as_deref(), Some(repo.id.as_str()));
    assert_eq!(
        reloaded.collection_id.as_deref(),
        Some(collection.id.as_str())
    );

    // Undoing the collection link reverts only that link, not the repository link.
    store.undo().unwrap();
    let reloaded = store
        .load_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == source.id)
        .unwrap();
    assert_eq!(reloaded.repository_id.as_deref(), Some(repo.id.as_str()));
    assert_eq!(reloaded.collection_id, None);

    store
        .update_repository(&repo.id, "FamilySearch Library", None, None, None, None)
        .unwrap();
    assert_eq!(
        store.load_repositories().unwrap()[0].name,
        "FamilySearch Library"
    );

    drop(store);
    let store = Store::open_existing(&path).unwrap();
    assert_eq!(store.load_repositories().unwrap().len(), 1);
    assert_eq!(store.load_collections().unwrap().len(), 1);
}

#[test]
fn deleting_a_repository_or_collection_detaches_but_keeps_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("detach.ech")).unwrap();
    let repo = store
        .add_repository("County Archive", None, None, None, None)
        .unwrap();
    let collection = store
        .add_collection(Some(&repo.id), "Birth records", None)
        .unwrap();
    let source = store.add_source("Birth certificate", None).unwrap();
    store
        .set_source_repository(&source.id, Some(&repo.id))
        .unwrap();
    store
        .set_source_collection(&source.id, Some(&collection.id))
        .unwrap();

    store.delete_repository(&repo.id).unwrap();
    assert!(store.load_repositories().unwrap().is_empty());
    // The collection survives, just no longer tied to a repository.
    let collections = store.load_collections().unwrap();
    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0].repository, None);
    let reloaded = store.load_sources().unwrap().into_iter().next().unwrap();
    assert_eq!(reloaded.repository_id, None);
    assert_eq!(
        reloaded.collection_id.as_deref(),
        Some(collection.id.as_str())
    );

    store.delete_collection(&collection.id).unwrap();
    assert!(store.load_collections().unwrap().is_empty());
    let reloaded = store.load_sources().unwrap().into_iter().next().unwrap();
    assert_eq!(reloaded.collection_id, None);
    // The source itself was never touched.
    assert_eq!(reloaded.title, "Birth certificate");
}

#[test]
fn repository_and_collection_names_cannot_be_blank() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("blank.ech")).unwrap();
    assert!(store.add_repository("   ", None, None, None, None).is_err());
    assert!(store.add_collection(None, "  ", None).is_err());
}

#[test]
fn research_items_carry_priority_due_date_place_and_links_and_the_queue_sees_everyone() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("research.ech")).unwrap();
    let alex = store.add_person("Alex", None).unwrap();
    let blair = store.add_person("Blair", None).unwrap();
    let source = store.add_source("Census index", None).unwrap();

    let item = store
        .add_research_item(&alex.id, "Confirm Alex and Blair are siblings")
        .unwrap();
    assert_eq!(item.priority, None);
    store
        .set_research_item_details(
            &item.id,
            Some("High"),
            Some("2027-01-15"),
            Some(&blair.id),
            Some("County courthouse"),
            Some(&source.id),
        )
        .unwrap();
    let reloaded = store
        .load_research_items(&alex.id)
        .unwrap()
        .into_iter()
        .find(|loaded| loaded.id == item.id)
        .unwrap();
    assert_eq!(reloaded.priority.as_deref(), Some("High"));
    assert_eq!(reloaded.due_date.as_deref(), Some("2027-01-15"));
    assert_eq!(reloaded.related_person.as_deref(), Some(blair.id.as_str()));
    assert_eq!(reloaded.place.as_deref(), Some("County courthouse"));
    assert_eq!(reloaded.source_id.as_deref(), Some(source.id.as_str()));

    // A second item for Blair, lower priority, shows up in the global queue too.
    let second = store
        .add_research_item(&blair.id, "Find Blair's birth record")
        .unwrap();
    store
        .set_research_item_details(&second.id, Some("Low"), None, None, None, None)
        .unwrap();
    let queue = store.load_all_research_items().unwrap();
    assert_eq!(queue.len(), 2);
    // High priority sorts before Low among open items.
    assert_eq!(queue[0].id, item.id);
    assert_eq!(queue[1].id, second.id);

    // Completing an item records a note and drops it to the end of the queue.
    store.set_research_item_done(&item.id, true).unwrap();
    store
        .set_research_item_completion_note(&item.id, Some("Found a joint household record."))
        .unwrap();
    let queue = store.load_all_research_items().unwrap();
    assert_eq!(queue[0].id, second.id);
    assert_eq!(queue[1].id, item.id);
    assert!(queue[1].done);
    assert_eq!(
        queue[1].completion_note.as_deref(),
        Some("Found a joint household record.")
    );

    // Undo reverts the completion note and the detail update as separate steps.
    store.undo().unwrap();
    let reloaded = store.load_all_research_items().unwrap();
    assert_eq!(
        reloaded
            .iter()
            .find(|r| r.id == item.id)
            .unwrap()
            .completion_note,
        None
    );
    assert!(reloaded.iter().find(|r| r.id == item.id).unwrap().done);
}

#[test]
fn deleting_the_related_person_or_source_detaches_but_keeps_the_research_item() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("research-detach.ech")).unwrap();
    let alex = store.add_person("Alex", None).unwrap();
    let blair = store.add_person("Blair", None).unwrap();
    let source = store.add_source("Census index", None).unwrap();
    let item = store
        .add_research_item(&alex.id, "Confirm Alex and Blair are siblings")
        .unwrap();
    store
        .set_research_item_details(
            &item.id,
            None,
            None,
            Some(&blair.id),
            None,
            Some(&source.id),
        )
        .unwrap();

    store.delete_person(&blair.id).unwrap();
    let reloaded = store
        .load_research_items(&alex.id)
        .unwrap()
        .into_iter()
        .find(|loaded| loaded.id == item.id)
        .unwrap();
    assert_eq!(reloaded.related_person, None);
    assert_eq!(reloaded.text, "Confirm Alex and Blair are siblings");

    store.delete_source(&source.id).unwrap();
    let reloaded = store
        .load_research_items(&alex.id)
        .unwrap()
        .into_iter()
        .find(|loaded| loaded.id == item.id)
        .unwrap();
    assert_eq!(reloaded.source_id, None);
}

#[test]
fn media_round_trips_with_people_and_a_source_and_detaches_on_delete() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("media.ech")).unwrap();
    let alex = store.add_person("Alex", None).unwrap();
    let blair = store.add_person("Blair", None).unwrap();
    let source = store.add_source("Family album", None).unwrap();

    let photo = store
        .add_media(
            "/home/user/photos/alex-blair-1950.jpg",
            "Image",
            Some("Alex and Blair at the farm"),
            Some("1950"),
            Some("Family farm"),
            Some(&source.id),
            Some("Handwritten note on the back: 'summer 1950'"),
            &[alex.id.clone(), blair.id.clone()],
        )
        .unwrap();
    assert_eq!(photo.kind, "Image");
    assert_eq!(photo.people.len(), 2);

    let all = store.load_media().unwrap();
    assert_eq!(all.len(), 1);
    assert!(all[0].people.contains(&alex.id));
    assert!(all[0].people.contains(&blair.id));
    assert_eq!(all[0].source_id.as_deref(), Some(source.id.as_str()));

    store
        .update_media(
            &photo.id,
            Some("Alex and Blair, revised caption"),
            Some("1950"),
            Some("Family farm"),
            Some(&source.id),
            Some("Handwritten note on the back: 'summer 1950'"),
        )
        .unwrap();
    let reloaded = store.load_media().unwrap();
    assert_eq!(
        reloaded[0].caption.as_deref(),
        Some("Alex and Blair, revised caption")
    );

    // Unlinking one person keeps the other and the media itself.
    store.unlink_media_person(&photo.id, &blair.id).unwrap();
    let reloaded = store.load_media().unwrap();
    assert_eq!(reloaded[0].people, vec![alex.id.clone()]);

    // Deleting the source detaches it but keeps the media record.
    store.delete_source(&source.id).unwrap();
    let reloaded = store.load_media().unwrap();
    assert_eq!(reloaded[0].source_id, None);
    assert_eq!(reloaded[0].path, "/home/user/photos/alex-blair-1950.jpg");

    // Deleting the linked person drops only the link, not the media.
    store.delete_person(&alex.id).unwrap();
    let reloaded = store.load_media().unwrap();
    assert_eq!(reloaded.len(), 1);
    assert!(reloaded[0].people.is_empty());

    store.delete_media(&photo.id).unwrap();
    assert!(store.load_media().unwrap().is_empty());
}

#[test]
fn media_rejects_a_blank_path_and_an_unknown_kind() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("media-blank.ech")).unwrap();
    assert!(
        store
            .add_media("   ", "Image", None, None, None, None, None, &[])
            .is_err()
    );
    assert!(
        store
            .add_media(
                "/tmp/x.jpg",
                "Spreadsheet",
                None,
                None,
                None,
                None,
                None,
                &[]
            )
            .is_err()
    );
}

#[test]
fn deleting_source_keeps_events_but_clears_citation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("src.ech");
    let mut store = Store::open(&path).unwrap();
    let p = store.add_person("P", None).unwrap();
    let src = store.add_source("Parish register", None).unwrap();
    let ev = store
        .add_event("Baptism", &p.id, None, None, None, Some(&src.id))
        .unwrap();
    let fact = store
        .add_fact(
            &p.id,
            "Birth",
            None,
            Some("12 MAR 1890"),
            None,
            None,
            Some(&src.id),
            Some("register entry"),
        )
        .unwrap();
    store.delete_source(&src.id).unwrap();
    let events = store.load_events().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].id, ev.id);
    assert_eq!(events[0].source, None);
    assert!(store.load_facts(&p.id).unwrap()[0].citations.is_empty());
    assert!(store.load_sources().unwrap().is_empty());
    store.undo().unwrap();
    assert_eq!(store.load_facts(&p.id).unwrap()[0].id, fact.id);
    assert_eq!(store.load_facts(&p.id).unwrap()[0].citations.len(), 1);
}

#[test]
fn deleting_person_removes_their_events_including_as_partner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("del.ech");
    let mut store = Store::open(&path).unwrap();
    let a = store.add_person("A", None).unwrap();
    let b = store.add_person("B", None).unwrap();
    store
        .add_event("Marriage", &a.id, Some(&b.id), None, None, None)
        .unwrap();
    store
        .add_event("Census", &b.id, None, None, None, None)
        .unwrap();
    store.delete_person(&b.id).unwrap();
    // Both events referenced B (as partner, then as person) and are gone.
    assert!(store.load_events().unwrap().is_empty());
    assert_eq!(store.load_people().unwrap().len(), 1);
}

#[test]
fn event_rejects_self_partner_and_bad_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.ech");
    let mut store = Store::open(&path).unwrap();
    let p = store.add_person("P", None).unwrap();
    assert!(
        store
            .add_event("Marriage", &p.id, Some(&p.id), None, None, None)
            .is_err()
    );
    assert!(
        store
            .add_event("Census", &p.id, None, None, None, Some("S999"))
            .is_err()
    );
}

#[test]
fn import_gedcom_is_additive_and_assigns_fresh_ids() {
    use echelon::gedcom;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("import2.ech");
    let mut store = Store::open(&path).unwrap();
    store.add_person("Existing Person", None).unwrap();
    let text = "0 HEAD\n0 @I1@ INDI\n1 NAME New /Person/\n0 TRLR\n";
    let tree = gedcom::parse(text).unwrap();
    store.import_gedcom(&tree).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people.len(), 2);
    // Fresh id assigned, GEDCOM xref I1 did not collide with existing I1.
    let new = people.iter().find(|p| p.name == "New Person").unwrap();
    assert_eq!(new.id, "I2");
}

#[test]
fn spouse_links_persist_reject_invalid_pairs_and_unlink_without_affecting_family() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("marriages.ech");
    let mut store = Store::open(&path).unwrap();
    let a = store.add_person("Alex", None).unwrap();
    let b = store.add_person("Blair", None).unwrap();
    let c = store.add_person("Casey", None).unwrap();
    store.add_parent(&a.id, &c.id).unwrap();
    let marriage = store
        .link_spouses(&a.id, &b.id, Some(" 12 OCT 2000 "), Some(" Phoenix "))
        .unwrap();
    assert!(store.link_spouses(&b.id, &a.id, None, None).is_err());
    assert!(store.link_spouses(&a.id, &a.id, None, None).is_err());
    assert!(store.link_spouses(&a.id, "I9999", None, None).is_err());
    // Different spouses are supported; no child links are inferred from marriage.
    store.link_spouses(&a.id, &c.id, None, None).unwrap();
    assert_eq!(
        store.all_links().unwrap(),
        vec![(a.id.clone(), c.id.clone())]
    );
    drop(store);
    let mut store = Store::open_existing(&path).unwrap();
    let marriages = store.load_marriages().unwrap();
    assert_eq!(marriages.len(), 2);
    assert_eq!(marriages[0].date.as_deref(), Some("12 OCT 2000"));
    assert_eq!(marriages[0].place.as_deref(), Some("Phoenix"));
    store.delete_event(&marriage.id).unwrap();
    assert_eq!(store.load_people().unwrap().len(), 3);
    assert_eq!(store.load_marriages().unwrap().len(), 1);
    assert_eq!(store.all_links().unwrap().len(), 1);
    store.delete_person(&c.id).unwrap();
    assert!(store.load_marriages().unwrap().is_empty());
}

#[test]
fn partnership_type_defaults_round_trips_and_rejects_values_outside_the_fixed_set() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("partnerships.ech")).unwrap();
    let a = store.add_person("Alex", None).unwrap();
    let b = store.add_person("Blair", None).unwrap();
    let c = store.add_person("Casey", None).unwrap();

    let default_marriage = store.link_spouses(&a.id, &b.id, None, None).unwrap();
    assert_eq!(
        default_marriage.partnership_type.as_deref(),
        Some("Marriage")
    );

    let civil_union = store
        .link_spouses_with_type(&a.id, &c.id, Some("2010"), None, "Civil union")
        .unwrap();
    assert_eq!(civil_union.partnership_type.as_deref(), Some("Civil union"));

    assert!(
        store
            .link_spouses_with_type(&b.id, &c.id, None, None, "Made up")
            .is_err()
    );
    // A rejected insert must not have created a stray marriage link.
    assert_eq!(store.load_marriages().unwrap().len(), 2);

    store
        .set_partnership_type(&civil_union.id, "Religious union")
        .unwrap();
    let reloaded = store
        .load_marriages()
        .unwrap()
        .into_iter()
        .find(|event| event.id == civil_union.id)
        .unwrap();
    assert_eq!(
        reloaded.partnership_type.as_deref(),
        Some("Religious union")
    );

    assert!(
        store
            .set_partnership_type(&civil_union.id, "Made up")
            .is_err()
    );

    store.undo().unwrap();
    let reloaded = store
        .load_marriages()
        .unwrap()
        .into_iter()
        .find(|event| event.id == civil_union.id)
        .unwrap();
    assert_eq!(reloaded.partnership_type.as_deref(), Some("Civil union"));
}

#[test]
fn marriage_gedcom_round_trip_keeps_childless_couples_dates_and_shared_children() {
    let dir = tempfile::tempdir().unwrap();
    let mut original = Store::open(&dir.path().join("original.ech")).unwrap();
    let a = original.add_person("Alex One", None).unwrap();
    let b = original.add_person("Blair Two", None).unwrap();
    let c = original.add_person("Casey Three", None).unwrap();
    let d = original.add_person("Drew Four", None).unwrap();
    original
        .link_spouses(&a.id, &b.id, Some("2000"), Some("Phoenix"))
        .unwrap();
    original.link_spouses(&b.id, &c.id, None, None).unwrap();
    original.add_parent(&a.id, &d.id).unwrap();
    original.add_parent(&b.id, &d.id).unwrap();
    let text = echelon::gedcom::write_with_marriages(
        &original.load_people().unwrap(),
        &original.all_links().unwrap(),
        &original.load_marriages().unwrap(),
    );
    assert_eq!(text.matches(" FAM\n").count(), 2);
    let parsed = echelon::gedcom::parse(&text).unwrap();
    assert_eq!(parsed.marriages.len(), 2);
    assert_eq!(parsed.links.len(), 2);
    let mut imported = Store::open(&dir.path().join("imported.ech")).unwrap();
    imported.add_person("Existing person", None).unwrap();
    imported.import_gedcom(&parsed).unwrap();
    let people = imported.load_people().unwrap();
    let marriages = imported.load_marriages().unwrap();
    assert_eq!(marriages.len(), 2);
    let dated = marriages.iter().find(|m| m.date.is_some()).unwrap();
    assert_eq!(dated.date.as_deref(), Some("2000"));
    assert_eq!(dated.place.as_deref(), Some("Phoenix"));
    assert_eq!(
        people.iter().find(|p| p.id == dated.person).unwrap().name,
        "Alex One"
    );
    assert_eq!(
        people
            .iter()
            .find(|p| Some(p.id.as_str()) == dated.partner.as_deref())
            .unwrap()
            .name,
        "Blair Two"
    );
    assert_eq!(imported.all_links().unwrap().len(), 2);
}

#[test]
fn stale_schema_version_with_new_columns_upgrades_without_losing_profile_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("partially-upgraded.ech");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("Migration Person", None).unwrap();
    store.set_favorite(&person.id, true).unwrap();
    store
        .update_notes(&person.id, Some("Keep this note"))
        .unwrap();
    drop(store);

    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("DROP TABLE research_item; DROP TABLE _undo_meta; PRAGMA user_version=6;")
        .unwrap();
    drop(raw);

    let mut store = Store::open_existing(&path).unwrap();
    let people = store.load_people().unwrap();
    assert_eq!(people[0].id, person.id);
    assert!(people[0].favorite);
    assert_eq!(people[0].notes.as_deref(), Some("Keep this note"));
    store
        .add_research_item(&person.id, "Check the 1910 census")
        .unwrap();
    drop(store);

    let mut store = Store::open_existing(&path).unwrap();
    assert_eq!(store.load_research_items(&person.id).unwrap().len(), 1);
    let raw = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = raw
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 22);
    store.undo().unwrap();
    assert!(store.load_research_items(&person.id).unwrap().is_empty());
}

#[test]
fn schema_v3_v7_and_v8_databases_upgrade_and_remain_reopenable() {
    let dir = tempfile::tempdir().unwrap();
    for version in [3, 7, 8, 9] {
        let path = dir.path().join(format!("version-{version}.ech"));
        let person_columns = match version {
            3 => {
                "name TEXT NOT NULL,birth_place TEXT,birth_date TEXT,death_date TEXT,death_place TEXT,sex TEXT"
            }
            7 => {
                "name TEXT NOT NULL,birth_place TEXT,birth_date TEXT,death_date TEXT,death_place TEXT,sex TEXT,favorite INTEGER NOT NULL DEFAULT 0"
            }
            _ => {
                "name TEXT NOT NULL,birth_place TEXT,birth_date TEXT,death_date TEXT,death_place TEXT,sex TEXT,favorite INTEGER NOT NULL DEFAULT 0,notes TEXT"
            }
        };
        let later_tables = if version >= 7 {
            "CREATE TABLE source(id INTEGER PRIMARY KEY,title TEXT NOT NULL,detail TEXT);
             CREATE TABLE event(id INTEGER PRIMARY KEY,kind TEXT NOT NULL,person_id INTEGER NOT NULL,partner_id INTEGER,date TEXT,place TEXT,source_id INTEGER);"
        } else {
            ""
        };
        let research_table = if version >= 9 {
            "CREATE TABLE research_item(id INTEGER PRIMARY KEY,person_id INTEGER NOT NULL,text TEXT NOT NULL,done INTEGER NOT NULL DEFAULT 0);"
        } else {
            ""
        };
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute_batch(&format!(
            "CREATE TABLE person(id INTEGER PRIMARY KEY,{person_columns});
             CREATE TABLE parent_child(parent_id INTEGER,child_id INTEGER,PRIMARY KEY(parent_id,child_id));
             CREATE TABLE alias(person_id INTEGER,value TEXT,PRIMARY KEY(person_id,value));
             {later_tables}
             {research_table}
             INSERT INTO person(id,name) VALUES(1,'Version {version} Person');
             PRAGMA user_version={version};"
        )).unwrap();
        drop(raw);

        let mut store = Store::open_existing(&path).unwrap();
        assert_eq!(
            store.load_people().unwrap()[0].name,
            format!("Version {version} Person")
        );
        let person = store.load_people().unwrap()[0].clone();
        store
            .add_research_item(&person.id, "Verify the source")
            .unwrap();
        drop(store);

        let store = Store::open_existing(&path).unwrap();
        assert_eq!(store.load_research_items(&person.id).unwrap().len(), 1);
        let raw = rusqlite::Connection::open(&path).unwrap();
        let actual: i64 = raw
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(actual, 22);
    }
}

#[test]
fn research_checklist_changes_are_persistent_and_undoable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("research.ech");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("Morgan Example", None).unwrap();
    let item = store
        .add_research_item(&person.id, "Check the 1900 census")
        .unwrap();
    store
        .update_research_item(&item.id, "Find the 1900 census record")
        .unwrap();
    store.set_research_item_done(&item.id, true).unwrap();
    assert_eq!(
        store.load_research_items(&person.id).unwrap()[0].text,
        "Find the 1900 census record"
    );
    assert!(store.load_research_items(&person.id).unwrap()[0].done);

    store.delete_research_item(&item.id).unwrap();
    assert!(store.load_research_items(&person.id).unwrap().is_empty());
    store.undo().unwrap();
    assert_eq!(
        store.load_research_items(&person.id).unwrap()[0].id,
        item.id
    );
    store.undo().unwrap();
    assert!(!store.load_research_items(&person.id).unwrap()[0].done);
    store.undo().unwrap();
    assert_eq!(
        store.load_research_items(&person.id).unwrap()[0].text,
        "Check the 1900 census"
    );
    store.redo().unwrap();
    store.redo().unwrap();
    store.redo().unwrap();
    assert!(store.load_research_items(&person.id).unwrap().is_empty());
}

#[test]
fn favorite_and_person_note_changes_survive_restart_and_undo_redo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profile-metadata.ech");
    let mut store = Store::open(&path).unwrap();
    let person = store.add_person("Profile Metadata", None).unwrap();
    store.set_favorite(&person.id, true).unwrap();
    store
        .update_notes(&person.id, Some("Initial research note"))
        .unwrap();
    drop(store);

    let mut store = Store::open_existing(&path).unwrap();
    let people = store.load_people().unwrap();
    let loaded = &people[0];
    assert!(loaded.favorite);
    assert_eq!(loaded.notes.as_deref(), Some("Initial research note"));
    store.undo().unwrap();
    assert_eq!(store.load_people().unwrap()[0].notes, None);
    store.undo().unwrap();
    assert!(!store.load_people().unwrap()[0].favorite);
    store.redo().unwrap();
    store.redo().unwrap();
    let people = store.load_people().unwrap();
    let loaded = &people[0];
    assert!(loaded.favorite);
    assert_eq!(loaded.notes.as_deref(), Some("Initial research note"));
}

#[test]
fn facts_support_multiple_citations_search_and_atomic_undo() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("facts.ech")).unwrap();
    let person = store.add_person("Evidence Example", None).unwrap();
    let first = store
        .add_source("Birth register", Some("County archive"))
        .unwrap();
    let second = store
        .add_source("Family Bible", Some("Private collection"))
        .unwrap();
    let fact = store
        .add_fact(
            &person.id,
            "Birth",
            None,
            Some("12 MAR 1875"),
            Some("Phoenix"),
            Some("The register gives the date; the family record confirms the place."),
            Some(&first.id),
            Some("Page 18"),
        )
        .unwrap();
    store
        .add_fact_citation(&fact.id, &second.id, Some("Birth entry"))
        .unwrap();

    let facts = store.load_facts(&person.id).unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].citations.len(), 2);
    assert_eq!(facts[0].citations[0].detail.as_deref(), Some("Page 18"));
    let people = store.load_people().unwrap();
    assert!(
        echelon::search(&people, "birth 1875 phoenix")[0]
            .reason
            .contains("fact")
    );

    store.delete_fact_citation(&fact.id, &second.id).unwrap();
    assert_eq!(store.load_facts(&person.id).unwrap()[0].citations.len(), 1);
    store.undo().unwrap();
    assert_eq!(store.load_facts(&person.id).unwrap()[0].citations.len(), 2);
    store
        .update_fact(
            &fact.id,
            "Birth",
            None,
            Some("13 MAR 1875"),
            Some("Phoenix"),
            None,
        )
        .unwrap();
    assert_eq!(
        store.load_facts(&person.id).unwrap()[0].date.as_deref(),
        Some("13 MAR 1875")
    );
    store.undo().unwrap();
    assert_eq!(
        store.load_facts(&person.id).unwrap()[0].date.as_deref(),
        Some("12 MAR 1875")
    );
    store.redo().unwrap();
    store.delete_fact(&fact.id).unwrap();
    assert!(store.load_facts(&person.id).unwrap().is_empty());
    store.undo().unwrap();
    assert_eq!(store.load_facts(&person.id).unwrap()[0].citations.len(), 2);
}
