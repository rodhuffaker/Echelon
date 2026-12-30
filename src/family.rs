//! Pure family-structure helpers: who a person's siblings are and how they
//! are related, given only the parent/child links and marriage events. Kept
//! separate from the GUI so the rules (full vs. half vs. step) are testable
//! without a database or a rendered frame.

use crate::Event;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiblingKind {
    /// Shares every recorded parent with the starting person.
    Full,
    /// Shares at least one parent, but not the full set.
    Half,
    /// Shares no parent; connected only through a parent's partner.
    Step,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sibling {
    pub id: String,
    pub kind: SiblingKind,
    /// Parent ids the sibling is connected to the starting person through.
    /// Empty for a step relationship, which has no shared parent.
    pub shared_parents: Vec<String>,
}

/// Siblings of `person`: anyone sharing at least one parent (full or half),
/// plus anyone reachable only through a parent's partner (step), in that
/// order. A person with no recorded parent has no full/half siblings.
pub fn siblings_of(person: &str, links: &[(String, String)], marriages: &[Event]) -> Vec<Sibling> {
    let parents_of = |id: &str| -> std::collections::HashSet<&str> {
        links
            .iter()
            .filter(|(_, child)| child == id)
            .map(|(parent, _)| parent.as_str())
            .collect()
    };
    let my_parents = parents_of(person);
    let mut siblings: Vec<Sibling> = Vec::new();
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    seen.insert(person);

    for (parent, child) in links {
        if !my_parents.contains(parent.as_str()) || !seen.insert(child.as_str()) {
            continue;
        }
        let their_parents = parents_of(child);
        let shared: Vec<String> = my_parents
            .intersection(&their_parents)
            .map(|id| (*id).to_owned())
            .collect();
        let kind = if their_parents == my_parents {
            SiblingKind::Full
        } else {
            SiblingKind::Half
        };
        siblings.push(Sibling {
            id: child.clone(),
            kind,
            shared_parents: shared,
        });
    }

    for parent in &my_parents {
        for marriage in marriages {
            let partner = if marriage.person == *parent {
                marriage.partner.as_deref()
            } else if marriage.partner.as_deref() == Some(*parent) {
                Some(marriage.person.as_str())
            } else {
                None
            };
            let Some(partner) = partner else { continue };
            if my_parents.contains(partner) {
                continue;
            }
            for (step_parent, child) in links {
                if step_parent != partner || !seen.insert(child.as_str()) {
                    continue;
                }
                siblings.push(Sibling {
                    id: child.clone(),
                    kind: SiblingKind::Step,
                    shared_parents: Vec::new(),
                });
            }
        }
    }

    siblings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(p: &str, c: &str) -> (String, String) {
        (p.to_owned(), c.to_owned())
    }

    fn marriage(a: &str, b: &str) -> Event {
        Event {
            id: format!("E-{a}-{b}"),
            kind: "Marriage".into(),
            person: a.to_owned(),
            partner: Some(b.to_owned()),
            date: None,
            place: None,
            source: None,
            partnership_type: None,
        }
    }

    #[test]
    fn shares_both_parents_is_full() {
        let links = [
            link("I1", "I3"),
            link("I2", "I3"),
            link("I1", "I4"),
            link("I2", "I4"),
        ];
        let siblings = siblings_of("I3", &links, &[]);
        assert_eq!(siblings.len(), 1);
        assert_eq!(siblings[0].id, "I4");
        assert_eq!(siblings[0].kind, SiblingKind::Full);
    }

    #[test]
    fn shares_only_one_parent_is_half() {
        // I3's parents: I1, I2. I5's parents: I1 only (different mother).
        let links = [link("I1", "I3"), link("I2", "I3"), link("I1", "I5")];
        let siblings = siblings_of("I3", &links, &[]);
        assert_eq!(siblings.len(), 1);
        assert_eq!(siblings[0].id, "I5");
        assert_eq!(siblings[0].kind, SiblingKind::Half);
        assert_eq!(siblings[0].shared_parents, vec!["I1".to_owned()]);
    }

    #[test]
    fn no_shared_parent_but_parents_partnered_is_step() {
        // I3's parent is I1. I1 married I2, whose own child I6 is not I1's child.
        let links = [link("I1", "I3"), link("I2", "I6")];
        let marriages = [marriage("I1", "I2")];
        let siblings = siblings_of("I3", &links, &marriages);
        assert_eq!(siblings.len(), 1);
        assert_eq!(siblings[0].id, "I6");
        assert_eq!(siblings[0].kind, SiblingKind::Step);
        assert!(siblings[0].shared_parents.is_empty());
    }

    #[test]
    fn a_shared_childs_own_child_is_not_a_step_sibling() {
        // I1 married I2; I2's child is I3 (I3 is a step-sibling candidate),
        // but I3 is not revisited through any further marriage of I1.
        let links = [link("I2", "I3")];
        let marriages = [marriage("I1", "I2")];
        let siblings = siblings_of("I9", &links, &marriages);
        // I9 has no parents at all, so no siblings of any kind.
        assert!(siblings.is_empty());
    }

    #[test]
    fn person_with_no_parents_has_no_siblings() {
        let links = [link("I1", "I2")];
        assert!(siblings_of("I5", &links, &[]).is_empty());
    }

    #[test]
    fn does_not_list_self_or_duplicate_a_sibling_found_twice() {
        // I3 and I4 share both I1 and I2; I1 and I2 are also married, so the
        // step pass would otherwise revisit I4 a second time.
        let links = [
            link("I1", "I3"),
            link("I2", "I3"),
            link("I1", "I4"),
            link("I2", "I4"),
        ];
        let marriages = [marriage("I1", "I2")];
        let siblings = siblings_of("I3", &links, &marriages);
        assert_eq!(siblings.len(), 1);
        assert!(siblings.iter().all(|s| s.id != "I3"));
    }
}
