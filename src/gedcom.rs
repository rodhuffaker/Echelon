//! Minimal GEDCOM reader, covering a practical subset of both 5.5.1 and
//! 7.0: enough to import people and parent/child links, life events, and
//! sources into an Echelon database. Reading does not branch on the file's
//! declared GEDCOM version — the tags this module understands are the same
//! across 5.5.1 and 7.0 — except for shared notes, where 7.0 renames the
//! 5.5.1 `NOTE` record to `SNOTE`; both are resolved the same way (see
//! `collect_shared_notes`). This is not a full GEDCOM implementation;
//! unsupported top-level records are retained as opaque text, while unknown
//! subordinate tags on supported records are not retained. Writing always
//! produces GEDCOM 5.5.1.

/// A person parsed from an INDI record, keyed by its GEDCOM cross-reference id.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomPerson {
    pub xref: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    /// From the INDI's own level-1 NOTE tag(s); more than one is joined with
    /// a blank line, since Echelon's person has a single free-text notes field.
    pub notes: Option<String>,
}

/// The parsed tree: people, `(parent_xref, child_xref)` links, and marriages.
#[derive(Debug, Default, PartialEq)]
pub struct GedcomTree {
    pub people: Vec<GedcomPerson>,
    pub links: Vec<(String, String)>,
    /// `(parent_xref, child_xref, type)` for each link whose FAMC carried a
    /// PEDI value; links not listed here default to Biological. `type` is
    /// the raw PEDI text — pass it through `normalize_relationship_type`.
    pub relationship_types: Vec<(String, String, String)>,
    pub marriages: Vec<GedcomMarriage>,
    pub events: Vec<GedcomEvent>,
    pub sources: Vec<GedcomSource>,
    pub repositories: Vec<GedcomRepository>,
    pub collections: Vec<GedcomCollection>,
    pub media: Vec<GedcomMedia>,
    pub facts: Vec<GedcomFact>,
    /// Unsupported top-level records preserved as GEDCOM text blocks.
    pub opaque_records: Vec<String>,
}

/// A generic claim parsed from a GEDCOM individual attribute (OCCU, RELI,
/// the catch-all FACT, …), kept distinct from `GedcomEvent`: a fact can cite
/// more than one source and carries Echelon's own evidence status.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GedcomFact {
    pub person: String,
    pub kind: String,
    pub value: Option<String>,
    pub date: Option<String>,
    pub place: Option<String>,
    pub locality: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub note: Option<String>,
    /// Echelon's evidence status (Working/Supported/Disputed/Rejected),
    /// written and read back via a non-standard `_STATUS` tag.
    pub status: Option<String>,
    /// `(source_xref, page_detail)` for each citation.
    pub sources: Vec<(String, Option<String>)>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomEvent {
    pub person: String,
    pub partner: Option<String>,
    pub kind: String,
    pub date: Option<String>,
    pub place: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomSource {
    pub xref: String,
    pub title: String,
    pub detail: Option<String>,
    pub source_type: Option<String>,
    pub creator: Option<String>,
    pub publication: Option<String>,
    pub repository: Option<String>,
    pub source_date: Option<String>,
    pub transcription: Option<String>,
    pub research_notes: Option<String>,
    pub quality: Option<String>,
    pub repository_xref: Option<String>,
    pub collection_name: Option<String>,
    pub collection_description: Option<String>,
    pub collection_xref: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomRepository {
    pub xref: String,
    pub name: String,
    pub address: Option<String>,
    pub url: Option<String>,
    pub contact: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomCollection {
    pub xref: String,
    pub repository_xref: Option<String>,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomMedia {
    pub xref: String,
    pub path: String,
    pub kind: Option<String>,
    pub caption: Option<String>,
    pub date: Option<String>,
    pub place: Option<String>,
    pub source_xref: Option<String>,
    pub notes: Option<String>,
    pub people: Vec<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GedcomMarriage {
    pub first: String,
    pub second: String,
    pub date: Option<String>,
    pub place: Option<String>,
    pub source: Option<String>,
    /// The MARR event's TYPE subordinate, e.g. "Civil union". `None` means a
    /// plain marriage (GEDCOM has no tag for the "Marriage" case itself).
    pub partnership_type: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum GedcomError {
    /// No INDI records were found — this is almost certainly not a GEDCOM file.
    NoPeople,
}

impl std::fmt::Display for GedcomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GedcomError::NoPeople => write!(f, "No individuals (INDI records) found"),
        }
    }
}

impl std::error::Error for GedcomError {}

/// One parsed GEDCOM line: `level [@xref@] tag [value]`.
struct Line<'a> {
    level: u8,
    xref: Option<&'a str>,
    tag: &'a str,
    value: Option<&'a str>,
}

fn parse_line(raw: &str) -> Option<Line<'_>> {
    // GEDCOM lines can carry a BOM on the first line; trim it defensively.
    let raw = raw
        .trim_start_matches('\u{feff}')
        .trim_end_matches(['\r', '\n']);
    let trimmed = raw.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    let mut parts = trimmed.splitn(2, ' ');
    let level: u8 = parts.next()?.parse().ok()?;
    let rest = parts.next()?.trim_start();
    let (xref, rest) = if let Some(after) = rest.strip_prefix('@') {
        let end = after.find('@')?;
        (Some(&after[..end]), after[end + 1..].trim_start())
    } else {
        (None, rest)
    };
    let mut tv = rest.splitn(2, ' ');
    let tag = tv.next()?;
    if tag.is_empty() {
        return None;
    }
    let value = tv.next().map(str::trim).filter(|v| !v.is_empty());
    Some(Line {
        level,
        xref,
        tag,
        value,
    })
}

/// Turn a GEDCOM NAME value like `John /Smith/` into a display name `John Smith`.
fn clean_name(value: &str) -> String {
    value
        .replace('/', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Copy, PartialEq)]
enum Event {
    None,
    Birth,
    Death,
    Other(usize),
    Fact(usize),
}

/// GEDCOM individual-attribute tags recognized as Echelon facts on import,
/// mapped to a readable kind label. Export always uses the generic FACT tag
/// (see `write_with_data`) so an arbitrary free-text kind round-trips
/// exactly; this table only helps when reading a third-party file.
const KNOWN_FACT_TAGS: [(&str, &str); 13] = [
    ("OCCU", "Occupation"),
    ("RELI", "Religion"),
    ("EDUC", "Education"),
    ("NATI", "Nationality"),
    ("RESI", "Residence"),
    ("TITL", "Title"),
    ("CAST", "Caste"),
    ("DSCR", "Description"),
    ("IDNO", "ID number"),
    ("NCHI", "Number of children"),
    ("NMR", "Number of marriages"),
    ("PROP", "Property"),
    ("SSN", "Social security number"),
];

/// Collects every top-level NOTE or SNOTE record (GEDCOM 5.5.1 allows a
/// shared, pointer-referenced NOTE record; GEDCOM 7.0 renames that record
/// SNOTE and makes it the only form a shared note takes) into an
/// xref-to-text map, joining CONC/CONT continuation lines the way GEDCOM
/// expects. A separate pass is needed because a record earlier in the file
/// can point at a NOTE/SNOTE record defined later on.
fn collect_shared_notes(text: &str) -> std::collections::HashMap<String, String> {
    let mut notes = std::collections::HashMap::new();
    let mut current: Option<(String, String)> = None;
    for raw in text.lines() {
        let Some(line) = parse_line(raw) else {
            continue;
        };
        if line.level == 0 {
            if let Some((xref, text)) = current.take() {
                notes.insert(xref, text);
            }
            if (line.tag == "NOTE" || line.tag == "SNOTE")
                && let Some(xref) = line.xref
            {
                current = Some((xref.to_owned(), line.value.unwrap_or_default().to_owned()));
            }
            continue;
        }
        let Some((_, text)) = current.as_mut() else {
            continue;
        };
        match (line.level, line.tag) {
            (1, "CONT") => {
                text.push('\n');
                text.push_str(line.value.unwrap_or_default());
            }
            (1, "CONC") => text.push_str(line.value.unwrap_or_default()),
            _ => {}
        }
    }
    if let Some((xref, text)) = current.take() {
        notes.insert(xref, text);
    }
    notes
}

/// Resolves a NOTE value that may be a lone `@xref@` pointer into a shared
/// NOTE/SNOTE record collected by `collect_shared_notes`. Falls back to the
/// raw value (inline text, the common case) when it isn't such a pointer, or
/// when the pointer doesn't resolve, so a reference to a malformed or
/// missing shared note never silently loses text.
fn resolve_note_value(
    value: Option<&str>,
    shared_notes: &std::collections::HashMap<String, String>,
) -> Option<String> {
    let value = value?;
    let trimmed = value.trim();
    if trimmed.len() > 2 && trimmed.starts_with('@') && trimmed.ends_with('@') {
        let inner = &trimmed[1..trimmed.len() - 1];
        if !inner.is_empty()
            && !inner.contains('@')
            && let Some(text) = shared_notes.get(inner)
        {
            return Some(text.clone());
        }
    }
    Some(value.to_owned())
}

/// Parse GEDCOM text into a tree of people and links.
pub fn parse(text: &str) -> Result<GedcomTree, GedcomError> {
    let shared_notes = collect_shared_notes(text);
    let mut people: Vec<GedcomPerson> = Vec::new();
    let mut links: Vec<(String, String)> = Vec::new();
    let mut marriages = Vec::new();
    let mut events: Vec<GedcomEvent> = Vec::new();
    let mut facts: Vec<GedcomFact> = Vec::new();
    let mut marriage_date = None;
    let mut marriage_place = None;
    let mut marriage_source = None;
    let mut marriage_type = None;
    let mut in_marriage = false;
    let mut in_family = false;

    // Current record state.
    let mut cur_person: Option<usize> = None;
    let mut event = Event::None;
    // Current family: parents and children accumulated until the record ends.
    let mut fam_parents: Vec<String> = Vec::new();
    let mut fam_children: Vec<String> = Vec::new();
    // Parents of each FAM, by xref, so a child's FAMC/PEDI can later be
    // turned into (parent_xref, child_xref, type) relationship entries.
    let mut fam_parents_by_xref: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut cur_fam_xref: Option<String> = None;
    // The FAMC this person's next PEDI (if any) belongs to.
    let mut current_famc: Option<String> = None;
    let mut famc_pedi: Vec<(String, String, String)> = Vec::new();

    let flush_family = |parents: &mut Vec<String>,
                        children: &mut Vec<String>,
                        links: &mut Vec<(String, String)>,
                        marriages: &mut Vec<GedcomMarriage>,
                        date: &mut Option<String>,
                        place: &mut Option<String>,
                        source: &mut Option<String>,
                        partnership_type: &mut Option<String>| {
        if parents.len() == 2 && parents[0] != parents[1] {
            marriages.push(GedcomMarriage {
                first: parents[0].clone(),
                second: parents[1].clone(),
                date: date.take(),
                place: place.take(),
                source: source.take(),
                partnership_type: partnership_type.take(),
            });
        }
        *date = None;
        *place = None;
        *source = None;
        *partnership_type = None;
        for parent in parents.iter() {
            for child in children.iter() {
                links.push((parent.clone(), child.clone()));
            }
        }
        parents.clear();
        children.clear();
    };

    for raw in text.lines() {
        let Some(line) = parse_line(raw) else {
            continue;
        };

        if line.level == 0 {
            // A new top-level record ends the previous person/family.
            flush_family(
                &mut fam_parents,
                &mut fam_children,
                &mut links,
                &mut marriages,
                &mut marriage_date,
                &mut marriage_place,
                &mut marriage_source,
                &mut marriage_type,
            );
            in_family = line.tag == "FAM";
            in_marriage = false;
            cur_person = None;
            event = Event::None;
            current_famc = None;
            cur_fam_xref = if line.tag == "FAM" {
                line.xref.map(str::to_owned)
            } else {
                None
            };
            match line.tag {
                "INDI" => {
                    if let Some(xref) = line.xref {
                        people.push(GedcomPerson {
                            xref: xref.to_owned(),
                            ..Default::default()
                        });
                        cur_person = Some(people.len() - 1);
                    }
                }
                "FAM" => { /* parents/children arrive on level-1 lines */ }
                _ => {}
            }
            continue;
        }

        if let Some(index) = cur_person {
            let person = &mut people[index];
            if line.level == 1 && line.tag != "FAMC" {
                current_famc = None;
            }
            match (line.level, line.tag) {
                (1, "NAME") => {
                    event = Event::None;
                    if let Some(value) = line.value {
                        let name = clean_name(value);
                        if !name.is_empty() {
                            if person.name.is_empty() {
                                person.name = name;
                            } else if !person.aliases.contains(&name) {
                                person.aliases.push(name);
                            }
                        }
                    }
                }
                (1, "SEX") => {
                    event = Event::None;
                    person.sex = line.value.map(|v| v.trim().to_owned());
                }
                (1, "BIRT") => event = Event::Birth,
                (1, "DEAT") => event = Event::Death,
                (1, "FAMC") => {
                    event = Event::None;
                    current_famc = line
                        .xref
                        .map(str::to_owned)
                        .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()));
                }
                (1, "NOTE") => {
                    event = Event::None;
                    if let Some(value) = resolve_note_value(line.value, &shared_notes)
                        .as_deref()
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                    {
                        person.notes = Some(match person.notes.take() {
                            Some(existing) => format!("{existing}\n\n{value}"),
                            None => value.to_owned(),
                        });
                    }
                }
                (1, "FAMS" | "CHAN" | "RFN" | "RIN" | "SOUR") => event = Event::None,
                (1, "FACT") => {
                    facts.push(GedcomFact {
                        person: person.xref.clone(),
                        kind: "Fact".to_owned(),
                        value: line.value.map(str::to_owned),
                        ..Default::default()
                    });
                    event = Event::Fact(facts.len() - 1);
                }
                (1, tag) if KNOWN_FACT_TAGS.iter().any(|(known, _)| *known == tag) => {
                    let kind = KNOWN_FACT_TAGS
                        .iter()
                        .find(|(known, _)| *known == tag)
                        .map(|(_, label)| *label)
                        .unwrap_or("Fact");
                    facts.push(GedcomFact {
                        person: person.xref.clone(),
                        kind: kind.to_owned(),
                        value: line.value.map(str::to_owned),
                        ..Default::default()
                    });
                    event = Event::Fact(facts.len() - 1);
                }
                (1, tag) => {
                    let kind = if tag == "EVEN" { "Event" } else { tag };
                    events.push(GedcomEvent {
                        person: person.xref.clone(),
                        kind: kind.to_owned(),
                        ..Default::default()
                    });
                    event = Event::Other(events.len() - 1);
                }
                (2, "DATE") => match event {
                    Event::Birth => person.birth_date = line.value.map(str::to_owned),
                    Event::Death => person.death_date = line.value.map(str::to_owned),
                    Event::Other(index) => events[index].date = line.value.map(str::to_owned),
                    Event::Fact(index) => facts[index].date = line.value.map(str::to_owned),
                    Event::None => {}
                },
                (2, "PLAC") => match event {
                    Event::Birth => person.birth_place = line.value.map(str::to_owned),
                    Event::Death => person.death_place = line.value.map(str::to_owned),
                    Event::Other(index) => events[index].place = line.value.map(str::to_owned),
                    Event::Fact(index) => facts[index].place = line.value.map(str::to_owned),
                    Event::None => {}
                },
                (2, "TYPE") => match event {
                    Event::Other(index) => {
                        events[index].kind = line.value.unwrap_or("Event").to_owned();
                    }
                    Event::Fact(index) => {
                        facts[index].kind = line.value.unwrap_or("Fact").to_owned();
                    }
                    _ => {}
                },
                (2, "NOTE") => {
                    if let Event::Fact(index) = event {
                        facts[index].note = resolve_note_value(line.value, &shared_notes);
                    }
                }
                (2, "_STATUS") => {
                    if let Event::Fact(index) = event {
                        facts[index].status = line.value.map(str::to_owned);
                    }
                }
                (2, "SOUR") => {
                    match event {
                        Event::Other(index) => {
                            events[index].source = line.xref.map(str::to_owned).or_else(|| {
                                line.value.map(|value| value.trim_matches('@').to_owned())
                            });
                        }
                        Event::Fact(index) => {
                            if let Some(xref) = line.xref.map(str::to_owned).or_else(|| {
                                line.value.map(|value| value.trim_matches('@').to_owned())
                            }) {
                                facts[index].sources.push((xref, None));
                            }
                        }
                        _ => {}
                    }
                }
                (3, "PAGE") => {
                    if let Event::Fact(index) = event {
                        if let Some(last) = facts[index].sources.last_mut() {
                            last.1 = line.value.map(str::to_owned);
                        }
                    }
                }
                (3, "_LOCALITY") => {
                    if let Event::Fact(index) = event {
                        facts[index].locality = line.value.map(str::to_owned);
                    }
                }
                (3, "_REGION") => {
                    if let Event::Fact(index) = event {
                        facts[index].region = line.value.map(str::to_owned);
                    }
                }
                (3, "_COUNTRY") => {
                    if let Event::Fact(index) = event {
                        facts[index].country = line.value.map(str::to_owned);
                    }
                }
                (4, "LATI") => {
                    if let Event::Fact(index) = event {
                        facts[index].latitude = line
                            .value
                            .and_then(|v| v.trim_start_matches(['N', 'S']).parse().ok());
                    }
                }
                (4, "LONG") => {
                    if let Event::Fact(index) = event {
                        facts[index].longitude = line
                            .value
                            .and_then(|v| v.trim_start_matches(['E', 'W']).parse().ok());
                    }
                }
                (2, "ASSO") => {
                    if let Event::Other(index) = event {
                        events[index].partner = line
                            .xref
                            .map(str::to_owned)
                            .or_else(|| line.value.map(|value| value.trim_matches('@').to_owned()));
                    }
                }
                (2, "PEDI") => {
                    if let (Some(fam_xref), Some(pedi)) = (&current_famc, line.value) {
                        famc_pedi.push((person.xref.clone(), fam_xref.clone(), pedi.to_owned()));
                    }
                }
                _ => {}
            }
        } else if in_family {
            if line.level == 1 {
                in_marriage = line.tag == "MARR";
            }
            if in_marriage && line.level == 2 {
                match line.tag {
                    "DATE" => marriage_date = line.value.map(str::to_owned),
                    "PLAC" => marriage_place = line.value.map(str::to_owned),
                    "SOUR" => {
                        marriage_source = line
                            .xref
                            .map(str::to_owned)
                            .or_else(|| line.value.map(|value| value.trim_matches('@').to_owned()))
                    }
                    "TYPE" => marriage_type = line.value.map(str::to_owned),
                    _ => {}
                }
            }
            if line.level != 1 {
                continue;
            }
            match line.tag {
                "HUSB" | "WIFE" => {
                    if let Some(xref) = line.xref.or(line.value.map(|v| v.trim_matches('@'))) {
                        fam_parents.push(xref.to_owned());
                        if let Some(fam_xref) = &cur_fam_xref {
                            fam_parents_by_xref
                                .entry(fam_xref.clone())
                                .or_default()
                                .push(xref.to_owned());
                        }
                    }
                }
                "CHIL" => {
                    if let Some(xref) = line.xref.or(line.value.map(|v| v.trim_matches('@'))) {
                        fam_children.push(xref.to_owned());
                    }
                }
                _ => {}
            }
        }
    }
    flush_family(
        &mut fam_parents,
        &mut fam_children,
        &mut links,
        &mut marriages,
        &mut marriage_date,
        &mut marriage_place,
        &mut marriage_source,
        &mut marriage_type,
    );

    if people.is_empty() {
        return Err(GedcomError::NoPeople);
    }
    let mut sources: Vec<GedcomSource> = Vec::new();
    let mut repositories: Vec<GedcomRepository> = Vec::new();
    let mut collections: Vec<GedcomCollection> = Vec::new();
    let mut media: Vec<GedcomMedia> = Vec::new();
    let mut source_index = None;
    let mut repository_index = None;
    let mut collection_index = None;
    let mut media_index = None;
    let mut current_person_xref: Option<String> = None;
    for raw in text.lines() {
        let Some(line) = parse_line(raw) else {
            continue;
        };
        if line.level == 0 {
            current_person_xref = if line.tag == "INDI" {
                line.xref.map(str::to_owned)
            } else {
                None
            };
            repository_index = if line.tag == "REPO" {
                line.xref.map(|xref| {
                    repositories.push(GedcomRepository {
                        xref: xref.to_owned(),
                        ..Default::default()
                    });
                    repositories.len() - 1
                })
            } else {
                None
            };
            collection_index = if line.tag == "_COLL" {
                line.xref.map(|xref| {
                    collections.push(GedcomCollection {
                        xref: xref.to_owned(),
                        ..Default::default()
                    });
                    collections.len() - 1
                })
            } else {
                None
            };
            media_index = if line.tag == "OBJE" {
                line.xref.map(|xref| {
                    if let Some(index) = media.iter().position(|item| item.xref == xref) {
                        index
                    } else {
                        media.push(GedcomMedia {
                            xref: xref.to_owned(),
                            ..Default::default()
                        });
                        media.len() - 1
                    }
                })
            } else {
                None
            };
            source_index = if line.tag == "SOUR" {
                line.xref.map(|xref| {
                    sources.push(GedcomSource {
                        xref: xref.to_owned(),
                        ..Default::default()
                    });
                    sources.len() - 1
                })
            } else {
                None
            };
        } else if let Some(index) = source_index {
            match (line.level, line.tag) {
                (1, "TITL") => sources[index].title = line.value.unwrap_or_default().to_owned(),
                (1, "TEXT") => sources[index].detail = line.value.map(str::to_owned),
                (1, "AUTH") => sources[index].creator = line.value.map(str::to_owned),
                (1, "PUBL") => sources[index].publication = line.value.map(str::to_owned),
                (1, "_TYPE") => sources[index].source_type = line.value.map(str::to_owned),
                (1, "_REPOSITORY") => sources[index].repository = line.value.map(str::to_owned),
                (1, "_DATE") => sources[index].source_date = line.value.map(str::to_owned),
                (1, "_TRANS") => sources[index].transcription = line.value.map(str::to_owned),
                (1, "_NOTES") => sources[index].research_notes = line.value.map(str::to_owned),
                (1, "_QUALITY") => sources[index].quality = line.value.map(str::to_owned),
                (1, "REPO") => {
                    sources[index].repository_xref = line
                        .xref
                        .map(str::to_owned)
                        .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()))
                }
                (2, "CALN") => sources[index].collection_name = line.value.map(str::to_owned),
                (3, "_DESC") => {
                    sources[index].collection_description = line.value.map(str::to_owned)
                }
                (3, "_COLLECTION") => {
                    sources[index].collection_xref = line
                        .xref
                        .map(str::to_owned)
                        .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()))
                }
                (1, "NOTE") if sources[index].detail.is_none() => {
                    sources[index].detail = resolve_note_value(line.value, &shared_notes)
                }
                _ => {}
            }
        } else if let Some(index) = repository_index {
            match (line.level, line.tag) {
                (1, "NAME") => repositories[index].name = line.value.unwrap_or_default().to_owned(),
                (1, "WWW") => repositories[index].url = line.value.map(str::to_owned),
                (1, "PHON") => repositories[index].contact = line.value.map(str::to_owned),
                (1, "NOTE") => {
                    repositories[index].notes = resolve_note_value(line.value, &shared_notes)
                }
                (1, "ADDR") | (2, "CONT") => {
                    let value = line.value.unwrap_or_default();
                    repositories[index].address = Some(match repositories[index].address.take() {
                        Some(old) => format!("{old}\n{value}"),
                        None => value.to_owned(),
                    });
                }
                _ => {}
            }
        } else if let Some(index) = collection_index {
            match (line.level, line.tag) {
                (1, "NAME") => collections[index].name = line.value.unwrap_or_default().to_owned(),
                (1, "_DESC") => collections[index].description = line.value.map(str::to_owned),
                (1, "REPO") => {
                    collections[index].repository_xref = line
                        .xref
                        .map(str::to_owned)
                        .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()))
                }
                _ => {}
            }
        } else if line.level == 1 && line.tag == "OBJE" {
            let xref = line
                .xref
                .map(str::to_owned)
                .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()));
            if let (Some(person), Some(xref)) = (current_person_xref.as_deref(), xref) {
                if let Some(item) = media.iter_mut().find(|item| item.xref == xref) {
                    if !item.people.iter().any(|existing| existing == person) {
                        item.people.push(person.to_owned());
                    }
                } else {
                    let mut item = GedcomMedia {
                        xref,
                        ..Default::default()
                    };
                    item.people.push(person.to_owned());
                    media.push(item);
                }
            }
        } else if let Some(index) = media_index {
            match (line.level, line.tag) {
                (1, "FILE") => media[index].path = line.value.unwrap_or_default().to_owned(),
                (1, "TITL") => media[index].caption = line.value.map(str::to_owned),
                (2, "FORM") if media[index].kind.is_none() => {
                    media[index].kind = line.value.map(str::to_owned)
                }
                (1, "_KIND") => media[index].kind = line.value.map(str::to_owned),
                (1, "_DATE") => media[index].date = line.value.map(str::to_owned),
                (1, "_PLAC") => media[index].place = line.value.map(str::to_owned),
                (1, "_SOUR") => {
                    media[index].source_xref = line
                        .xref
                        .map(str::to_owned)
                        .or_else(|| line.value.map(|v| v.trim_matches('@').to_owned()))
                }
                (1, "_NOTE") | (1, "NOTE") => {
                    media[index].notes = resolve_note_value(line.value, &shared_notes)
                }
                _ => {}
            }
        }
    }

    let mut relationship_types = Vec::new();
    for (child_xref, fam_xref, pedi) in &famc_pedi {
        if let Some(parents) = fam_parents_by_xref.get(fam_xref) {
            for parent_xref in parents {
                relationship_types.push((parent_xref.clone(), child_xref.clone(), pedi.clone()));
            }
        }
    }

    Ok(GedcomTree {
        people,
        links,
        relationship_types,
        marriages,
        events,
        sources,
        repositories,
        collections,
        media,
        facts,
        opaque_records: opaque_records(text),
    })
}

fn opaque_records(text: &str) -> Vec<String> {
    const SUPPORTED: [&str; 10] = [
        "HEAD", "INDI", "FAM", "SOUR", "REPO", "OBJE", "_COLL", "NOTE", "SNOTE", "TRLR",
    ];
    let mut records = Vec::new();
    let mut current = Vec::<String>::new();
    let mut supported = true;
    for raw in text.lines() {
        let Some(line) = parse_line(raw) else {
            continue;
        };
        if line.level == 0 {
            if !current.is_empty() && !supported {
                records.push(current.join("\n"));
            }
            current.clear();
            supported = SUPPORTED.contains(&line.tag);
        }
        current.push(raw.trim_end_matches('\r').to_owned());
    }
    if !current.is_empty() && !supported {
        records.push(current.join("\n"));
    }
    records
}

/// Format a display name back into a GEDCOM NAME value, wrapping the last
/// whitespace-separated token in surname slashes (`John Smith` -> `John /Smith/`).
/// Single-token names are emitted as-is.
fn gedcom_name(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} /{}/", rest.join(" "), last),
        _ => name.trim().to_owned(),
    }
}

/// Flatten free text to a single GEDCOM line value: this writer has no
/// CONC/CONT line-continuation support, so an embedded newline would
/// otherwise split into extra, un-leveled lines and corrupt the file.
fn gedcom_text_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Map a stored sex value to a GEDCOM SEX tag value. Recognizes M/F (and
/// Male/Female); anything else is passed through trimmed so it round-trips.
fn gedcom_sex(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with('m') {
        Some("M".to_owned())
    } else if lower.starts_with('f') {
        Some("F".to_owned())
    } else {
        Some(trimmed.to_owned())
    }
}

/// Matches a GEDCOM MARR TYPE (or an imported partnership type) against
/// Echelon's fixed set, case-insensitively; anything unrecognized becomes
/// "Unknown" rather than silently dropping the marriage. The plain
/// "Marriage" case is never written as a TYPE value in the first place.
pub fn normalize_partnership_type(value: &str) -> &'static str {
    let lower = value.trim().to_lowercase();
    match lower.as_str() {
        "marriage" => "Marriage",
        "civil union" => "Civil union",
        "religious union" => "Religious union",
        "informal" => "Informal",
        _ => "Unknown",
    }
}

/// Matches a GEDCOM FAMC PEDI value (or an imported relationship type)
/// against Echelon's fixed set, case-insensitively; anything unrecognized
/// becomes "Other" rather than silently dropping the link. GEDCOM 5.5.1's
/// controlled PEDI vocabulary (birth/adopted/foster/sealing) covers three of
/// our six types; the rest are written as non-standard PEDI text so our own
/// reader still recovers them exactly.
pub fn normalize_relationship_type(value: &str) -> &'static str {
    let lower = value.trim().to_lowercase();
    match lower.as_str() {
        "birth" => "Biological",
        "adopted" => "Adoptive",
        "step" => "Step",
        "foster" => "Foster",
        "guardian" => "Guardian",
        _ => "Other",
    }
}

/// Matches a GEDCOM `_STATUS` value (or an imported fact status) against
/// Echelon's fixed set, case-insensitively; anything unrecognized or missing
/// becomes "Working" rather than silently dropping the fact.
pub fn normalize_fact_status(value: &str) -> &'static str {
    let lower = value.trim().to_lowercase();
    match lower.as_str() {
        "supported" => "Supported",
        "disputed" => "Disputed",
        "rejected" => "Rejected",
        _ => "Working",
    }
}

/// The PEDI value to write for a relationship type; `None` for the default
/// Biological case, which GEDCOM readers already assume absent a PEDI tag.
fn gedcom_pedi(relationship_type: &str) -> Option<&'static str> {
    match relationship_type {
        "Adoptive" => Some("adopted"),
        "Step" => Some("step"),
        "Foster" => Some("foster"),
        "Guardian" => Some("guardian"),
        "Other" => Some("other"),
        _ => None,
    }
}

/// Child ids whose parents disagree on their relationship type, e.g. a
/// biological mother and an adoptive father recorded differently for the
/// same child. GEDCOM's FAMC carries one PEDI value per child-family link,
/// so this split cannot be written; callers should check this before
/// exporting and stop rather than have `write_with_data` silently pick one.
pub fn mixed_relationship_types(
    links: &[(String, String)],
    relationship_types: &[(String, String, String)],
) -> Vec<String> {
    let lookup: std::collections::HashMap<(&str, &str), &str> = relationship_types
        .iter()
        .map(|(parent, child, kind)| ((parent.as_str(), child.as_str()), kind.as_str()))
        .collect();
    let mut types_by_child: std::collections::HashMap<&str, Vec<&str>> =
        std::collections::HashMap::new();
    for (parent, child) in links {
        let kind = lookup
            .get(&(parent.as_str(), child.as_str()))
            .copied()
            .unwrap_or("Biological");
        types_by_child.entry(child.as_str()).or_default().push(kind);
    }
    types_by_child
        .into_iter()
        .filter(|(_, kinds)| kinds.iter().any(|kind| *kind != kinds[0]))
        .map(|(child, _)| child.to_owned())
        .collect()
}

/// Serialize people and parent/child links into a GEDCOM 5.5.1 document.
///
/// Person ids (`I1`, `I2`, …) are reused verbatim as INDI cross-references.
/// Families are synthesized by grouping each child under the exact set of its
/// parents; within a family, a male parent becomes HUSB and a female WIFE, with
/// unknown-sex parents filling whichever slot is free. FAMC/FAMS pointers are
/// emitted so external tools link individuals to their families. Use
/// `write_with_marriages` to also include explicitly recorded spouse relationships.
pub fn write(people: &[crate::Person], links: &[(String, String)]) -> String {
    write_with_marriages(people, links, &[])
}

/// Include explicitly recorded marriages, including couples without children.
pub fn write_with_marriages(
    people: &[crate::Person],
    links: &[(String, String)],
    marriages: &[crate::Event],
) -> String {
    write_with_data(people, links, marriages, &[], &[], &[], &[])
}

/// Serialize people, relationships, life events, source citations, and facts.
///
/// `relationship_types` is `(parent_id, child_id, type)`; a pair not listed
/// is written as the default Biological (no PEDI tag). When a child has more
/// than one recorded type across its parents in the same family, GEDCOM's
/// one-PEDI-per-FAMC model cannot represent that split; callers should check
/// for this before calling (see `mixed_relationship_types`) and stop export
/// instead of silently picking one.
///
/// Every fact is written as a generic `FACT` tag with a `TYPE` subordinate
/// (rather than a matching standard attribute tag like `OCCU`) so its
/// free-text kind always round-trips exactly; `parse` still recognizes the
/// standard tags on import for interop with other programs' files.
pub fn write_with_data(
    people: &[crate::Person],
    links: &[(String, String)],
    marriages: &[crate::Event],
    events: &[crate::Event],
    sources: &[crate::Source],
    relationship_types: &[(String, String, String)],
    facts: &[crate::Fact],
) -> String {
    write_with_repository_data(
        people,
        links,
        marriages,
        events,
        sources,
        &[],
        &[],
        &[],
        relationship_types,
        facts,
        &[],
    )
}

pub fn write_with_repository_data(
    people: &[crate::Person],
    links: &[(String, String)],
    marriages: &[crate::Event],
    events: &[crate::Event],
    sources: &[crate::Source],
    repositories: &[crate::Repository],
    collections: &[crate::Collection],
    media: &[crate::Media],
    relationship_types: &[(String, String, String)],
    facts: &[crate::Fact],
    opaque_records: &[String],
) -> String {
    write_with_options(
        people,
        links,
        marriages,
        events,
        sources,
        repositories,
        collections,
        media,
        relationship_types,
        facts,
        opaque_records,
        &GedcomExportOptions {
            include_private_notes: true,
            include_opaque_records: true,
            ..GedcomExportOptions::default()
        },
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GedcomExportOptions {
    /// Treat people without a recorded death date as living and omit them.
    pub exclude_people_without_death_date: bool,
    /// Include person/fact notes, source transcription and research notes,
    /// repository notes, and media notes.
    pub include_private_notes: bool,
    /// Include unsupported records whose contents cannot be inspected.
    pub include_opaque_records: bool,
}

pub fn write_with_options(
    people: &[crate::Person],
    links: &[(String, String)],
    marriages: &[crate::Event],
    events: &[crate::Event],
    sources: &[crate::Source],
    repositories: &[crate::Repository],
    collections: &[crate::Collection],
    media: &[crate::Media],
    relationship_types: &[(String, String, String)],
    facts: &[crate::Fact],
    opaque_records: &[String],
    options: &GedcomExportOptions,
) -> String {
    use std::collections::BTreeMap;

    let retained_people: std::collections::HashSet<&str> = people
        .iter()
        .filter(|person| {
            !options.exclude_people_without_death_date
                || person
                    .death_date
                    .as_deref()
                    .is_some_and(|date| !date.trim().is_empty())
        })
        .map(|person| person.id.as_str())
        .collect();
    let filtered_people: Vec<_> = people
        .iter()
        .filter(|person| retained_people.contains(person.id.as_str()))
        .cloned()
        .collect();
    let filtered_links: Vec<_> = links
        .iter()
        .filter(|(parent, child)| {
            retained_people.contains(parent.as_str()) && retained_people.contains(child.as_str())
        })
        .cloned()
        .collect();
    let filtered_events: Vec<_> = events
        .iter()
        .filter(|event| {
            retained_people.contains(event.person.as_str())
                && event
                    .partner
                    .as_deref()
                    .is_none_or(|id| retained_people.contains(id))
        })
        .cloned()
        .collect();
    let filtered_marriages: Vec<_> = marriages
        .iter()
        .filter(|event| {
            retained_people.contains(event.person.as_str())
                && event
                    .partner
                    .as_deref()
                    .is_none_or(|id| retained_people.contains(id))
        })
        .cloned()
        .collect();
    let filtered_facts: Vec<_> = facts
        .iter()
        .filter(|fact| retained_people.contains(fact.person.as_str()))
        .cloned()
        .collect();
    let filtered_media: Vec<_> = media
        .iter()
        .filter(|item| {
            !options.exclude_people_without_death_date
                || item
                    .people
                    .iter()
                    .all(|id| retained_people.contains(id.as_str()))
        })
        .cloned()
        .collect();
    let filtered_sources: Vec<_> = if options.exclude_people_without_death_date {
        let mut ids = std::collections::HashSet::new();
        for event in filtered_events.iter().chain(filtered_marriages.iter()) {
            if let Some(id) = &event.source {
                ids.insert(id.as_str());
            }
        }
        for fact in &filtered_facts {
            for citation in &fact.citations {
                ids.insert(citation.source.as_str());
            }
        }
        for item in &filtered_media {
            if let Some(id) = &item.source_id {
                ids.insert(id.as_str());
            }
        }
        sources
            .iter()
            .filter(|source| ids.contains(source.id.as_str()))
            .cloned()
            .collect()
    } else {
        sources.to_vec()
    };
    let filtered_repositories: Vec<_> = if options.exclude_people_without_death_date {
        repositories
            .iter()
            .filter(|repo| {
                filtered_sources
                    .iter()
                    .any(|source| source.repository_id.as_deref() == Some(repo.id.as_str()))
            })
            .cloned()
            .collect()
    } else {
        repositories.to_vec()
    };
    let filtered_collections: Vec<_> = if options.exclude_people_without_death_date {
        collections
            .iter()
            .filter(|collection| {
                filtered_sources
                    .iter()
                    .any(|source| source.collection_id.as_deref() == Some(collection.id.as_str()))
            })
            .cloned()
            .collect()
    } else {
        collections.to_vec()
    };
    let filtered_relationship_types: Vec<_> = relationship_types
        .iter()
        .filter(|(parent, child, _)| {
            retained_people.contains(parent.as_str()) && retained_people.contains(child.as_str())
        })
        .cloned()
        .collect();
    let people = filtered_people.as_slice();
    let links = filtered_links.as_slice();
    let marriages = filtered_marriages.as_slice();
    let events = filtered_events.as_slice();
    let facts = filtered_facts.as_slice();
    let media = filtered_media.as_slice();
    let sources = filtered_sources.as_slice();
    let repositories = filtered_repositories.as_slice();
    let collections = filtered_collections.as_slice();
    let relationship_types = filtered_relationship_types.as_slice();
    let opaque_records: &[String] = if options.include_opaque_records {
        opaque_records
    } else {
        &[]
    };

    let sex_of: std::collections::HashMap<&str, &str> = people
        .iter()
        .filter_map(|p| p.sex.as_deref().map(|s| (p.id.as_str(), s)))
        .collect();
    let valid_ids: std::collections::HashSet<&str> = people.iter().map(|p| p.id.as_str()).collect();
    let valid_sources: std::collections::HashSet<&str> =
        sources.iter().map(|s| s.id.as_str()).collect();
    let relationship_type_of: std::collections::HashMap<(&str, &str), &str> = relationship_types
        .iter()
        .map(|(parent, child, kind)| ((parent.as_str(), child.as_str()), kind.as_str()))
        .collect();

    // Group children by their sorted set of parents.
    let mut parents_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (parent, child) in links {
        if valid_ids.contains(parent.as_str()) && valid_ids.contains(child.as_str()) {
            parents_of
                .entry(child.as_str())
                .or_default()
                .push(parent.as_str());
        }
    }
    let mut families: BTreeMap<Vec<&str>, Vec<&str>> = BTreeMap::new();
    for (child, parents) in &parents_of {
        let mut key = parents.clone();
        key.sort_unstable();
        key.dedup();
        families.entry(key).or_default().push(child);
    }

    let mut marriage_of: BTreeMap<Vec<&str>, &crate::Event> = BTreeMap::new();
    for marriage in marriages {
        let Some(partner) = marriage.partner.as_deref() else {
            continue;
        };
        if !valid_ids.contains(marriage.person.as_str())
            || !valid_ids.contains(partner)
            || partner == marriage.person
        {
            continue;
        }
        let mut key = vec![marriage.person.as_str(), partner];
        key.sort_unstable();
        families.entry(key.clone()).or_default();
        marriage_of.entry(key).or_insert(marriage);
    }

    // Assign stable family ids and record each person's FAMS/FAMC memberships.
    let mut fam_list: Vec<(String, Vec<&str>, Vec<&str>)> = Vec::new();
    let mut fams: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut famc: BTreeMap<&str, String> = BTreeMap::new();
    // The relationship type to write as this child's FAMC PEDI, resolved
    // once all of a child's parents in this family agree; `None` means the
    // default Biological (no PEDI tag written).
    let mut famc_pedi: BTreeMap<&str, Option<&str>> = BTreeMap::new();
    for (index, (parents, children)) in families.iter().enumerate() {
        let fam_id = format!("F{}", index + 1);
        for parent in parents {
            fams.entry(parent).or_default().push(fam_id.clone());
        }
        for child in children {
            // A child keeps the first family it appears in (one FAMC in 5.5.1).
            famc.entry(child).or_insert_with(|| fam_id.clone());
            famc_pedi.entry(child).or_insert_with(|| {
                let mut types = parents.iter().map(|parent| {
                    relationship_type_of
                        .get(&(*parent, *child))
                        .copied()
                        .unwrap_or("Biological")
                });
                let first = types.next().unwrap_or("Biological");
                if types.all(|kind| kind == first) {
                    gedcom_pedi(first)
                } else {
                    None
                }
            });
        }
        fam_list.push((fam_id, parents.clone(), children.clone()));
    }

    let mut out = String::new();
    out.push_str("0 HEAD\n");
    out.push_str("1 SOUR Echelon\n");
    out.push_str("1 GEDC\n2 VERS 5.5.1\n2 FORM LINEAGE-LINKED\n");
    out.push_str("1 CHAR UTF-8\n");

    for person in people {
        let id = person.id.as_str();
        out.push_str(&format!("0 @{id}@ INDI\n"));
        out.push_str(&format!("1 NAME {}\n", gedcom_name(&person.name)));
        for alias in &person.aliases {
            let alias = alias.trim();
            if !alias.is_empty() {
                out.push_str(&format!("1 NAME {}\n", gedcom_name(alias)));
            }
        }
        if let Some(sex) = person.sex.as_deref().and_then(gedcom_sex) {
            out.push_str(&format!("1 SEX {sex}\n"));
        }
        write_event(&mut out, "BIRT", &person.birth_date, &person.birth_place);
        write_event(&mut out, "DEAT", &person.death_date, &person.death_place);
        for event in events
            .iter()
            .filter(|event| event.person == id && !is_marriage(event))
        {
            let kind = event.kind.trim();
            if kind.is_empty() {
                continue;
            }
            let tag = if kind.len() <= 4 && kind.bytes().all(|b| b.is_ascii_alphanumeric()) {
                kind.to_ascii_uppercase()
            } else {
                "EVEN".to_owned()
            };
            out.push_str(&format!(
                "1 {tag}{}\n",
                if event.date.is_none() && event.place.is_none() && tag != "EVEN" {
                    " Y"
                } else {
                    ""
                }
            ));
            if let Some(date) = event
                .date
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                out.push_str(&format!("2 DATE {date}\n"));
            }
            if let Some(place) = event
                .place
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                out.push_str(&format!("2 PLAC {place}\n"));
            }
            if tag == "EVEN" {
                out.push_str(&format!("2 TYPE {}\n", kind));
            }
            if let Some(partner) = event
                .partner
                .as_deref()
                .filter(|partner| valid_ids.contains(partner))
            {
                out.push_str(&format!("2 ASSO @{partner}@\n"));
            }
            if let Some(source) = event
                .source
                .as_deref()
                .filter(|source| valid_sources.contains(source))
            {
                out.push_str(&format!("2 SOUR @{source}@\n"));
            }
        }
        for fact in facts.iter().filter(|fact| fact.person == id) {
            let kind = fact.kind.trim();
            if kind.is_empty() {
                continue;
            }
            out.push_str(&format!(
                "1 FACT{}\n",
                fact.value
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(|value| format!(" {value}"))
                    .unwrap_or_default()
            ));
            out.push_str(&format!("2 TYPE {kind}\n"));
            if let Some(date) = fact
                .date
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                out.push_str(&format!("2 DATE {date}\n"));
            }
            let place = fact
                .place
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty());
            let structured_place = fact.structured_place.as_ref();
            if place.is_some() || structured_place.is_some() {
                match place {
                    Some(place) => out.push_str(&format!("2 PLAC {place}\n")),
                    None => out.push_str("2 PLAC\n"),
                }
                if let Some(structured) = structured_place {
                    if structured.latitude.is_some() || structured.longitude.is_some() {
                        out.push_str("3 MAP\n");
                        if let Some(lati) = structured.latitude {
                            out.push_str(&format!("4 LATI {lati}\n"));
                        }
                        if let Some(long) = structured.longitude {
                            out.push_str(&format!("4 LONG {long}\n"));
                        }
                    }
                    if let Some(locality) = structured
                        .locality
                        .as_deref()
                        .filter(|v| !v.trim().is_empty())
                    {
                        out.push_str(&format!("3 _LOCALITY {locality}\n"));
                    }
                    if let Some(region) = structured
                        .region
                        .as_deref()
                        .filter(|v| !v.trim().is_empty())
                    {
                        out.push_str(&format!("3 _REGION {region}\n"));
                    }
                    if let Some(country) = structured
                        .country
                        .as_deref()
                        .filter(|v| !v.trim().is_empty())
                    {
                        out.push_str(&format!("3 _COUNTRY {country}\n"));
                    }
                }
            }
            if options.include_private_notes
                && let Some(note) = fact
                    .note
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
            {
                out.push_str(&format!("2 NOTE {}\n", gedcom_text_line(note)));
            }
            if !fact.status.trim().is_empty() {
                out.push_str(&format!("2 _STATUS {}\n", fact.status.trim()));
            }
            for citation in &fact.citations {
                if !valid_sources.contains(citation.source.as_str()) {
                    continue;
                }
                out.push_str(&format!("2 SOUR @{}@\n", citation.source));
                if let Some(detail) = citation
                    .detail
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                {
                    out.push_str(&format!("3 PAGE {detail}\n"));
                }
            }
        }
        if options.include_private_notes
            && let Some(notes) = person
                .notes
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
        {
            out.push_str(&format!("1 NOTE {}\n", gedcom_text_line(notes)));
        }
        for item in media
            .iter()
            .filter(|item| item.people.iter().any(|person_id| person_id == id))
        {
            out.push_str(&format!("1 OBJE @{}@\n", item.id));
        }
        if let Some(fam_id) = famc.get(id) {
            out.push_str(&format!("1 FAMC @{fam_id}@\n"));
            if let Some(Some(pedi)) = famc_pedi.get(id) {
                out.push_str(&format!("2 PEDI {pedi}\n"));
            }
        }
        if let Some(ids) = fams.get(id) {
            for fam_id in ids {
                out.push_str(&format!("1 FAMS @{fam_id}@\n"));
            }
        }
    }

    for (fam_id, parents, children) in &fam_list {
        out.push_str(&format!("0 @{fam_id}@ FAM\n"));
        let mut husb: Option<&str> = None;
        let mut wife: Option<&str> = None;
        let mut unknown: Vec<&str> = Vec::new();
        for parent in parents {
            match sex_of.get(parent).map(|s| s.trim().to_lowercase()) {
                Some(s) if s.starts_with('m') && husb.is_none() => husb = Some(parent),
                Some(s) if s.starts_with('f') && wife.is_none() => wife = Some(parent),
                _ => unknown.push(parent),
            }
        }
        for parent in unknown {
            if husb.is_none() {
                husb = Some(parent);
            } else if wife.is_none() {
                wife = Some(parent);
            }
            // >2 parents cannot fit a single FAM; the FAMC/FAMS on the person
            // record still records membership even if a slot is unavailable.
        }
        if let Some(h) = husb {
            out.push_str(&format!("1 HUSB @{h}@\n"));
        }
        if let Some(w) = wife {
            out.push_str(&format!("1 WIFE @{w}@\n"));
        }
        if let Some(marriage) = marriage_of.get(parents) {
            let partnership_type = marriage
                .partnership_type
                .as_deref()
                .filter(|kind| !kind.trim().is_empty() && *kind != "Marriage");
            let date = marriage
                .date
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty());
            let place = marriage
                .place
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty());
            if date.is_none() && place.is_none() && partnership_type.is_none() {
                out.push_str("1 MARR Y\n");
            } else {
                out.push_str("1 MARR\n");
                if let Some(date) = date {
                    out.push_str(&format!("2 DATE {date}\n"));
                }
                if let Some(place) = place {
                    out.push_str(&format!("2 PLAC {place}\n"));
                }
                if let Some(kind) = partnership_type {
                    out.push_str(&format!("2 TYPE {kind}\n"));
                }
            }
            if let Some(source) = marriage
                .source
                .as_deref()
                .filter(|source| valid_sources.contains(source))
            {
                out.push_str(&format!("2 SOUR @{source}@\n"));
            }
        }
        for child in children {
            out.push_str(&format!("1 CHIL @{child}@\n"));
        }
    }

    for source in sources {
        out.push_str(&format!(
            "0 @{}@ SOUR\n1 TITL {}\n",
            source.id,
            source.title.trim()
        ));
        if let Some(detail) = source
            .detail
            .as_deref()
            .map(str::trim)
            .filter(|detail| !detail.is_empty())
        {
            out.push_str(&format!("1 TEXT {detail}\n"));
        }
        for (tag, value) in [
            ("_TYPE", source.source_type.as_deref()),
            ("AUTH", source.creator.as_deref()),
            ("PUBL", source.publication.as_deref()),
            ("_REPOSITORY", source.repository.as_deref()),
            ("_DATE", source.source_date.as_deref()),
            (
                "_TRANS",
                options
                    .include_private_notes
                    .then_some(source.transcription.as_deref())
                    .flatten(),
            ),
            (
                "_NOTES",
                options
                    .include_private_notes
                    .then_some(source.research_notes.as_deref())
                    .flatten(),
            ),
            ("_QUALITY", source.quality.as_deref()),
        ] {
            if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
                out.push_str(&format!("1 {tag} {value}\n"));
            }
        }
        if let Some(repository_id) = source.repository_id.as_deref() {
            if let Some(repository) = repositories.iter().find(|repo| repo.id == repository_id) {
                out.push_str(&format!("1 REPO @{}@\n", repository.id));
                if let Some(collection) = source
                    .collection_id
                    .as_deref()
                    .and_then(|id| collections.iter().find(|item| item.id == id))
                {
                    out.push_str(&format!("2 CALN {}\n", collection.name.trim()));
                    if let Some(description) = collection
                        .description
                        .as_deref()
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                    {
                        out.push_str(&format!("3 _DESC {description}\n"));
                    }
                    out.push_str(&format!("3 _COLLECTION @{}@\n", collection.id));
                }
            }
        }
    }
    for repository in repositories {
        out.push_str(&format!(
            "0 @{}@ REPO\n1 NAME {}\n",
            repository.id,
            repository.name.trim()
        ));
        for (tag, value) in [
            ("WWW", repository.url.as_deref()),
            ("PHON", repository.contact.as_deref()),
            (
                "NOTE",
                options
                    .include_private_notes
                    .then_some(repository.notes.as_deref())
                    .flatten(),
            ),
            ("ADDR", repository.address.as_deref()),
        ] {
            if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
                out.push_str(&format!("1 {tag} {value}\n"));
            }
        }
    }
    for collection in collections {
        out.push_str(&format!(
            "0 @{}@ _COLL\n1 NAME {}\n",
            collection.id,
            collection.name.trim()
        ));
        if let Some(repository_id) = collection.repository.as_deref() {
            if repositories
                .iter()
                .any(|repository| repository.id == repository_id)
            {
                out.push_str(&format!("1 REPO @{repository_id}@\n"));
            }
        }
        if let Some(description) = collection
            .description
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            out.push_str(&format!("1 _DESC {}\n", gedcom_text_line(description)));
        }
    }
    for item in media {
        out.push_str(&format!("0 @{}@ OBJE\n1 FILE {}\n", item.id, item.path));
        let form = std::path::Path::new(&item.path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("bin");
        out.push_str(&format!("2 FORM {}\n", form.to_ascii_uppercase()));
        out.push_str(&format!("1 _KIND {}\n", item.kind));
        for (tag, value) in [
            ("TITL", item.caption.as_deref()),
            ("_DATE", item.media_date.as_deref()),
            ("_PLAC", item.place.as_deref()),
            (
                "_NOTE",
                options
                    .include_private_notes
                    .then_some(item.notes.as_deref())
                    .flatten(),
            ),
        ] {
            if let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) {
                out.push_str(&format!("1 {tag} {}\n", gedcom_text_line(value)));
            }
        }
        if let Some(source) = item
            .source_id
            .as_deref()
            .filter(|id| valid_sources.contains(id))
        {
            out.push_str(&format!("1 _SOUR @{source}@\n"));
        }
    }
    for record in opaque_records {
        let record = record.trim_end();
        if !record.is_empty() {
            out.push_str(record);
            out.push('\n');
        }
    }
    out.push_str("0 TRLR\n");
    out
}

fn is_marriage(event: &crate::Event) -> bool {
    event.partner.is_some()
        && (event.kind.trim().eq_ignore_ascii_case("marriage")
            || event.kind.trim().eq_ignore_ascii_case("marr"))
}

fn write_event(out: &mut String, tag: &str, date: &Option<String>, place: &Option<String>) {
    let date = date.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let place = place.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if date.is_none() && place.is_none() {
        return;
    }
    out.push_str(&format!("1 {tag}\n"));
    if let Some(date) = date {
        out.push_str(&format!("2 DATE {date}\n"));
    }
    if let Some(place) = place {
        out.push_str(&format!("2 PLAC {place}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Person;

    fn person(id: &str, name: &str) -> Person {
        Person {
            id: id.to_owned(),
            name: name.to_owned(),
            aliases: Vec::new(),
            sex: None,
            birth_place: None,
            birth_date: None,
            death_date: None,
            death_place: None,
            favorite: false,
            notes: None,
            research_items: Vec::new(),
            fact_texts: Vec::new(),
        }
    }

    #[test]
    fn export_round_trips_through_parser() {
        let mut john = person("I1", "John Smith");
        john.sex = Some("M".into());
        john.birth_date = Some("1 JAN 1900".into());
        john.birth_place = Some("London, England".into());
        john.death_date = Some("1970".into());
        john.death_place = Some("Boston".into());
        let mut mary = person("I2", "Mary Jones");
        mary.sex = Some("F".into());
        mary.aliases = vec!["Mary Smith".into()];
        let baby = person("I3", "Baby Smith");
        let people = vec![john, mary, baby];
        let links = vec![
            ("I1".to_string(), "I3".to_string()),
            ("I2".to_string(), "I3".to_string()),
        ];

        let text = write(&people, &links);
        let tree = parse(&text).unwrap();

        assert_eq!(tree.people.len(), 3);
        let j = &tree.people[0];
        assert_eq!(j.name, "John Smith");
        assert_eq!(j.sex.as_deref(), Some("M"));
        assert_eq!(j.birth_date.as_deref(), Some("1 JAN 1900"));
        assert_eq!(j.birth_place.as_deref(), Some("London, England"));
        assert_eq!(j.death_date.as_deref(), Some("1970"));
        assert_eq!(j.death_place.as_deref(), Some("Boston"));
        let m = &tree.people[1];
        assert_eq!(m.name, "Mary Jones");
        assert_eq!(m.aliases, vec!["Mary Smith".to_string()]);
        // Both parents link to the child, regardless of the xref renumbering.
        assert_eq!(
            tree.links,
            vec![
                ("I1".to_string(), "I3".to_string()),
                ("I2".to_string(), "I3".to_string()),
            ]
        );
    }

    #[test]
    fn export_assigns_husband_and_wife_by_sex() {
        let mut dad = person("I1", "Dad One");
        dad.sex = Some("M".into());
        let mut mom = person("I2", "Mom Two");
        mom.sex = Some("F".into());
        let kid = person("I3", "Kid Three");
        let people = vec![mom, dad, kid]; // order shouldn't matter for roles
        let links = vec![
            ("I1".to_string(), "I3".to_string()),
            ("I2".to_string(), "I3".to_string()),
        ];
        let text = write(&people, &links);
        assert!(text.contains("1 HUSB @I1@"));
        assert!(text.contains("1 WIFE @I2@"));
        assert!(text.contains("1 CHIL @I3@"));
        assert!(text.contains("0 @F1@ FAM"));
    }

    #[test]
    fn marriage_partnership_type_round_trips_through_marr_type() {
        let mut dad = person("I1", "Dad One");
        dad.sex = Some("M".into());
        let mom = person("I2", "Mom Two");
        let marriage = crate::Event {
            id: "E1".into(),
            kind: "Marriage".into(),
            person: "I1".into(),
            partner: Some("I2".into()),
            date: None,
            place: None,
            source: None,
            partnership_type: Some("Civil union".into()),
        };
        let text = write_with_marriages(&[dad, mom], &[], std::slice::from_ref(&marriage));
        assert!(text.contains("2 TYPE Civil union"), "{text}");
        let tree = parse(&text).unwrap();
        assert_eq!(tree.marriages.len(), 1);
        assert_eq!(
            tree.marriages[0].partnership_type.as_deref(),
            Some("Civil union")
        );

        // A plain marriage writes no TYPE line at all.
        let plain = crate::Event {
            partnership_type: Some("Marriage".into()),
            ..marriage
        };
        let text = write_with_marriages(&[person("I1", "Dad"), person("I2", "Mom")], &[], &[plain]);
        assert!(!text.contains("TYPE"), "{text}");
    }

    #[test]
    fn unrecognized_marr_type_normalizes_to_unknown_rather_than_dropping_the_marriage() {
        let text = "\
0 HEAD
0 @I1@ INDI
1 NAME Dad /One/
0 @I2@ INDI
1 NAME Mom /Two/
0 @F1@ FAM
1 HUSB @I1@
1 WIFE @I2@
1 MARR
2 TYPE Common Law
0 TRLR
";
        let tree = parse(text).unwrap();
        assert_eq!(tree.marriages.len(), 1);
        assert_eq!(
            normalize_partnership_type(tree.marriages[0].partnership_type.as_deref().unwrap()),
            "Unknown"
        );
    }

    #[test]
    fn relationship_type_round_trips_through_famc_pedi() {
        let dad = person("I1", "Dad One");
        let mom = person("I2", "Mom Two");
        let kid = person("I3", "Kid Three");
        let people = vec![dad, mom, kid];
        let links = vec![
            ("I1".to_string(), "I3".to_string()),
            ("I2".to_string(), "I3".to_string()),
        ];
        let relationship_types = vec![
            ("I1".to_string(), "I3".to_string(), "Adoptive".to_string()),
            ("I2".to_string(), "I3".to_string(), "Adoptive".to_string()),
        ];
        let text = write_with_data(&people, &links, &[], &[], &[], &relationship_types, &[]);
        assert!(text.contains("2 PEDI adopted"), "{text}");

        let tree = parse(&text).unwrap();
        let mut types = tree.relationship_types.clone();
        types.sort();
        let mut expected = vec![
            ("I1".to_string(), "I3".to_string(), "adopted".to_string()),
            ("I2".to_string(), "I3".to_string(), "adopted".to_string()),
        ];
        expected.sort();
        assert_eq!(types, expected);
    }

    #[test]
    fn biological_relationship_type_writes_no_pedi_tag() {
        let people = vec![person("I1", "Dad"), person("I2", "Kid")];
        let links = vec![("I1".to_string(), "I2".to_string())];
        let text = write(&people, &links);
        assert!(!text.contains("PEDI"), "{text}");
    }

    #[test]
    fn mixed_relationship_types_flags_a_child_whose_parents_disagree() {
        let links = vec![
            ("I1".to_string(), "I3".to_string()),
            ("I2".to_string(), "I3".to_string()),
        ];
        let relationship_types = vec![
            ("I1".to_string(), "I3".to_string(), "Biological".to_string()),
            ("I2".to_string(), "I3".to_string(), "Step".to_string()),
        ];
        let mismatched = mixed_relationship_types(&links, &relationship_types);
        assert_eq!(mismatched, vec!["I3".to_string()]);

        let agreeing = vec![
            ("I1".to_string(), "I3".to_string(), "Step".to_string()),
            ("I2".to_string(), "I3".to_string(), "Step".to_string()),
        ];
        assert!(mixed_relationship_types(&links, &agreeing).is_empty());
    }

    #[test]
    fn fact_round_trips_through_generic_fact_tag() {
        let dad = person("I1", "Dad One");
        let source = crate::Source {
            id: "S1".into(),
            title: "Census".into(),
            detail: None,
            source_type: None,
            creator: None,
            publication: None,
            repository: None,
            source_date: None,
            transcription: None,
            research_notes: None,
            quality: None,
            repository_id: None,
            collection_id: None,
        };
        let fact = crate::Fact {
            id: "F1".into(),
            person: "I1".into(),
            kind: "Occupation".into(),
            value: Some("Carpenter".into()),
            date: Some("1920".into()),
            date_qualifier: "Exact".into(),
            place: Some("Leeds, England".into()),
            structured_place: Some(crate::StructuredPlace {
                locality: Some("Leeds".into()),
                region: Some("Yorkshire".into()),
                country: Some("England".into()),
                latitude: Some(53.8),
                longitude: Some(-1.55),
            }),
            note: Some("From the 1920 census".into()),
            status: "Supported".into(),
            citations: vec![crate::FactCitation {
                source: "S1".into(),
                detail: Some("page 12".into()),
            }],
        };
        let text = write_with_data(
            std::slice::from_ref(&dad),
            &[],
            &[],
            &[],
            std::slice::from_ref(&source),
            &[],
            std::slice::from_ref(&fact),
        );
        assert!(text.contains("1 FACT Carpenter"), "{text}");
        assert!(text.contains("2 TYPE Occupation"), "{text}");
        assert!(text.contains("3 _LOCALITY Leeds"), "{text}");
        assert!(text.contains("4 LATI 53.8"), "{text}");
        assert!(text.contains("2 _STATUS Supported"), "{text}");
        assert!(text.contains("3 PAGE page 12"), "{text}");

        let tree = parse(&text).unwrap();
        assert_eq!(tree.facts.len(), 1);
        let parsed = &tree.facts[0];
        assert_eq!(parsed.person, "I1");
        assert_eq!(parsed.kind, "Occupation");
        assert_eq!(parsed.value.as_deref(), Some("Carpenter"));
        assert_eq!(parsed.date.as_deref(), Some("1920"));
        assert_eq!(parsed.place.as_deref(), Some("Leeds, England"));
        assert_eq!(parsed.locality.as_deref(), Some("Leeds"));
        assert_eq!(parsed.region.as_deref(), Some("Yorkshire"));
        assert_eq!(parsed.country.as_deref(), Some("England"));
        assert_eq!(parsed.latitude, Some(53.8));
        assert_eq!(parsed.longitude, Some(-1.55));
        assert_eq!(parsed.note.as_deref(), Some("From the 1920 census"));
        assert_eq!(parsed.status.as_deref(), Some("Supported"));
        assert_eq!(
            parsed.sources,
            vec![("S1".to_string(), Some("page 12".to_string()))]
        );
    }

    #[test]
    fn person_notes_round_trip_through_note_tag() {
        let mut dad = person("I1", "Dad One");
        dad.notes = Some("Served in the war.\nMoved to Leeds in 1950.".into());
        let text = write(&[dad], &[]);
        assert!(
            text.contains("1 NOTE Served in the war. Moved to Leeds in 1950."),
            "{text}"
        );

        let tree = parse(&text).unwrap();
        assert_eq!(
            tree.people[0].notes.as_deref(),
            Some("Served in the war. Moved to Leeds in 1950.")
        );
    }

    #[test]
    fn person_note_resolves_a_pointer_to_a_shared_note_record() {
        // GEDCOM 5.5.1 allows a shared NOTE record referenced by pointer;
        // GEDCOM 7.0 renames it SNOTE and makes this the only form. Both are
        // tested here since our reader treats them the same way.
        for tag in ["NOTE", "SNOTE"] {
            let text = format!(
                "0 HEAD\n0 @I1@ INDI\n1 NAME John /Smith/\n1 NOTE @N1@\n0 @N1@ {tag} First line.\n1 CONT Second line.\n0 TRLR\n"
            );
            let tree = parse(&text).unwrap();
            assert_eq!(
                tree.people[0].notes.as_deref(),
                Some("First line.\nSecond line."),
                "tag = {tag}"
            );
        }
    }

    #[test]
    fn person_note_pointer_falls_back_to_raw_text_when_unresolved() {
        let text = "0 HEAD\n0 @I1@ INDI\n1 NAME John /Smith/\n1 NOTE @N404@\n0 TRLR\n";
        let tree = parse(text).unwrap();
        // The shared note was never defined; keep the raw pointer text
        // rather than silently losing it.
        assert_eq!(tree.people[0].notes.as_deref(), Some("@N404@"));
    }

    #[test]
    fn note_pointer_forward_reference_before_the_note_record_still_resolves() {
        // The NOTE/SNOTE record can appear anywhere in the file relative to
        // what references it; our reader must not assume file order.
        let text = "0 HEAD\n0 @N1@ SNOTE Shared text.\n0 @I1@ INDI\n1 NAME John /Smith/\n1 NOTE @N1@\n0 TRLR\n";
        let tree = parse(text).unwrap();
        assert_eq!(tree.people[0].notes.as_deref(), Some("Shared text."));
    }

    #[test]
    fn fact_note_also_resolves_a_shared_note_pointer() {
        let text = "0 HEAD\n0 @I1@ INDI\n1 NAME John /Smith/\n1 OCCU Farmer\n2 NOTE @N1@\n0 @N1@ SNOTE Family trade for generations.\n0 TRLR\n";
        let tree = parse(text).unwrap();
        assert_eq!(tree.facts.len(), 1);
        assert_eq!(
            tree.facts[0].note.as_deref(),
            Some("Family trade for generations.")
        );
    }

    #[test]
    fn export_includes_header_and_trailer() {
        let text = write(&[person("I1", "Solo")], &[]);
        assert!(text.starts_with("0 HEAD\n"));
        assert!(text.contains("2 VERS 5.5.1"));
        assert!(text.trim_end().ends_with("0 TRLR"));
        assert!(text.contains("0 @I1@ INDI"));
        assert!(text.contains("1 NAME Solo"));
    }

    const SAMPLE: &str = "\
0 HEAD
1 SOUR Echelon
0 @I1@ INDI
1 NAME John /Smith/
1 SEX M
1 BIRT
2 DATE 1 JAN 1900
2 PLAC London, England
1 DEAT
2 DATE 1970
2 PLAC Boston
0 @I2@ INDI
1 NAME Mary /Jones/
1 NAME Mary /Smith/
1 SEX F
0 @I3@ INDI
1 NAME Baby /Smith/
0 @F1@ FAM
1 HUSB @I1@
1 WIFE @I2@
1 CHIL @I3@
0 TRLR
";

    #[test]
    fn parses_people_with_vitals() {
        let tree = parse(SAMPLE).unwrap();
        assert_eq!(tree.people.len(), 3);
        let john = &tree.people[0];
        assert_eq!(john.xref, "I1");
        assert_eq!(john.name, "John Smith");
        assert_eq!(john.sex.as_deref(), Some("M"));
        assert_eq!(john.birth_date.as_deref(), Some("1 JAN 1900"));
        assert_eq!(john.birth_place.as_deref(), Some("London, England"));
        assert_eq!(john.death_date.as_deref(), Some("1970"));
        assert_eq!(john.death_place.as_deref(), Some("Boston"));
    }

    #[test]
    fn extra_name_becomes_alias() {
        let tree = parse(SAMPLE).unwrap();
        let mary = &tree.people[1];
        assert_eq!(mary.name, "Mary Jones");
        assert_eq!(mary.aliases, vec!["Mary Smith".to_string()]);
    }

    #[test]
    fn family_links_connect_parents_to_child() {
        let tree = parse(SAMPLE).unwrap();
        assert_eq!(
            tree.links,
            vec![
                ("I1".to_string(), "I3".to_string()),
                ("I2".to_string(), "I3".to_string()),
            ]
        );
    }

    #[test]
    fn rejects_non_gedcom() {
        assert_eq!(parse("just some text\n"), Err(GedcomError::NoPeople));
    }
}
