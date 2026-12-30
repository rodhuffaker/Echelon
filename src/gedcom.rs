//! Minimal GEDCOM 5.5.1 reader: enough to import people and parent/child
//! links, life events, and sources into an Echelon database. This is not a full
//! GEDCOM implementation; unsupported record types and tags are ignored.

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
}

/// The parsed tree: people, `(parent_xref, child_xref)` links, and marriages.
#[derive(Debug, Default, PartialEq, Eq)]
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
}

/// Parse GEDCOM text into a tree of people and links.
pub fn parse(text: &str) -> Result<GedcomTree, GedcomError> {
    let mut people: Vec<GedcomPerson> = Vec::new();
    let mut links: Vec<(String, String)> = Vec::new();
    let mut marriages = Vec::new();
    let mut events: Vec<GedcomEvent> = Vec::new();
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
                (1, "FAMS" | "NOTE" | "CHAN" | "RFN" | "RIN" | "SOUR") => event = Event::None,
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
                    Event::None => {}
                },
                (2, "PLAC") => match event {
                    Event::Birth => person.birth_place = line.value.map(str::to_owned),
                    Event::Death => person.death_place = line.value.map(str::to_owned),
                    Event::Other(index) => events[index].place = line.value.map(str::to_owned),
                    Event::None => {}
                },
                (2, "TYPE") => {
                    if let Event::Other(index) = event {
                        events[index].kind = line.value.unwrap_or("Event").to_owned();
                    }
                }
                (2, "SOUR") => {
                    if let Event::Other(index) = event {
                        events[index].source = line
                            .xref
                            .map(str::to_owned)
                            .or_else(|| line.value.map(|value| value.trim_matches('@').to_owned()));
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
    let mut source_index = None;
    for raw in text.lines() {
        let Some(line) = parse_line(raw) else {
            continue;
        };
        if line.level == 0 {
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
                (1, "NOTE") if sources[index].detail.is_none() => {
                    sources[index].detail = line.value.map(str::to_owned)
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
    })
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
    write_with_data(people, links, marriages, &[], &[], &[])
}

/// Serialize people, relationships, life events, and source citations.
///
/// `relationship_types` is `(parent_id, child_id, type)`; a pair not listed
/// is written as the default Biological (no PEDI tag). When a child has more
/// than one recorded type across its parents in the same family, GEDCOM's
/// one-PEDI-per-FAMC model cannot represent that split; callers should check
/// for this before calling (see `mixed_relationship_types`) and stop export
/// instead of silently picking one.
pub fn write_with_data(
    people: &[crate::Person],
    links: &[(String, String)],
    marriages: &[crate::Event],
    events: &[crate::Event],
    sources: &[crate::Source],
    relationship_types: &[(String, String, String)],
) -> String {
    use std::collections::BTreeMap;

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
        let text = write_with_data(&people, &links, &[], &[], &[], &relationship_types);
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
