//! Read-only checks across the whole family tree for structural and date
//! problems worth a user's attention: cycles, dates that cannot be true,
//! duplicate marriage records, and contradictory links. `check` only reports
//! what it finds; nothing here edits or deletes a record.

use crate::{Event, Person, Relationship};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueKind {
    Cycle,
    ImpossibleDate,
    DuplicateLink,
    Contradictory,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub kind: IssueKind,
    /// Person ids this issue concerns, for linking back to their profiles.
    pub people: Vec<String>,
    pub message: String,
}

pub fn check(
    people: &[Person],
    links: &[(String, String)],
    relationships: &[Relationship],
    marriages: &[Event],
) -> Vec<Issue> {
    let mut issues = cycles(links);
    issues.extend(impossible_dates(people, relationships, marriages));
    issues.extend(duplicate_links(marriages));
    issues.extend(contradictory(links, relationships));
    issues
}

/// One issue per cycle, naming every person on it, rather than one per
/// edge: a cycle of N links would otherwise be reported N times.
fn cycles(links: &[(String, String)]) -> Vec<Issue> {
    let mut children: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    let mut nodes: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (parent, child) in links {
        children
            .entry(parent.as_str())
            .or_default()
            .push(child.as_str());
        nodes.insert(parent.as_str());
        nodes.insert(child.as_str());
    }
    let on_a_cycle: Vec<&str> = nodes
        .into_iter()
        .filter(|&node| reachable(node, node, &children))
        .collect();
    let mut groups: Vec<Vec<&str>> = Vec::new();
    for node in on_a_cycle {
        match groups.iter_mut().find(|group| {
            reachable(node, group[0], &children) && reachable(group[0], node, &children)
        }) {
            Some(group) => group.push(node),
            None => groups.push(vec![node]),
        }
    }
    groups
        .into_iter()
        .map(|mut group| {
            group.sort();
            Issue {
                kind: IssueKind::Cycle,
                people: group.iter().map(|id| (*id).to_owned()).collect(),
                message: format!(
                    "{} form a parent/child cycle: each is recorded as an ancestor of another \
                     in the group, which loops back. Fix the direction of one of these links.",
                    group.join(", ")
                ),
            }
        })
        .collect()
}

/// Whether `to` is reachable from `from` by following at least one
/// parent→child edge (so `reachable(n, n, ...)` asks whether `n` is on a
/// cycle, not whether it trivially equals itself).
fn reachable<'a>(
    from: &'a str,
    to: &'a str,
    children: &std::collections::HashMap<&'a str, Vec<&'a str>>,
) -> bool {
    let mut stack: Vec<&str> = children.get(from).cloned().unwrap_or_default();
    let mut visited = std::collections::HashSet::new();
    while let Some(node) = stack.pop() {
        if node == to {
            return true;
        }
        if visited.insert(node) {
            if let Some(kids) = children.get(node) {
                stack.extend(kids.iter().copied());
            }
        }
    }
    false
}

/// The first plausible year (1000-2999) found in free-text `date`.
fn year_of(date: &str) -> Option<i32> {
    date.to_ascii_uppercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| token.len() == 4)
        .find_map(|token| {
            token
                .parse::<i32>()
                .ok()
                .filter(|year| (1000..=2999).contains(year))
        })
}

fn impossible_dates(
    people: &[Person],
    relationships: &[Relationship],
    marriages: &[Event],
) -> Vec<Issue> {
    let mut issues = Vec::new();
    let birth_year: std::collections::HashMap<&str, i32> = people
        .iter()
        .filter_map(|p| Some((p.id.as_str(), year_of(p.birth_date.as_deref()?)?)))
        .collect();
    let death_year: std::collections::HashMap<&str, i32> = people
        .iter()
        .filter_map(|p| Some((p.id.as_str(), year_of(p.death_date.as_deref()?)?)))
        .collect();
    let name_of = |id: &str| -> String {
        people
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.to_owned())
    };

    for person in people {
        if let (Some(birth), Some(death)) = (
            person.birth_date.as_deref().and_then(year_of),
            person.death_date.as_deref().and_then(year_of),
        ) && death < birth
        {
            issues.push(Issue {
                kind: IssueKind::ImpossibleDate,
                people: vec![person.id.clone()],
                message: format!(
                    "{} has a death year ({death}) before their birth year ({birth}).",
                    person.name
                ),
            });
        }
    }

    for relationship in relationships {
        let (Some(&parent_birth), Some(&child_birth)) = (
            birth_year.get(relationship.parent.as_str()),
            birth_year.get(relationship.child.as_str()),
        ) else {
            continue;
        };
        if child_birth < parent_birth {
            issues.push(Issue {
                kind: IssueKind::ImpossibleDate,
                people: vec![relationship.parent.clone(), relationship.child.clone()],
                message: format!(
                    "{} (born {child_birth}) is recorded as the child of {} (born {parent_birth}), \
                     who was born after them.",
                    name_of(&relationship.child),
                    name_of(&relationship.parent)
                ),
            });
        } else if let Some(&parent_death) = death_year.get(relationship.parent.as_str())
            && child_birth > parent_death + 1
        {
            issues.push(Issue {
                kind: IssueKind::ImpossibleDate,
                people: vec![relationship.parent.clone(), relationship.child.clone()],
                message: format!(
                    "{} (born {child_birth}) is recorded as the child of {}, who died in \
                     {parent_death}, more than a year earlier.",
                    name_of(&relationship.child),
                    name_of(&relationship.parent)
                ),
            });
        }
    }

    for marriage in marriages {
        let Some(partner) = &marriage.partner else {
            continue;
        };
        let Some(married) = marriage.date.as_deref().and_then(year_of) else {
            continue;
        };
        let spouses = [marriage.person.as_str(), partner.as_str()];
        if let Some((id, birth)) = spouses
            .into_iter()
            .filter_map(|id| birth_year.get(id).map(|&birth| (id, birth)))
            .find(|&(_, birth)| married < birth)
        {
            issues.push(Issue {
                kind: IssueKind::ImpossibleDate,
                people: vec![marriage.person.clone(), partner.clone()],
                message: format!(
                    "{} married in {married}, before {} was born ({birth}).",
                    name_of(&marriage.person),
                    name_of(id)
                ),
            });
        }
        if let Some((id, death)) = spouses
            .into_iter()
            .filter_map(|id| death_year.get(id).map(|&death| (id, death)))
            .find(|&(_, death)| married > death)
        {
            issues.push(Issue {
                kind: IssueKind::ImpossibleDate,
                people: vec![marriage.person.clone(), partner.clone()],
                message: format!(
                    "{} married in {married}, after {} died ({death}).",
                    name_of(&marriage.person),
                    name_of(id)
                ),
            });
        }
    }

    issues
}

fn duplicate_links(marriages: &[Event]) -> Vec<Issue> {
    let mut seen: std::collections::BTreeMap<(String, String, Option<String>), usize> =
        std::collections::BTreeMap::new();
    for event in marriages {
        let Some(partner) = &event.partner else {
            continue;
        };
        let mut pair = [event.person.clone(), partner.clone()];
        pair.sort();
        *seen
            .entry((pair[0].clone(), pair[1].clone(), event.date.clone()))
            .or_default() += 1;
    }
    seen.into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|((first, second, _), count)| Issue {
            kind: IssueKind::DuplicateLink,
            people: vec![first.clone(), second.clone()],
            message: format!(
                "{first} and {second} have {count} marriage records with the same date; one may be a duplicate."
            ),
        })
        .collect()
}

fn contradictory(links: &[(String, String)], relationships: &[Relationship]) -> Vec<Issue> {
    let mut issues = Vec::new();
    let link_set: std::collections::HashSet<(&str, &str)> = links
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();
    let mut reported_pairs: std::collections::HashSet<(String, String)> =
        std::collections::HashSet::new();
    for (parent, child) in links {
        if link_set.contains(&(child.as_str(), parent.as_str())) {
            let mut pair = [parent.clone(), child.clone()];
            pair.sort();
            if reported_pairs.insert((pair[0].clone(), pair[1].clone())) {
                issues.push(Issue {
                    kind: IssueKind::Contradictory,
                    people: pair.to_vec(),
                    message: format!(
                        "{} and {} are each recorded as the other's parent.",
                        pair[0], pair[1]
                    ),
                });
            }
        }
    }

    let mut biological_parents: std::collections::BTreeMap<&str, Vec<&str>> =
        std::collections::BTreeMap::new();
    for relationship in relationships {
        if relationship.relationship_type == "Biological" {
            biological_parents
                .entry(relationship.child.as_str())
                .or_default()
                .push(relationship.parent.as_str());
        }
    }
    for (child, parents) in biological_parents {
        if parents.len() > 2 {
            let mut people = vec![child.to_owned()];
            people.extend(parents.iter().map(|p| (*p).to_owned()));
            issues.push(Issue {
                kind: IssueKind::Contradictory,
                people,
                message: format!(
                    "{child} has {} recorded biological parents; a person can have at most two.",
                    parents.len()
                ),
            });
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str, name: &str, birth: Option<&str>, death: Option<&str>) -> Person {
        Person {
            id: id.into(),
            name: name.into(),
            aliases: Vec::new(),
            sex: None,
            birth_place: None,
            birth_date: birth.map(str::to_owned),
            death_date: death.map(str::to_owned),
            death_place: None,
            favorite: false,
            notes: None,
            research_items: Vec::new(),
            fact_texts: Vec::new(),
        }
    }

    fn relationship(parent: &str, child: &str, kind: &str) -> Relationship {
        Relationship {
            parent: parent.into(),
            child: child.into(),
            relationship_type: kind.into(),
            date: None,
            place: None,
            note: None,
            citations: Vec::new(),
        }
    }

    fn marriage(a: &str, b: &str, date: Option<&str>) -> Event {
        Event {
            id: format!("E-{a}-{b}-{date:?}"),
            kind: "Marriage".into(),
            person: a.into(),
            partner: Some(b.into()),
            date: date.map(str::to_owned),
            place: None,
            source: None,
            partnership_type: None,
        }
    }

    #[test]
    fn direct_two_person_cycle_is_flagged() {
        let links = [
            ("I1".to_owned(), "I2".to_owned()),
            ("I2".to_owned(), "I1".to_owned()),
        ];
        let issues = cycles(&links);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind, IssueKind::Cycle);
    }

    #[test]
    fn longer_cycle_through_a_grandchild_is_flagged() {
        let links = [
            ("I1".to_owned(), "I2".to_owned()),
            ("I2".to_owned(), "I3".to_owned()),
            ("I3".to_owned(), "I1".to_owned()),
        ];
        assert_eq!(cycles(&links).len(), 1);
    }

    #[test]
    fn an_ordinary_tree_has_no_cycles() {
        let links = [
            ("I1".to_owned(), "I2".to_owned()),
            ("I2".to_owned(), "I3".to_owned()),
        ];
        assert!(cycles(&links).is_empty());
    }

    #[test]
    fn child_born_before_parent_is_impossible() {
        let people = [
            person("I1", "Parent", Some("1990"), None),
            person("I2", "Child", Some("1980"), None),
        ];
        let relationships = [relationship("I1", "I2", "Biological")];
        let issues = impossible_dates(&people, &relationships, &[]);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind, IssueKind::ImpossibleDate);
    }

    #[test]
    fn child_born_long_after_parent_died_is_impossible() {
        let people = [
            person("I1", "Parent", Some("1900"), Some("1930")),
            person("I2", "Child", Some("1950"), None),
        ];
        let relationships = [relationship("I1", "I2", "Biological")];
        assert_eq!(impossible_dates(&people, &relationships, &[]).len(), 1);
    }

    #[test]
    fn child_born_the_year_after_parent_died_is_tolerated() {
        let people = [
            person("I1", "Parent", Some("1900"), Some("1930")),
            person("I2", "Child", Some("1931"), None),
        ];
        let relationships = [relationship("I1", "I2", "Biological")];
        assert!(impossible_dates(&people, &relationships, &[]).is_empty());
    }

    #[test]
    fn death_before_birth_is_impossible() {
        let people = [person("I1", "Backwards", Some("1950"), Some("1940"))];
        assert_eq!(impossible_dates(&people, &[], &[]).len(), 1);
    }

    #[test]
    fn marriage_before_a_spouses_birth_is_impossible() {
        let people = [
            person("I1", "A", Some("1950"), None),
            person("I2", "B", Some("1950"), None),
        ];
        let marriages = [marriage("I1", "I2", Some("1940"))];
        assert_eq!(impossible_dates(&people, &[], &marriages).len(), 1);
    }

    #[test]
    fn marriage_after_a_spouses_death_is_impossible() {
        let people = [
            person("I1", "A", Some("1950"), Some("1980")),
            person("I2", "B", Some("1950"), None),
        ];
        let marriages = [marriage("I1", "I2", Some("1990"))];
        assert_eq!(impossible_dates(&people, &[], &marriages).len(), 1);
    }

    #[test]
    fn ordinary_marriage_within_both_lifetimes_is_fine() {
        let people = [
            person("I1", "A", Some("1950"), None),
            person("I2", "B", Some("1950"), None),
        ];
        let marriages = [marriage("I1", "I2", Some("1975"))];
        assert!(impossible_dates(&people, &[], &marriages).is_empty());
    }

    #[test]
    fn same_pair_same_date_marriage_twice_is_a_duplicate() {
        let marriages = [
            marriage("I1", "I2", Some("2000")),
            marriage("I2", "I1", Some("2000")),
        ];
        let issues = duplicate_links(&marriages);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind, IssueKind::DuplicateLink);
    }

    #[test]
    fn remarriage_on_a_different_date_is_not_a_duplicate() {
        let marriages = [
            marriage("I1", "I2", Some("2000")),
            marriage("I1", "I2", Some("2010")),
        ];
        assert!(duplicate_links(&marriages).is_empty());
    }

    #[test]
    fn spouses_also_linked_as_parent_and_child_is_contradictory() {
        let links = [("I1".to_owned(), "I2".to_owned())];
        // Reuse the parent/child pair as if also recorded as spouses: the
        // check only needs the links list for this rule.
        let issues = contradictory(&[("I2".to_owned(), "I1".to_owned()), links[0].clone()], &[]);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind, IssueKind::Contradictory);
    }

    #[test]
    fn three_biological_parents_is_contradictory() {
        let relationships = [
            relationship("I1", "I4", "Biological"),
            relationship("I2", "I4", "Biological"),
            relationship("I3", "I4", "Biological"),
        ];
        let issues = contradictory(&[], &relationships);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind, IssueKind::Contradictory);
    }

    #[test]
    fn two_biological_parents_is_fine() {
        let relationships = [
            relationship("I1", "I4", "Biological"),
            relationship("I2", "I4", "Biological"),
        ];
        assert!(contradictory(&[], &relationships).is_empty());
    }

    #[test]
    fn a_third_non_biological_parent_is_fine() {
        let relationships = [
            relationship("I1", "I4", "Biological"),
            relationship("I2", "I4", "Biological"),
            relationship("I3", "I4", "Guardian"),
        ];
        assert!(contradictory(&[], &relationships).is_empty());
    }
}
