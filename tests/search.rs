use echelon::{Person, search, search_with_family};

fn people() -> Vec<Person> {
    vec![
        Person {
            id: "I1".into(),
            name: "José Muñoz".into(),
            aliases: vec!["Pepe Munoz".into()],
            sex: Some("Male".into()),
            birth_place: Some("Valparaíso, Chile".into()),
            birth_date: None,
            death_date: None,
            death_place: None,
            favorite: false,
            notes: None,
            research_items: Vec::new(),
            fact_texts: Vec::new(),
        },
        Person {
            id: "I2".into(),
            name: "Josefina Muñoz".into(),
            aliases: vec![],
            sex: Some("Female".into()),
            birth_place: Some("Santiago, Chile".into()),
            birth_date: None,
            death_date: None,
            death_place: None,
            favorite: false,
            notes: None,
            research_items: Vec::new(),
            fact_texts: Vec::new(),
        },
    ]
}

#[test]
fn accent_insensitive_partial_name_ranks_exact_tokens_first() {
    let fixture = people();
    let results = search(&fixture, "jose munoz");
    assert_eq!(results[0].person.id, "I1");
    assert!(results[0].reason.contains("name"));
}

#[test]
fn alias_and_place_are_searchable() {
    assert_eq!(search(&people(), "pepe")[0].person.id, "I1");
    assert_eq!(search(&people(), "valparaiso")[0].person.id, "I1");
}

#[test]
fn searches_dates_and_death_place_with_match_explanation() {
    let mut fixture = people();
    fixture[0].birth_date = Some("12 MAR 1870".into());
    fixture[0].death_date = Some("1942".into());
    fixture[0].death_place = Some("Concepción, Chile".into());
    assert_eq!(search(&fixture, "1870")[0].reason, "birth date");
    assert_eq!(search(&fixture, "1942")[0].reason, "death date");
    assert_eq!(search(&fixture, "concepcion")[0].reason, "death place");
}

#[test]
fn combines_name_and_vital_year_across_fields() {
    let mut fixture = people();
    fixture[0].birth_date = Some("1870".into());
    fixture[1].birth_date = Some("1880".into());
    let results = search(&fixture, "munoz 1870");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].person.id, "I1");
    assert!(results[0].reason.contains("name"));
    assert!(results[0].reason.contains("birth date"));
}

#[test]
fn family_search_finds_child_by_parent_and_explains_match() {
    let fixture = people();
    let links = vec![("I2".to_string(), "I1".to_string())];
    let results = search_with_family(&fixture, &links, "josefina pepe");
    assert!(
        results
            .iter()
            .any(|r| r.person.id == "I1" && r.reason.contains("parent"))
    );
    assert_eq!(
        search_with_family(&fixture, &links, "josefina")[0]
            .person
            .id,
        "I2"
    );
    assert!(
        search_with_family(&fixture, &links, "josefina")
            .iter()
            .any(|r| r.person.id == "I1" && r.reason.contains("parent"))
    );
}

#[test]
fn family_search_does_not_match_unlinked_names() {
    let fixture = people();
    assert!(search_with_family(&fixture, &[], "josefina pepe").is_empty());
}

#[test]
fn searches_sex_and_combines_with_name() {
    let fixture = people();
    assert_eq!(search(&fixture, "female")[0].person.id, "I2");
    let results = search(&fixture, "josefina female");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].person.id, "I2");
    assert!(results[0].reason.contains("sex"));
}

#[test]
fn ids_match_exactly_and_empty_queries_return_nothing() {
    assert_eq!(search(&people(), "I2")[0].person.id, "I2");
    assert!(search(&people(), "  ").is_empty());
}
