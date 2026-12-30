//! Search primitives for a local-first family tree. No RootsMagic dependency.
pub mod family;
pub mod gedcom;
mod safety;
pub mod storage;
pub mod tree;
pub mod validation;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[derive(Clone, Debug)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub sex: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub favorite: bool,
    pub notes: Option<String>,
    pub research_items: Vec<String>,
    pub fact_texts: Vec<String>,
}

/// A citation. `detail` holds free-text specifics (page, URL, repository).
#[derive(Clone, Debug)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    pub source_type: Option<String>,
    pub creator: Option<String>,
    pub publication: Option<String>,
    pub repository: Option<String>,
    pub source_date: Option<String>,
    pub transcription: Option<String>,
    pub research_notes: Option<String>,
    /// Original, Derivative, Authored, or Uncertain; separate from the
    /// free-text `source_type` and never required.
    pub quality: Option<String>,
    /// Links to a reusable `Repository` record, kept alongside (never
    /// replacing) the free-text `repository` field above.
    pub repository_id: Option<String>,
    /// Links to a reusable `Collection` record.
    pub collection_id: Option<String>,
}

/// An institution, archive, or website that holds research material, kept
/// once and reused across many sources instead of retyped as free text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    pub id: String,
    pub name: String,
    pub address: Option<String>,
    pub url: Option<String>,
    pub contact: Option<String>,
    pub notes: Option<String>,
}

/// A named grouping of records — a specific microfilm, record set, or
/// archival collection — optionally held by a `Repository`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    pub repository: Option<String>,
    pub name: String,
    pub description: Option<String>,
}

/// An image, document, audio, or video file managed by reference. The file at
/// `path` is never copied, moved, or edited by Echelon; `notes` holds a
/// transcription or description kept alongside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    pub id: String,
    pub path: String,
    /// Image, Document, Audio, or Video.
    pub kind: String,
    pub caption: Option<String>,
    pub media_date: Option<String>,
    pub place: Option<String>,
    pub source_id: Option<String>,
    pub notes: Option<String>,
    /// People this media shows or concerns, most recently linked first.
    pub people: Vec<String>,
}

/// A dated/placed life event attached to one person, optionally to a second
/// (`partner`, used for marriages), and optionally citing a `source`.
#[derive(Clone, Debug)]
pub struct Event {
    pub id: String,
    pub kind: String,
    pub person: String,
    pub partner: Option<String>,
    pub date: Option<String>,
    pub place: Option<String>,
    pub source: Option<String>,
    /// Only meaningful on a partner-linked (marriage-like) event: Marriage,
    /// Civil union, Religious union, Informal, or Unknown. `None` means
    /// Marriage, the only kind recorded before this field existed.
    pub partnership_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResearchItem {
    pub id: String,
    pub person: String,
    pub text: String,
    pub done: bool,
    /// Low, Medium, or High; `None` means not set.
    pub priority: Option<String>,
    pub due_date: Option<String>,
    /// Filled in when the item is marked done, explaining what was found.
    pub completion_note: Option<String>,
    /// A second person this question concerns, such as a disputed parent or
    /// spouse, kept alongside `person` rather than replacing it.
    pub related_person: Option<String>,
    pub place: Option<String>,
    pub source_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub id: String,
    pub person: String,
    pub kind: String,
    pub value: Option<String>,
    pub date: Option<String>,
    pub date_qualifier: String,
    pub place: Option<String>,
    pub structured_place: Option<StructuredPlace>,
    pub note: Option<String>,
    pub status: String,
    pub citations: Vec<FactCitation>,
}

/// Optional hierarchy and coordinates for the place attached to one fact.
/// `Fact::place` remains the original wording transcribed from the source.
#[derive(Clone, Debug, PartialEq)]
pub struct StructuredPlace {
    pub locality: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactCitation {
    pub source: String,
    pub detail: Option<String>,
}

/// Full detail on one parent/child link, beyond the bare `(parent, child)`
/// pair used for tree layout and search.
#[derive(Clone, Debug, PartialEq)]
pub struct Relationship {
    pub parent: String,
    pub child: String,
    /// Biological, Adoptive, Step, Foster, Guardian, or Other.
    pub relationship_type: String,
    pub date: Option<String>,
    pub place: Option<String>,
    pub note: Option<String>,
    pub citations: Vec<FactCitation>,
}

#[derive(Debug)]
pub struct SearchResult<'a> {
    pub person: &'a Person,
    pub reason: String,
    pub score: u16,
}

fn normalize(text: &str) -> String {
    // ASCII needs no Unicode decomposition or combining-mark filtering.
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn token_match(haystack: &str, terms: &[&str]) -> bool {
    terms.iter().all(|term| {
        haystack
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| !word.is_empty() && word.starts_with(term))
    })
}

/// Match every query term across fields, then rank and explain the strongest hits.
pub fn search<'a>(people: &'a [Person], query: &str) -> Vec<SearchResult<'a>> {
    search_with_family(people, &[], query)
}

/// Search personal fields and linked parents/children without changing the stored people.
pub fn search_with_family<'a>(
    people: &'a [Person],
    links: &[(String, String)],
    query: &str,
) -> Vec<SearchResult<'a>> {
    let query = normalize(query.trim());
    let terms: Vec<&str> = query.split_whitespace().collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let by_id: std::collections::HashMap<&str, &Person> =
        people.iter().map(|p| (p.id.as_str(), p)).collect();
    let mut family: std::collections::HashMap<&str, Vec<(&'static str, String, u16)>> =
        std::collections::HashMap::new();
    for (parent_id, child_id) in links {
        if let (Some(parent), Some(child)) =
            (by_id.get(parent_id.as_str()), by_id.get(child_id.as_str()))
        {
            family.entry(child_id.as_str()).or_default().push((
                "parent",
                normalize(&parent.name),
                30,
            ));
            family.entry(parent_id.as_str()).or_default().push((
                "child",
                normalize(&child.name),
                28,
            ));
            for alias in &parent.aliases {
                family
                    .entry(child_id.as_str())
                    .or_default()
                    .push(("parent", normalize(alias), 26));
            }
            for alias in &child.aliases {
                family
                    .entry(parent_id.as_str())
                    .or_default()
                    .push(("child", normalize(alias), 24));
            }
        }
    }
    let mut results: Vec<_> = people
        .iter()
        .filter_map(|person| {
            let id = normalize(&person.id);
            let name = normalize(&person.name);
            if id == query {
                return Some(SearchResult {
                    person,
                    reason: "ID".into(),
                    score: 1000,
                });
            }
            if name == query {
                return Some(SearchResult {
                    person,
                    reason: "name".into(),
                    score: 900,
                });
            }
            let mut fields = vec![("name", name.as_str(), 70u16), ("ID", id.as_str(), 65)];
            let aliases: Vec<String> = person.aliases.iter().map(|a| normalize(a)).collect();
            for alias in &aliases {
                fields.push(("alias", alias.as_str(), 60));
            }
            let birth_place = person.birth_place.as_deref().map(normalize);
            let birth_date = person.birth_date.as_deref().map(normalize);
            let death_date = person.death_date.as_deref().map(normalize);
            let death_place = person.death_place.as_deref().map(normalize);
            let sex = person.sex.as_deref().map(normalize);
            let notes = person.notes.as_deref().map(normalize);
            let research_items: Vec<String> = person
                .research_items
                .iter()
                .map(|item| normalize(item))
                .collect();
            let fact_texts: Vec<String> = person
                .fact_texts
                .iter()
                .map(|fact| normalize(fact))
                .collect();
            for (label, value, weight) in [
                ("birth place", &birth_place, 40),
                ("birth date", &birth_date, 38),
                ("death date", &death_date, 36),
                ("death place", &death_place, 34),
                ("sex", &sex, 20),
                ("notes", &notes, 18),
            ] {
                if let Some(value) = value {
                    fields.push((label, value.as_str(), weight));
                }
            }
            for item in &research_items {
                fields.push(("research item", item.as_str(), 16));
            }
            for fact in &fact_texts {
                fields.push(("fact", fact.as_str(), 24));
            }
            if let Some(relatives) = family.get(person.id.as_str()) {
                for (role, name, weight) in relatives {
                    fields.push((*role, name.as_str(), *weight));
                }
            }
            let mut score = 0;
            let mut reasons = Vec::new();
            for term in &terms {
                let (reason, _, weight) = fields
                    .iter()
                    .find(|(_, value, _)| token_match(value, &[*term]))?;
                score += weight;
                if !reasons.contains(reason) {
                    reasons.push(*reason);
                }
            }
            Some(SearchResult {
                person,
                reason: reasons.join(" + "),
                score,
            })
        })
        .collect();
    results.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.person.name.cmp(&b.person.name))
            .then_with(|| a.person.id.cmp(&b.person.id))
    });
    results
}
