use echelon::{
    Person, search_with_family,
    storage::{Store, default_database_path},
};
use eframe::egui;
use resvg::{tiny_skia, usvg};
use std::path::Path;

struct EchelonApp {
    store: Option<Store>,
    people: Vec<Person>,
    links: Vec<(String, String)>,
    marriages: Vec<echelon::Event>,
    event_kind: String,
    event_date: String,
    event_place: String,
    event_source: Option<String>,
    event_source_query: String,
    event_partner: Option<String>,
    event_partner_query: PersonPickerState,
    timeline_family_scope: bool,
    timeline_place_filter: String,
    timeline_source_filter: Option<String>,
    editing_event: Option<String>,
    pending_delete_event: Option<String>,
    editing_source: Option<String>,
    pending_delete_source: Option<String>,
    source_title: String,
    source_detail: String,
    source_type: String,
    source_creator: String,
    source_publication: String,
    source_repository: String,
    source_date: String,
    source_transcription: String,
    source_research_notes: String,
    source_quality: String,
    source_repository_id: Option<String>,
    source_collection_id: Option<String>,
    source_query: String,
    editing_repository: Option<String>,
    pending_delete_repository: Option<String>,
    repository_name: String,
    repository_address: String,
    repository_url: String,
    repository_contact: String,
    repository_notes: String,
    editing_collection: Option<String>,
    pending_delete_collection: Option<String>,
    collection_name: String,
    collection_description: String,
    collection_repository_id: Option<String>,
    media_picker_dir: std::path::PathBuf,
    media_picker_location: String,
    media_picker_location_error: Option<String>,
    media_picker_open: bool,
    media_new_path: String,
    media_new_kind: String,
    media_new_caption: String,
    media_new_date: String,
    media_new_place: String,
    media_new_source_id: Option<String>,
    media_new_notes: String,
    media_new_people: Vec<String>,
    media_people_query: PersonPickerState,
    media_source_query: String,
    editing_media: Option<String>,
    media_edit_caption: String,
    media_edit_date: String,
    media_edit_place: String,
    media_edit_source_id: Option<String>,
    media_edit_notes: String,
    pending_delete_media: Option<String>,
    viewing_media: Option<String>,
    relocating_media: Option<String>,
    spouse_form_for: Option<String>,
    spouse_suggestions: Vec<(String, usize)>,
    selected_spouse: Option<String>,
    spouse_query: PersonPickerState,
    marriage_date: String,
    marriage_place: String,
    new_partnership_type: String,
    editing_partnership: Option<String>,
    editing_partnership_type: String,
    pending_marriage_unlink: Option<String>,
    query: String,
    new_name: String,
    new_place: String,
    new_sex: String,
    new_alias: String,
    selected_id: Option<String>,
    selected_parent: Option<String>,
    parent_query: PersonPickerState,
    parent_query_for: Option<String>,
    new_parent_relationship_type: String,
    editing_relationship: Option<(String, String)>,
    editing_relationship_type: String,
    editing_relationship_date: String,
    editing_relationship_place: String,
    editing_relationship_note: String,
    relationship_citing: Option<(String, String)>,
    relationship_source: Option<String>,
    relationship_source_query: String,
    relationship_citation_detail: String,
    edit_name: String,
    edit_place: String,
    edit_sex: String,
    edit_birth_date: String,
    edit_death_date: String,
    edit_death_place: String,
    editing_id: Option<String>,
    pending_unlink: Option<(String, String)>,
    pending_delete: Option<String>,
    notice: String,
    database_path: String,
    settings_path: Option<std::path::PathBuf>,
    recent_databases: Vec<std::path::PathBuf>,
    theme_path: Option<std::path::PathBuf>,
    theme_name: String,
    view: MainView,
    profile_tab: ProfileTab,
    history_details: std::collections::HashMap<i64, Vec<String>>,
    picker_dir: std::path::PathBuf,
    picker_new_name: String,
    pending_switch: Option<(std::path::PathBuf, bool)>,
    pending_import: Option<std::path::PathBuf>,
    pending_import_tree: Option<echelon::gedcom::GedcomTree>,
    pending_import_preview: Option<GedcomImportPreview>,
    /// Which incoming people (by GEDCOM xref) to write for the pending
    /// import; defaults to everyone except flagged duplicate candidates.
    import_selection: std::collections::HashMap<String, bool>,
    merge_keep: Option<String>,
    merge_duplicate: Option<String>,
    pending_person_merge: Option<(String, String)>,
    database_validation_report: Option<echelon::storage::DatabaseValidationReport>,
    pending_database_repair: bool,
    export_name: String,
    export_exclude_undated_deaths: bool,
    export_include_private_notes: bool,
    export_include_opaque_records: bool,
    tree_export_name: String,
    report_export_name: String,
    report_kind: ReportKind,
    report_page_size: ReportPageSize,
    report_exclude_undated_deaths: bool,
    picker_task: Option<PickerTab>,
    picker_location: String,
    picker_location_error: Option<String>,
    adding_person: bool,
    search_cache: Option<(String, Vec<(usize, Option<String>)>)>,
    recent_people: Vec<String>,
    people_filter: PeopleFilter,
    focus_people_search: bool,
    notes_for: Option<String>,
    note_text: String,
    note_drafts: std::collections::HashMap<String, String>,
    research_new: String,
    research_for: Option<String>,
    research_drafts: std::collections::HashMap<String, String>,
    editing_research: Option<String>,
    research_edit_text: String,
    editing_research_details: Option<String>,
    research_detail_priority: String,
    research_detail_due_date: String,
    research_detail_place: String,
    research_detail_related_person: Option<String>,
    research_detail_source_id: Option<String>,
    research_detail_completion_note: String,
    research_related_person_query: PersonPickerState,
    research_source_query: String,
    research_queue_show_done: bool,
    fact_kind: String,
    fact_value: String,
    fact_date: String,
    fact_date_qualifier: String,
    fact_place: String,
    fact_place_locality: String,
    fact_place_region: String,
    fact_place_country: String,
    fact_place_latitude: String,
    fact_place_longitude: String,
    fact_note: String,
    fact_status: String,
    fact_source: Option<String>,
    fact_source_query: String,
    fact_citation_detail: String,
    editing_fact: Option<String>,
    fact_citing: Option<String>,
    tree_cache: Option<(
        String,
        TreeDisplayMode,
        echelon::tree::Layout,
        std::collections::HashMap<(String, String), String>,
    )>,
    tree_mode: TreeDisplayMode,
    tree_labels: std::collections::HashMap<String, (String, String)>,
    places_cache: Option<Vec<PlaceEntry>>,
    place_query: String,
}

#[derive(Clone)]
struct PlaceEntry {
    place: String,
    person_id: String,
    description: String,
    date: Option<String>,
    coordinates: Option<(f64, f64)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TreeDisplayMode {
    Ancestors,
    Descendants,
    #[default]
    Hourglass,
    Fan,
    FamilyGroup,
}

impl TreeDisplayMode {
    fn depths(self) -> (u32, u32) {
        match self {
            Self::Ancestors => (4, 0),
            Self::Descendants => (0, 4),
            Self::Hourglass => (4, 4),
            Self::Fan => (4, 0),
            Self::FamilyGroup => (0, 0),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Ancestors => "Ancestors",
            Self::Descendants => "Descendants",
            Self::Hourglass => "Hourglass",
            Self::Fan => "Fan",
            Self::FamilyGroup => "Family group",
        }
    }
}

#[derive(Default)]
struct GedcomImportPreview {
    people: usize,
    relationships: usize,
    marriages: usize,
    events: usize,
    facts: usize,
    sources: usize,
    repositories: usize,
    collections: usize,
    media: usize,
    opaque_records: usize,
    duplicate_candidates: Vec<String>,
    conflicts: Vec<String>,
    /// GEDCOM xrefs of incoming people that matched an existing person by
    /// name (or an earlier person in the same file); used to default these
    /// people to unselected in the import picker.
    duplicate_xrefs: std::collections::HashSet<String>,
}

fn import_name_key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The xrefs of `xref`'s parents, children, and spouses in `tree` (one
/// relationship hop), for the import picker's "add family" shortcut.
fn immediate_family_xrefs(tree: &echelon::gedcom::GedcomTree, xref: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (parent, child) in &tree.links {
        if child == xref {
            found.push(parent.clone());
        } else if parent == xref {
            found.push(child.clone());
        }
    }
    for marriage in &tree.marriages {
        if marriage.first == xref {
            found.push(marriage.second.clone());
        } else if marriage.second == xref {
            found.push(marriage.first.clone());
        }
    }
    found
}

fn gedcom_import_preview(
    tree: &echelon::gedcom::GedcomTree,
    existing: &[Person],
) -> GedcomImportPreview {
    let mut preview = GedcomImportPreview {
        people: tree.people.len(),
        relationships: tree.links.len(),
        marriages: tree.marriages.len(),
        events: tree.events.len(),
        facts: tree.facts.len(),
        sources: tree.sources.len(),
        repositories: tree.repositories.len(),
        collections: tree.collections.len(),
        media: tree.media.len(),
        opaque_records: tree.opaque_records.len(),
        ..Default::default()
    };
    for (index, person) in tree.people.iter().enumerate() {
        let name = import_name_key(&person.name);
        if name.is_empty() {
            continue;
        }
        for current in existing {
            let matches = import_name_key(&current.name) == name
                || current
                    .aliases
                    .iter()
                    .any(|alias| import_name_key(alias) == name);
            if !matches {
                continue;
            }
            preview.duplicate_candidates.push(format!(
                "{} ↔ {} ({})",
                person.name, current.name, current.id
            ));
            preview.duplicate_xrefs.insert(person.xref.clone());
            let fields = [
                (
                    "birth date",
                    person.birth_date.as_deref(),
                    current.birth_date.as_deref(),
                ),
                (
                    "birth place",
                    person.birth_place.as_deref(),
                    current.birth_place.as_deref(),
                ),
                (
                    "death date",
                    person.death_date.as_deref(),
                    current.death_date.as_deref(),
                ),
                (
                    "death place",
                    person.death_place.as_deref(),
                    current.death_place.as_deref(),
                ),
                ("sex", person.sex.as_deref(), current.sex.as_deref()),
            ];
            let differences = fields
                .iter()
                .filter_map(|(label, imported, recorded)| match (imported, recorded) {
                    (Some(imported), Some(recorded))
                        if !imported.trim().eq_ignore_ascii_case(recorded.trim()) =>
                    {
                        Some(*label)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            if !differences.is_empty() {
                preview.conflicts.push(format!(
                    "{} ↔ {} (different {})",
                    person.name,
                    current.name,
                    differences.join(", ")
                ));
            }
        }
        for earlier in &tree.people[..index] {
            if import_name_key(&earlier.name) == name {
                preview.duplicate_candidates.push(format!(
                    "{} ↔ {} (both in this file)",
                    person.name, earlier.name
                ));
            }
        }
    }
    preview
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainView {
    Database,
    Profile,
    Tree,
    RecentEdits,
    Review,
    ResearchQueue,
    Duplicates,
    DatabaseHealth,
    Places,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProfileTab {
    Overview,
    Family,
    Timeline,
    Sources,
    Media,
    Notes,
    Research,
    Facts,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PeopleFilter {
    #[default]
    All,
    Favorites,
    Recent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PickerTab {
    Open,
    New,
    Import,
    Export,
    ExportTree,
    ExportReport,
    Backups,
}

impl PickerTab {
    fn title(self) -> &'static str {
        match self {
            Self::Open => "Open database",
            Self::New => "Create database",
            Self::Import => "Import GEDCOM",
            Self::Export => "Export GEDCOM",
            Self::ExportTree => "Export family tree",
            Self::ExportReport => "Export report",
            Self::Backups => "Backups",
        }
    }
}

/// Which printable report the `ExportReport` picker tab is producing. Each
/// kind picks its own default filename and, except `SourceList`, needs a
/// selected focus person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReportKind {
    FamilyGroup,
    Ancestors,
    Descendants,
    SourceList,
}

impl ReportKind {
    fn label(self) -> &'static str {
        match self {
            Self::FamilyGroup => "Family group sheet",
            Self::Ancestors => "Ancestor report",
            Self::Descendants => "Descendant report",
            Self::SourceList => "Source list",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::FamilyGroup => {
                "Save an immediate family group sheet with recorded relationships, events, facts, and source titles. Open the HTML file in a browser to print it or save it as PDF."
            }
            Self::Ancestors => {
                "Save every recorded ancestor of the selected person, grouped by generation, with events, facts, and cited source titles. Open the HTML file in a browser to print it or save it as PDF."
            }
            Self::Descendants => {
                "Save every recorded descendant of the selected person, grouped by generation, with events, facts, and cited source titles. Open the HTML file in a browser to print it or save it as PDF."
            }
            Self::SourceList => {
                "Save a standalone list of every source in this database, with its metadata and linked repository or collection. Open the HTML file in a browser to print it or save it as PDF."
            }
        }
    }

    fn default_filename(self) -> &'static str {
        match self {
            Self::FamilyGroup => "family-group.html",
            Self::Ancestors => "ancestor-report.html",
            Self::Descendants => "descendant-report.html",
            Self::SourceList => "source-list.html",
        }
    }

    fn needs_focus(self) -> bool {
        !matches!(self, Self::SourceList)
    }
}

/// The physical page size a printable report's `@page` CSS rule requests
/// when printed or saved as PDF from a browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReportPageSize {
    Letter,
    A4,
}

impl ReportPageSize {
    fn css(self) -> &'static str {
        match self {
            Self::Letter => "letter",
            Self::A4 => "a4",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Letter => "Letter",
            Self::A4 => "A4",
        }
    }
}

/// The shared `<!doctype html>` head (title, print-ready stylesheet
/// including the chosen page size) every report export starts from.
fn report_html_head(title: &str, page_size: ReportPageSize) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>@page{{size:{};margin:1.5cm}}body{{font:14px Georgia,serif;max-width:900px;margin:2rem auto;color:#222}}h1,h2{{font-family:Arial,sans-serif}}table{{width:100%;border-collapse:collapse;margin:1rem 0}}th,td{{border:1px solid #aaa;padding:.45rem;text-align:left;vertical-align:top}}th{{background:#eee}}.muted{{color:#555}}@media print{{body{{margin:0;max-width:none}}h2{{break-after:avoid}}tr{{break-inside:avoid}}}}</style></head><body>",
        xml_escape(title),
        page_size.css()
    )
}

impl EchelonApp {
    fn open(path: &Path) -> Self {
        let (store, people, links, marriages, notice) = match Store::open(path).and_then(|store| {
            let people = store.load_people()?;
            let links = store.all_links()?;
            let marriages = store.load_marriages()?;
            Ok((store, people, links, marriages))
        }) {
            Ok((store, people, links, marriages)) => {
                (Some(store), people, links, marriages, String::new())
            }
            Err(error) => (
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                format!("Database unavailable: {error}. Adding people is disabled."),
            ),
        };
        Self {
            store,
            people,
            links,
            marriages,
            event_kind: String::new(),
            event_date: String::new(),
            event_place: String::new(),
            event_source: None,
            event_source_query: String::new(),
            event_partner: None,
            event_partner_query: PersonPickerState::default(),
            timeline_family_scope: false,
            timeline_place_filter: String::new(),
            timeline_source_filter: None,
            editing_event: None,
            pending_delete_event: None,
            editing_source: None,
            pending_delete_source: None,
            source_title: String::new(),
            source_detail: String::new(),
            source_type: String::new(),
            source_creator: String::new(),
            source_publication: String::new(),
            source_repository: String::new(),
            source_date: String::new(),
            source_transcription: String::new(),
            source_research_notes: String::new(),
            source_quality: String::new(),
            source_repository_id: None,
            source_collection_id: None,
            source_query: String::new(),
            editing_repository: None,
            pending_delete_repository: None,
            repository_name: String::new(),
            repository_address: String::new(),
            repository_url: String::new(),
            repository_contact: String::new(),
            repository_notes: String::new(),
            editing_collection: None,
            pending_delete_collection: None,
            collection_name: String::new(),
            collection_description: String::new(),
            collection_repository_id: None,
            media_picker_dir: std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    path.parent()
                        .unwrap_or_else(|| Path::new("."))
                        .to_path_buf()
                }),
            media_picker_location: String::new(),
            media_picker_location_error: None,
            media_picker_open: false,
            media_new_path: String::new(),
            media_new_kind: "Image".into(),
            media_new_caption: String::new(),
            media_new_date: String::new(),
            media_new_place: String::new(),
            media_new_source_id: None,
            media_new_notes: String::new(),
            media_new_people: Vec::new(),
            media_people_query: PersonPickerState::default(),
            media_source_query: String::new(),
            editing_media: None,
            media_edit_caption: String::new(),
            media_edit_date: String::new(),
            media_edit_place: String::new(),
            media_edit_source_id: None,
            media_edit_notes: String::new(),
            pending_delete_media: None,
            viewing_media: None,
            relocating_media: None,
            spouse_form_for: None,
            spouse_suggestions: Vec::new(),
            selected_spouse: None,
            spouse_query: PersonPickerState::default(),
            marriage_date: String::new(),
            marriage_place: String::new(),
            new_partnership_type: "Marriage".into(),
            editing_partnership: None,
            editing_partnership_type: "Marriage".into(),
            pending_marriage_unlink: None,
            notice,
            query: String::new(),
            new_name: String::new(),
            new_place: String::new(),
            new_sex: String::new(),
            new_alias: String::new(),
            selected_id: None,
            selected_parent: None,
            parent_query: PersonPickerState::default(),
            parent_query_for: None,
            new_parent_relationship_type: "Biological".into(),
            editing_relationship: None,
            editing_relationship_type: "Biological".into(),
            editing_relationship_date: String::new(),
            editing_relationship_place: String::new(),
            editing_relationship_note: String::new(),
            relationship_citing: None,
            relationship_source: None,
            relationship_source_query: String::new(),
            relationship_citation_detail: String::new(),
            edit_name: String::new(),
            edit_place: String::new(),
            edit_sex: String::new(),
            edit_birth_date: String::new(),
            edit_death_date: String::new(),
            edit_death_place: String::new(),
            editing_id: None,
            pending_unlink: None,
            pending_delete: None,
            database_path: path.display().to_string(),
            settings_path: None,
            recent_databases: Vec::new(),
            theme_path: None,
            theme_name: Palette::default_theme().name.to_string(),
            view: MainView::Profile,
            profile_tab: ProfileTab::Overview,
            history_details: std::collections::HashMap::new(),
            picker_dir: path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf(),
            picker_new_name: String::new(),
            pending_switch: None,
            pending_import: None,
            pending_import_tree: None,
            pending_import_preview: None,
            import_selection: std::collections::HashMap::new(),
            merge_keep: None,
            merge_duplicate: None,
            pending_person_merge: None,
            database_validation_report: None,
            pending_database_repair: false,
            export_name: "echelon-export.ged".to_owned(),
            export_exclude_undated_deaths: false,
            export_include_private_notes: false,
            export_include_opaque_records: false,
            tree_export_name: "family-tree.svg".to_owned(),
            report_export_name: "family-group.html".to_owned(),
            report_kind: ReportKind::FamilyGroup,
            report_page_size: ReportPageSize::Letter,
            report_exclude_undated_deaths: false,
            picker_task: None,
            picker_location: String::new(),
            picker_location_error: None,
            adding_person: false,
            search_cache: None,
            recent_people: Vec::new(),
            people_filter: PeopleFilter::All,
            focus_people_search: false,
            notes_for: None,
            note_text: String::new(),
            note_drafts: std::collections::HashMap::new(),
            research_new: String::new(),
            research_for: None,
            research_drafts: std::collections::HashMap::new(),
            editing_research: None,
            research_edit_text: String::new(),
            editing_research_details: None,
            research_detail_priority: String::new(),
            research_detail_due_date: String::new(),
            research_detail_place: String::new(),
            research_detail_related_person: None,
            research_detail_source_id: None,
            research_detail_completion_note: String::new(),
            research_related_person_query: PersonPickerState::default(),
            research_source_query: String::new(),
            research_queue_show_done: false,
            fact_kind: "Birth".into(),
            fact_value: String::new(),
            fact_date: String::new(),
            fact_date_qualifier: "Exact".into(),
            fact_place: String::new(),
            fact_place_locality: String::new(),
            fact_place_region: String::new(),
            fact_place_country: String::new(),
            fact_place_latitude: String::new(),
            fact_place_longitude: String::new(),
            fact_note: String::new(),
            fact_status: "Working".into(),
            fact_source: None,
            fact_source_query: String::new(),
            fact_citation_detail: String::new(),
            editing_fact: None,
            fact_citing: None,
            tree_cache: None,
            tree_mode: TreeDisplayMode::default(),
            tree_labels: std::collections::HashMap::new(),
            places_cache: None,
            place_query: String::new(),
        }
    }

    // Called on every data-changing path, including imports and database switches.
    fn invalidate_views(&mut self) {
        self.database_validation_report = None;
        self.pending_database_repair = false;
        self.history_details.clear();
        self.spouse_form_for = None;
        self.editing_event = None;
        self.pending_delete_event = None;
        self.editing_source = None;
        self.pending_delete_source = None;
        self.editing_fact = None;
        self.fact_citing = None;
        self.parent_query.matches = None;
        self.spouse_query.matches = None;
        self.search_cache = None;
        self.tree_cache = None;
        self.tree_labels.clear();
        self.places_cache = None;
    }

    // Shared by every place the user navigates to a (possibly different) person:
    // the People sidebar, spouse/parent/child links, and event partner links.
    fn select_person(&mut self, id: String) {
        self.recent_people.retain(|recent| recent != &id);
        self.recent_people.insert(0, id.clone());
        self.recent_people.truncate(10);
        self.selected_id = Some(id);
        self.notes_for = None;
        self.research_for = None;
        self.editing_event = None;
        self.pending_delete_event = None;
        self.new_alias.clear();
        self.selected_parent = None;
        self.editing_id = None;
        self.pending_unlink = None;
        self.pending_delete = None;
        self.profile_tab = ProfileTab::Overview;
    }

    fn refresh_search(&mut self) {
        if self
            .search_cache
            .as_ref()
            .is_some_and(|(query, _)| query == &self.query)
        {
            return;
        }
        let rows = if self.query.trim().is_empty() {
            (0..self.people.len()).map(|index| (index, None)).collect()
        } else {
            let indices: std::collections::HashMap<&str, usize> = self
                .people
                .iter()
                .enumerate()
                .map(|(index, person)| (person.id.as_str(), index))
                .collect();
            search_with_family(&self.people, &self.links, &self.query)
                .into_iter()
                .map(|result| (indices[result.person.id.as_str()], Some(result.reason)))
                .collect()
        };
        self.search_cache = Some((self.query.clone(), rows));
    }

    fn save_person(&mut self) {
        self.invalidate_views();
        let Some(store) = self.store.as_mut() else {
            self.notice = "Database unavailable. Nothing was saved.".into();
            return;
        };
        let result = store.edit("Add person", |store| {
            let person = store.add_person(&self.new_name, Some(&self.new_place))?;
            if self.new_sex.trim().is_empty() {
                Ok(person)
            } else {
                store.update_profile(
                    &person.id,
                    &self.new_name,
                    Some(&self.new_sex),
                    Some(&self.new_place),
                    None,
                    None,
                    None,
                )
            }
        });
        match result {
            Ok(person) => {
                self.selected_id = Some(person.id.clone());
                self.new_alias.clear();
                self.people.push(person);
                self.adding_person = false;
                self.new_name.clear();
                self.new_place.clear();
                self.new_sex.clear();
                self.notice = "Saved to disk.".into();
            }
            Err(error) => self.notice = format!("Not saved: {error}"),
        }
    }
    fn replay_history(&mut self, redo: bool) {
        self.change_history(redo, None);
    }

    fn change_history(&mut self, redo: bool, through: Option<i64>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let result = (|| {
            let label = if let Some(id) = through {
                let count = if redo {
                    store.redo_through(id)?
                } else {
                    store.undo_through(id)?
                };
                Some(format!("{count} edits"))
            } else if redo {
                store.redo()?
            } else {
                store.undo()?
            };
            Ok::<_, rusqlite::Error>((
                label,
                store.load_people()?,
                store.all_links()?,
                store.load_marriages()?,
            ))
        })();
        match result {
            Ok((Some(label), people, links, marriages)) => {
                self.people = people;
                self.links = links;
                self.marriages = marriages;
                self.notes_for = None;
                self.search_cache = None;
                if !self
                    .people
                    .iter()
                    .any(|person| Some(&person.id) == self.selected_id.as_ref())
                {
                    self.selected_id = self.people.first().map(|person| person.id.clone());
                }
                self.editing_id = None;
                self.selected_parent = None;
                self.pending_delete = None;
                self.pending_unlink = None;
                self.pending_marriage_unlink = None;
                self.profile_tab = ProfileTab::Overview;
                self.pending_import = None;
                self.pending_switch = None;
                self.new_alias.clear();
                self.invalidate_views();
                self.notice = format!("{}: {label}.", if redo { "Redone" } else { "Undone" });
            }
            Ok(_) => {
                self.notice = if redo {
                    "Nothing to redo."
                } else {
                    "Nothing to undo."
                }
                .into()
            }
            Err(error) => {
                self.notice = format!("{} failed: {error}", if redo { "Redo" } else { "Undo" })
            }
        }
    }

    fn draw_recent_edits(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(store) = self.store.as_ref() else {
            ui.label("Open a database to see its recent edits.");
            return;
        };
        let history = store.recent_edits().to_vec();
        let next_undo = history.iter().find(|entry| entry.applied);
        let next_redo = history.iter().rev().find(|entry| !entry.applied);
        let mut request = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Recent edits");
            let filename = Path::new(&self.database_path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            ui.label(
                egui::RichText::new(format!("{filename} · last 50 saved edits · newest first"))
                    .color(pal.muted),
            );
            ui.horizontal(|ui| {
                for (redo, next) in [(false, next_undo), (true, next_redo)] {
                    let name = if redo { "Redo" } else { "Undo" };
                    if ui
                        .add_enabled(next.is_some(), egui::Button::new(name))
                        .on_hover_text(
                            next.map(|entry| entry.summary.as_str())
                                .unwrap_or("Nothing available"),
                        )
                        .clicked()
                    {
                        request = Some((redo, None));
                    }
                }
            });
            ui.small(
                "Undoing an older edit also undoes newer edits. Redo restores edits in order.",
            );
        });
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .id_salt("recent_edits_list")
            .show(ui, |ui| {
                if history.is_empty() {
                    ui.label(
                        "No saved edits yet. Changes you make in this database will appear here.",
                    );
                }
                for entry in &history {
                    let current = next_undo.is_some_and(|next| next.id == entry.id);
                    egui::Frame::new()
                        .fill(if current { pal.accent_tint } else { pal.card })
                        .corner_radius(8)
                        .inner_margin(16)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.push_id(entry.id, |ui| {
                                ui.label(
                                    egui::RichText::new(&entry.summary)
                                        .strong()
                                        .color(if entry.applied { pal.ink } else { pal.muted }),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    ui.small(
                                        entry.created_at.as_deref().unwrap_or("Time not recorded"),
                                    );
                                    ui.small(if entry.applied { "Applied" } else { "Undone" });
                                    let redo = !entry.applied;
                                    let count = history
                                        .iter()
                                        .filter(|candidate| {
                                            if redo {
                                                !candidate.applied && candidate.id <= entry.id
                                            } else {
                                                candidate.applied && candidate.id >= entry.id
                                            }
                                        })
                                        .count();
                                    let verb = if redo { "Redo" } else { "Undo" };
                                    let label = if count == 1 {
                                        verb.to_owned()
                                    } else {
                                        format!("{verb} {count} edits")
                                    };
                                    if ui
                                        .button(label)
                                        .on_hover_text(if redo {
                                            "Restore undone edits through this entry"
                                        } else {
                                            "Undo this entry and all newer applied edits"
                                        })
                                        .clicked()
                                    {
                                        request = Some((
                                            redo,
                                            if count == 1 { None } else { Some(entry.id) },
                                        ));
                                    }
                                });
                                ui.collapsing("Details", |ui| {
                                    let details =
                                        self.history_details.entry(entry.id).or_insert_with(|| {
                                            store.edit_details(entry.id).unwrap_or_else(|error| {
                                                vec![format!("Cannot load edit details: {error}")]
                                            })
                                        });
                                    if details.is_empty() {
                                        ui.small("Details were not recorded for this older edit.");
                                    }
                                    for detail in details.iter() {
                                        ui.label(detail);
                                    }
                                    if entry.record_count > details.len() && details.len() >= 200 {
                                        ui.small(format!(
                                            "Showing the first 200 of {} record changes.",
                                            entry.record_count
                                        ));
                                    }
                                });
                            });
                        });
                    ui.add_space(8.0);
                }
            });
        if let Some((redo, through)) = request {
            self.change_history(redo, through);
        }
    }

    fn draw_relationship_review(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(store) = self.store.as_ref() else {
            ui.label("Open a database to review its relationships.");
            return;
        };
        let relationships = store.load_relationships().unwrap_or_default();
        let issues =
            echelon::validation::check(&self.people, &self.links, &relationships, &self.marriages);
        let mut navigate = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Relationship review");
            ui.label(
                egui::RichText::new(
                    "Checks for cycles, impossible dates, duplicate marriage records, and \
                     contradictory links. This only flags what it finds — nothing is changed \
                     automatically; fix or dismiss each issue by hand from its profile.",
                )
                .color(pal.muted),
            );
        });
        ui.add_space(12.0);
        if issues.is_empty() {
            card_frame(pal).show(ui, |ui| {
                ui.label("No issues found.");
            });
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("relationship_review_list")
            .show(ui, |ui| {
                for issue in &issues {
                    egui::Frame::new()
                        .fill(pal.card)
                        .corner_radius(8)
                        .inner_margin(16)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(match issue.kind {
                                    echelon::validation::IssueKind::Cycle => "Cycle",
                                    echelon::validation::IssueKind::ImpossibleDate => {
                                        "Impossible date"
                                    }
                                    echelon::validation::IssueKind::DuplicateLink => {
                                        "Duplicate link"
                                    }
                                    echelon::validation::IssueKind::Contradictory => {
                                        "Contradictory data"
                                    }
                                })
                                .strong()
                                .color(pal.accent_deep),
                            );
                            ui.label(&issue.message);
                            ui.horizontal_wrapped(|ui| {
                                for id in &issue.people {
                                    let name = self
                                        .people
                                        .iter()
                                        .find(|p| &p.id == id)
                                        .map(|p| p.name.as_str())
                                        .unwrap_or(id.as_str());
                                    if ui.link(name).clicked() {
                                        navigate = Some(id.clone());
                                    }
                                }
                            });
                        });
                    ui.add_space(8.0);
                }
            });
        if let Some(id) = navigate {
            self.select_person(id);
            self.set_view(MainView::Profile);
        }
    }

    fn draw_duplicate_review(&mut self, ui: &mut egui::Ui, pal: Palette) {
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Duplicate comparison");
            ui.label(
                egui::RichText::new(
                    "Compare two people, review what will move, then merge one record into the other. Conflicting family-link details block the merge until they are resolved.",
                )
                .color(pal.muted),
            );
        });
        if self.people.len() < 2 {
            ui.label("Add or import at least two people to compare records.");
            return;
        }
        if self
            .merge_keep
            .as_ref()
            .is_none_or(|id| !self.people.iter().any(|p| &p.id == id))
        {
            self.merge_keep = self.people.first().map(|person| person.id.clone());
        }
        if self
            .merge_duplicate
            .as_ref()
            .is_none_or(|id| !self.people.iter().any(|p| &p.id == id))
            || self.merge_duplicate == self.merge_keep
        {
            self.merge_duplicate = self
                .people
                .iter()
                .find(|person| Some(&person.id) != self.merge_keep.as_ref())
                .map(|person| person.id.clone());
        }
        let mut keep_changed = false;
        let mut duplicate_changed = false;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("duplicate_keep_person")
                .selected_text(
                    self.merge_keep
                        .as_ref()
                        .and_then(|id| self.people.iter().find(|p| &p.id == id))
                        .map(|p| format!("{} ({})", p.name, p.id))
                        .unwrap_or_else(|| "Choose kept person".into()),
                )
                .show_ui(ui, |ui| {
                    for person in &self.people {
                        keep_changed |= ui
                            .selectable_value(
                                &mut self.merge_keep,
                                Some(person.id.clone()),
                                format!("{} ({})", person.name, person.id),
                            )
                            .changed();
                    }
                });
            ui.label("keeps this record");
            egui::ComboBox::from_id_salt("duplicate_merge_person")
                .selected_text(
                    self.merge_duplicate
                        .as_ref()
                        .and_then(|id| self.people.iter().find(|p| &p.id == id))
                        .map(|p| format!("{} ({})", p.name, p.id))
                        .unwrap_or_else(|| "Choose duplicate".into()),
                )
                .show_ui(ui, |ui| {
                    for person in &self.people {
                        duplicate_changed |= ui
                            .selectable_value(
                                &mut self.merge_duplicate,
                                Some(person.id.clone()),
                                format!("{} ({})", person.name, person.id),
                            )
                            .changed();
                    }
                });
            ui.label("merges into it");
        });
        if keep_changed && self.merge_keep == self.merge_duplicate {
            self.merge_duplicate = self
                .people
                .iter()
                .find(|person| Some(&person.id) != self.merge_keep.as_ref())
                .map(|person| person.id.clone());
        } else if duplicate_changed && self.merge_keep == self.merge_duplicate {
            self.merge_keep = self
                .people
                .iter()
                .find(|person| Some(&person.id) != self.merge_duplicate.as_ref())
                .map(|person| person.id.clone());
        }
        if keep_changed || duplicate_changed {
            self.pending_person_merge = None;
        }
        let (Some(keep_id), Some(merge_id)) = (&self.merge_keep, &self.merge_duplicate) else {
            return;
        };
        if keep_id == merge_id {
            ui.label("Choose two different people.");
            return;
        }
        let preview = self
            .store
            .as_ref()
            .and_then(|store| store.preview_person_merge(keep_id, merge_id).ok());
        let Some(preview) = preview else {
            ui.label("Could not load these people for comparison.");
            return;
        };
        ui.add_space(10.0);
        ui.columns(2, |columns| {
            for (column, person) in columns.iter_mut().zip([&preview.keep, &preview.merge]) {
                card_frame(pal).show(column, |ui| {
                    ui.set_width(ui.available_width());
                    ui.heading(format!("{} ({})", person.name, person.id));
                    for (label, value) in [
                        ("Sex", person.sex.as_deref().unwrap_or("—")),
                        ("Birth date", person.birth_date.as_deref().unwrap_or("—")),
                        ("Birth place", person.birth_place.as_deref().unwrap_or("—")),
                        ("Death date", person.death_date.as_deref().unwrap_or("—")),
                        ("Death place", person.death_place.as_deref().unwrap_or("—")),
                        ("Notes", person.notes.as_deref().unwrap_or("—")),
                    ] {
                        ui.label(format!("{label}: {value}"));
                    }
                    ui.label(format!(
                        "Aliases: {}",
                        if person.aliases.is_empty() {
                            "—".into()
                        } else {
                            person.aliases.join(", ")
                        }
                    ));
                });
            }
        });
        ui.add_space(10.0);
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Merge preview");
            if preview.fill_fields.is_empty() {
                ui.label("No profile fields will be filled from the duplicate.");
            } else {
                ui.label(format!("Fill missing kept-record fields: {}", preview.fill_fields.join(", ")));
            }
            ui.label(if preview.combine_notes { "Append the duplicate's notes to the kept record." } else { "Keep the existing notes." });
            ui.label(format!("Aliases carried over: {} · Family links moved: {} · Identical links coalesced: {} · Relationship citations retained: {}", preview.merge.aliases.len() + 1, preview.relationship_moves, preview.relationship_coalesces, preview.relationship_citations));
            ui.label(format!("Facts moved: {} · Fact citations retained: {} · Events moved: {} · Research tasks moved: {} · Media links moved: {}", preview.facts, preview.fact_citations, preview.events, preview.research_items, preview.media_links));
            if !preview.blockers.is_empty() {
                ui.add_space(6.0);
                ui.strong("Resolve these conflicts before merging:");
                for blocker in &preview.blockers {
                    ui.label(egui::RichText::new(blocker).color(pal.accent_deep));
                }
            }
        });
        if let Some((pending_keep, pending_merge)) = self.pending_person_merge.clone() {
            ui.add_space(10.0);
            egui::Frame::new().fill(pal.accent_tint).corner_radius(8).inner_margin(12).show(ui, |ui| {
                ui.strong(format!("Merge {} into {}?", preview.merge.name, preview.keep.name));
                ui.label("The duplicate record will be removed after its fields, relationships, citations, events, tasks, and media links move to the kept person. This action can be undone from Recent edits.");
                ui.horizontal(|ui| {
                    if ui.button("Confirm merge").clicked() {
                        self.commit_person_merge(&pending_keep, &pending_merge);
                    }
                    if ui.button("Cancel").clicked() {
                        self.pending_person_merge = None;
                    }
                });
            });
        } else if preview.blockers.is_empty() {
            if ui
                .button(format!(
                    "Review merge of {} into {}…",
                    preview.merge.name, preview.keep.name
                ))
                .clicked()
            {
                self.pending_person_merge = Some((keep_id.clone(), merge_id.clone()));
            }
        }
    }

    fn draw_database_health(&mut self, ui: &mut egui::Ui, pal: Palette) {
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Database validation");
            ui.label(
                egui::RichText::new(
                    "Check SQLite storage and foreign-key references. Safe reference repair takes a full backup first; it only clears broken links or removes rows whose required record is missing.",
                )
                .color(pal.muted),
            );
        });
        if self.store.is_none() {
            ui.label("Open a database to validate it.");
            return;
        }
        ui.add_space(10.0);
        if ui.button("Scan database").clicked() {
            self.database_validation_report = self
                .store
                .as_ref()
                .and_then(|store| store.validate_database().ok());
            self.pending_database_repair = false;
        }
        let Some(report) = self.database_validation_report.clone() else {
            ui.label("Run a scan to check the current database.");
            return;
        };
        ui.add_space(8.0);
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("SQLite integrity");
            for message in &report.integrity_messages {
                ui.label(message);
            }
            if report.integrity_messages == ["ok"] {
                ui.label("No SQLite page or index errors found.");
            }
        });
        ui.add_space(8.0);
        if report.foreign_key_violations.is_empty() {
            card_frame(pal).show(ui, |ui| {
                ui.label("No broken foreign-key references found.");
            });
            return;
        }
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        for violation in &report.foreign_key_violations {
            *counts.entry(violation.table.clone()).or_default() += 1;
        }
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(format!(
                "{} broken reference(s)",
                report.foreign_key_violations.len()
            ));
            for (table, count) in &counts {
                ui.label(format!("{table}: {count}"));
            }
            ui.add_space(4.0);
            for violation in report.foreign_key_violations.iter().take(12) {
                ui.label(format!(
                    "{} row {:?} refers to a missing {} record",
                    violation.table, violation.rowid, violation.parent_table
                ));
            }
            if report.foreign_key_violations.len() > 12 {
                ui.label(format!(
                    "and {} more",
                    report.foreign_key_violations.len() - 12
                ));
            }
        });
        let supported = [
            "alias",
            "parent_child",
            "parent_child_source",
            "event",
            "fact",
            "fact_source",
            "fact_place",
            "research_item",
            "source",
            "collection",
            "media",
            "media_person",
        ];
        let can_repair = report.integrity_messages == ["ok"]
            && report
                .foreign_key_violations
                .iter()
                .all(|violation| supported.contains(&violation.table.as_str()));
        if !can_repair {
            ui.label(
                egui::RichText::new(
                    "Automatic repair is unavailable for this report. Create a backup and use database recovery if storage integrity failed.",
                )
                .color(pal.accent_deep),
            );
            return;
        }
        ui.add_space(8.0);
        if self.pending_database_repair {
            egui::Frame::new()
                .fill(pal.accent_tint)
                .corner_radius(8)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.strong("Back up and repair these references?");
                    ui.label("Echelon first saves a full SQLite backup. Then it removes orphaned aliases, family links, facts, research tasks, media associations, and citations, and clears optional links to missing sources, repositories, collections, or people. If validation still fails, all repair changes roll back and the backup remains available.");
                    ui.horizontal(|ui| {
                        if ui.button("Confirm backup and repair").clicked() {
                            let result = self
                                .store
                                .as_mut()
                                .ok_or_else(|| "No database is open.".to_owned())
                                .and_then(|store| {
                                    store
                                        .repair_database_references()
                                        .map_err(|error| error.to_string())
                                });
                            self.pending_database_repair = false;
                            match result {
                                Ok(backup) => {
                                    self.database_validation_report = self
                                        .store
                                        .as_ref()
                                        .and_then(|store| store.validate_database().ok());
                                    self.notice = format!(
                                        "Database repair completed. Pre-repair backup saved to {}.",
                                        backup.display()
                                    );
                                }
                                Err(error) => {
                                    self.database_validation_report = self
                                        .store
                                        .as_ref()
                                        .and_then(|store| store.validate_database().ok());
                                    self.notice = format!("Database repair stopped: {error}");
                                }
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_database_repair = false;
                        }
                    });
                });
        } else if ui.button("Back up and repair references…").clicked() {
            self.pending_database_repair = true;
        }
    }

    fn load_place_entries(&self) -> Vec<PlaceEntry> {
        let Some(store) = self.store.as_ref() else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        let mut coordinate_by_place = std::collections::HashMap::new();
        for person in &self.people {
            for (label, date, place) in [
                (
                    "Birth",
                    person.birth_date.as_ref(),
                    person.birth_place.as_ref(),
                ),
                (
                    "Death",
                    person.death_date.as_ref(),
                    person.death_place.as_ref(),
                ),
            ] {
                if let Some(place) = place.as_deref().filter(|place| !place.trim().is_empty()) {
                    entries.push(PlaceEntry {
                        place: place.trim().to_owned(),
                        person_id: person.id.clone(),
                        description: label.to_owned(),
                        date: date.cloned(),
                        coordinates: None,
                    });
                }
            }
            for fact in store.load_facts(&person.id).unwrap_or_default() {
                let coordinates = fact
                    .structured_place
                    .as_ref()
                    .and_then(|place| Some((place.latitude?, place.longitude?)));
                let structured_label = fact.structured_place.as_ref().map(|place| {
                    [
                        place.locality.as_deref(),
                        place.region.as_deref(),
                        place.country.as_deref(),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|part| !part.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
                });
                let place = fact
                    .place
                    .as_deref()
                    .filter(|place| !place.trim().is_empty())
                    .map(str::trim)
                    .or_else(|| {
                        structured_label
                            .as_deref()
                            .filter(|label| !label.trim().is_empty())
                    });
                if let Some(place) = place {
                    if let Some(coordinates) = coordinates {
                        coordinate_by_place
                            .entry(place.to_lowercase())
                            .or_insert(coordinates);
                    }
                    entries.push(PlaceEntry {
                        place: place.to_owned(),
                        person_id: person.id.clone(),
                        description: fact.kind,
                        date: fact.date,
                        coordinates,
                    });
                }
            }
        }
        for event in store.load_events().unwrap_or_default() {
            if let Some(place) = event
                .place
                .as_deref()
                .filter(|place| !place.trim().is_empty())
            {
                entries.push(PlaceEntry {
                    place: place.trim().to_owned(),
                    person_id: event.person,
                    description: event.kind,
                    date: event.date,
                    coordinates: coordinate_by_place
                        .get(&place.trim().to_lowercase())
                        .copied(),
                });
            }
        }
        for entry in &mut entries {
            if entry.coordinates.is_none() {
                entry.coordinates = coordinate_by_place
                    .get(&entry.place.to_lowercase())
                    .copied();
            }
        }
        entries
    }

    fn draw_places_view(&mut self, ui: &mut egui::Ui, pal: Palette) {
        if self.places_cache.is_none() {
            self.places_cache = Some(self.load_place_entries());
        }
        let entries = self.places_cache.as_ref().cloned().unwrap_or_default();
        let query = self.place_query.trim().to_lowercase();
        let mut groups: std::collections::BTreeMap<String, (String, Vec<PlaceEntry>)> =
            std::collections::BTreeMap::new();
        for entry in entries
            .into_iter()
            .filter(|entry| query.is_empty() || entry.place.to_lowercase().contains(&query))
        {
            groups
                .entry(entry.place.to_lowercase())
                .or_insert_with(|| (entry.place.clone(), Vec::new()))
                .1
                .push(entry);
        }
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Places");
            ui.label(
                egui::RichText::new(
                    "Browse places in vital records, events, and facts. Original place wording is preserved.",
                )
                .color(pal.muted),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.place_query)
                    .hint_text("Filter recorded places")
                    .desired_width(260.0),
            );
        });
        let map_entries: Vec<_> = groups
            .values()
            .flat_map(|(_, entries)| entries.iter())
            .filter_map(|entry| entry.coordinates.map(|coordinates| (entry, coordinates)))
            .collect();
        if map_entries.is_empty() {
            ui.label(
                egui::RichText::new(
                    "No places with coordinates match. Structured coordinates on facts appear on this local map.",
                )
                .color(pal.muted),
            );
        } else {
            let width = ui.available_width().max(260.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 280.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::CornerRadius::same(8), pal.card);
            let min_lat = map_entries
                .iter()
                .map(|(_, (latitude, _))| *latitude)
                .fold(f64::INFINITY, f64::min);
            let max_lat = map_entries
                .iter()
                .map(|(_, (latitude, _))| *latitude)
                .fold(f64::NEG_INFINITY, f64::max);
            let min_lon = map_entries
                .iter()
                .map(|(_, (_, longitude))| *longitude)
                .fold(f64::INFINITY, f64::min);
            let max_lon = map_entries
                .iter()
                .map(|(_, (_, longitude))| *longitude)
                .fold(f64::NEG_INFINITY, f64::max);
            let lat_span = max_lat - min_lat;
            let lon_span = max_lon - min_lon;
            let mut navigate = None;
            for (index, (entry, (latitude, longitude))) in map_entries.iter().enumerate() {
                let lat_fraction = if lat_span.abs() < 0.000_001 {
                    0.5
                } else {
                    (latitude - min_lat) / lat_span
                };
                let lon_fraction = if lon_span.abs() < 0.000_001 {
                    0.5
                } else {
                    (longitude - min_lon) / lon_span
                };
                let point = egui::pos2(
                    rect.left() + 26.0 + lon_fraction as f32 * (rect.width() - 52.0),
                    rect.bottom() - 26.0 - lat_fraction as f32 * (rect.height() - 52.0),
                );
                let marker = egui::Rect::from_center_size(point, egui::vec2(18.0, 18.0));
                let response = ui.interact(
                    marker,
                    ui.id()
                        .with(("place_marker", index, &entry.person_id, &entry.place)),
                    egui::Sense::click(),
                );
                painter.circle_filled(
                    point,
                    5.5,
                    if response.hovered() {
                        pal.accent
                    } else {
                        pal.accent_deep
                    },
                );
                let clicked = response.clicked();
                if response.hovered() {
                    response.on_hover_text(format!("{} · {}", entry.place, entry.description));
                }
                if clicked {
                    navigate = Some(entry.person_id.clone());
                }
            }
            if let Some(id) = navigate {
                self.select_person(id);
                self.set_view(MainView::Profile);
            }
        }
        let mut navigate = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (place, records) in groups.values() {
                ui.collapsing(format!("{place} · {} record(s)", records.len()), |ui| {
                    for record in records {
                        let name = self
                            .people
                            .iter()
                            .find(|person| person.id == record.person_id)
                            .map(|person| person.name.as_str())
                            .unwrap_or("Unknown person");
                        let date = record
                            .date
                            .as_deref()
                            .filter(|date| !date.trim().is_empty())
                            .map(|date| format!(" · {date}"))
                            .unwrap_or_default();
                        if ui
                            .link(format!("{} · {}{}", record.description, name, date))
                            .clicked()
                        {
                            navigate = Some(record.person_id.clone());
                        }
                    }
                });
            }
        });
        if let Some(id) = navigate {
            self.select_person(id);
            self.set_view(MainView::Profile);
        }
    }

    fn commit_person_merge(&mut self, keep_id: &str, merge_id: &str) {
        let keep_name = self
            .people
            .iter()
            .find(|person| person.id == keep_id)
            .map(|person| person.name.clone())
            .unwrap_or_else(|| keep_id.to_owned());
        let merge_name = self
            .people
            .iter()
            .find(|person| person.id == merge_id)
            .map(|person| person.name.clone())
            .unwrap_or_else(|| merge_id.to_owned());
        let result = self
            .store
            .as_mut()
            .ok_or_else(|| "No database is open.".to_owned())
            .and_then(|store| {
                store
                    .merge_person(keep_id, merge_id)
                    .map_err(|error| error.to_string())
            });
        match result {
            Ok(()) => {
                self.pending_person_merge = None;
                let Some(store) = self.store.as_ref() else {
                    return;
                };
                match (
                    store.load_people(),
                    store.all_links(),
                    store.load_marriages(),
                ) {
                    (Ok(people), Ok(links), Ok(marriages)) => {
                        self.people = people;
                        self.links = links;
                        self.marriages = marriages;
                        self.recent_people.retain(|id| id != merge_id);
                        if self.selected_id.as_deref() == Some(merge_id) {
                            self.selected_id = Some(keep_id.to_owned());
                        }
                        self.merge_keep = Some(keep_id.to_owned());
                        self.merge_duplicate = None;
                        self.pending_person_merge = None;
                        self.invalidate_views();
                        self.notice = format!(
                            "Merged {} into {}. You can undo this from Recent edits.",
                            merge_name, keep_name
                        );
                    }
                    (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                        self.notice =
                            format!("Merge was saved, but reloading the database failed: {error}");
                    }
                }
            }
            Err(error) => self.notice = format!("Could not merge these people: {error}"),
        }
    }

    fn draw_research_queue(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(store) = self.store.as_ref() else {
            ui.label("Open a database to see its research queue.");
            return;
        };
        let items = store.load_all_research_items().unwrap_or_default();
        let sources = store.load_sources().unwrap_or_default();
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Research queue");
            ui.label(
                egui::RichText::new(
                    "Every open research question across the whole tree, by priority and due \
                     date. Add questions from a person's Research tab; set priority, a due \
                     date, a place, a related person, or a source here.",
                )
                .color(pal.muted),
            );
        });
        ui.add_space(12.0);
        let (open, done): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| !item.done);
        let mut navigate = None;
        let mut toggle = None;
        let mut save_details = None;
        let mut save_note = None;
        let mut remove = None;
        if open.is_empty() {
            card_frame(pal).show(ui, |ui| {
                ui.label("No open research questions. Add one from a person's Research tab.");
            });
        }
        egui::ScrollArea::vertical()
            .id_salt("research_queue_list")
            .show(ui, |ui| {
                for item in &open {
                    self.draw_research_queue_item(
                        ui,
                        pal,
                        item,
                        &sources,
                        &mut navigate,
                        &mut toggle,
                        &mut save_details,
                        &mut save_note,
                        &mut remove,
                    );
                    ui.add_space(8.0);
                }
                if !done.is_empty() {
                    ui.add_space(6.0);
                    ui.checkbox(
                        &mut self.research_queue_show_done,
                        format!(
                            "Show {} completed item{}",
                            done.len(),
                            if done.len() == 1 { "" } else { "s" }
                        ),
                    );
                    if self.research_queue_show_done {
                        for item in &done {
                            self.draw_research_queue_item(
                                ui,
                                pal,
                                item,
                                &sources,
                                &mut navigate,
                                &mut toggle,
                                &mut save_details,
                                &mut save_note,
                                &mut remove,
                            );
                            ui.add_space(8.0);
                        }
                    }
                }
            });
        if let Some(id) = navigate {
            self.select_person(id);
            self.set_view(MainView::Profile);
        }
        if let Some(store) = self.store.as_mut() {
            if let Some((id, done)) = toggle {
                match store.set_research_item_done(&id, done) {
                    Ok(()) => {
                        self.notice = if done {
                            "Research item completed."
                        } else {
                            "Research item reopened."
                        }
                        .into()
                    }
                    Err(error) => self.notice = format!("Could not update research item: {error}"),
                }
            }
            if let Some(id) = save_details {
                match store.set_research_item_details(
                    &id,
                    Some(&self.research_detail_priority),
                    Some(&self.research_detail_due_date),
                    self.research_detail_related_person.as_deref(),
                    Some(&self.research_detail_place),
                    self.research_detail_source_id.as_deref(),
                ) {
                    Ok(()) => {
                        self.editing_research_details = None;
                        self.notice = "Research item updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update research item: {error}"),
                }
            }
            if let Some(id) = save_note {
                let note = self.research_detail_completion_note.clone();
                match store.set_research_item_completion_note(
                    &id,
                    Some(&note)
                        .filter(|note| !note.trim().is_empty())
                        .map(String::as_str),
                ) {
                    Ok(()) => self.notice = "Completion note saved.".into(),
                    Err(error) => self.notice = format!("Could not save completion note: {error}"),
                }
            }
            if let Some(id) = remove {
                match store.delete_research_item(&id) {
                    Ok(()) => {
                        self.search_cache = None;
                        self.notice = "Research item removed.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove research item: {error}"),
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_research_queue_item(
        &mut self,
        ui: &mut egui::Ui,
        pal: Palette,
        item: &echelon::ResearchItem,
        sources: &[echelon::Source],
        navigate: &mut Option<String>,
        toggle: &mut Option<(String, bool)>,
        save_details: &mut Option<String>,
        save_note: &mut Option<String>,
        remove: &mut Option<String>,
    ) {
        let person_name = self
            .people
            .iter()
            .find(|p| p.id == item.person)
            .map(|p| p.name.as_str())
            .unwrap_or("Unknown");
        egui::Frame::new()
            .fill(pal.card)
            .corner_radius(8)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut done = item.done;
                    if ui.checkbox(&mut done, "").changed() {
                        *toggle = Some((item.id.clone(), done));
                    }
                    let text = egui::RichText::new(&item.text);
                    ui.label(if item.done {
                        text.strikethrough()
                    } else {
                        text
                    });
                    if let Some(priority) = item.priority.as_deref() {
                        let color = match priority {
                            "High" => pal.accent_deep,
                            "Medium" => pal.accent,
                            _ => pal.muted,
                        };
                        ui.label(egui::RichText::new(priority).small().color(color));
                    }
                    if let Some(due) = item.due_date.as_deref() {
                        ui.label(egui::RichText::new(format!("due {due}")).small());
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.small("Person:");
                    if ui.link(person_name).clicked() {
                        *navigate = Some(item.person.clone());
                    }
                    if let Some(related_id) = item.related_person.as_deref() {
                        let related_name = self
                            .people
                            .iter()
                            .find(|p| p.id == related_id)
                            .map(|p| p.name.as_str())
                            .unwrap_or("Unknown");
                        ui.small("· Related:");
                        if ui.link(related_name).clicked() {
                            *navigate = Some(related_id.to_owned());
                        }
                    }
                    if let Some(place) = item.place.as_deref() {
                        if !place.trim().is_empty() {
                            ui.small(format!("· {place}"));
                        }
                    }
                    if let Some(source) = item
                        .source_id
                        .as_deref()
                        .and_then(|id| sources.iter().find(|source| source.id == id))
                    {
                        ui.small(format!("· Source: {}", source.title));
                    }
                });
                if item.done {
                    if let Some(note) = item.completion_note.as_deref() {
                        if !note.trim().is_empty() {
                            ui.label(egui::RichText::new(note).italics().color(pal.muted));
                        }
                    }
                }
                ui.horizontal(|ui| {
                    if ui.small_button("Edit details").clicked() {
                        self.editing_research_details = Some(item.id.clone());
                        self.research_detail_priority = item.priority.clone().unwrap_or_default();
                        self.research_detail_due_date = item.due_date.clone().unwrap_or_default();
                        self.research_detail_place = item.place.clone().unwrap_or_default();
                        self.research_detail_related_person = item.related_person.clone();
                        self.research_detail_source_id = item.source_id.clone();
                        self.research_detail_completion_note =
                            item.completion_note.clone().unwrap_or_default();
                    }
                    if ui.small_button("Remove").clicked() {
                        *remove = Some(item.id.clone());
                    }
                });
                if self.editing_research_details.as_deref() == Some(item.id.as_str()) {
                    ui.separator();
                    priority_picker(
                        ui,
                        ("queue_priority", &item.id),
                        &mut self.research_detail_priority,
                    );
                    ui.horizontal(|ui| {
                        ui.label("Due date");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.research_detail_due_date)
                                .hint_text("YYYY-MM-DD (optional)"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Place");
                        ui.add(egui::TextEdit::singleline(&mut self.research_detail_place));
                    });
                    let excluded = std::iter::once(item.person.as_str()).collect();
                    person_picker(
                        ui,
                        ("queue_related_person", &item.id),
                        &self.people,
                        &excluded,
                        &mut self.research_detail_related_person,
                        &mut self.research_related_person_query,
                    );
                    source_picker(
                        ui,
                        ("queue_source", &item.id),
                        sources,
                        &mut self.research_detail_source_id,
                        &mut self.research_source_query,
                    );
                    if item.done {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.research_detail_completion_note)
                                .hint_text("Completion note")
                                .desired_rows(2)
                                .desired_width(ui.available_width()),
                        );
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            *save_details = Some(item.id.clone());
                            if item.done {
                                *save_note = Some(item.id.clone());
                            }
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_research_details = None;
                        }
                    });
                }
            });
    }

    fn draw_backups(&mut self, ui: &mut egui::Ui) -> Option<std::path::PathBuf> {
        let Some(store) = self.store.as_mut() else {
            ui.label("Open a database to see backups.");
            return None;
        };
        ui.label("Automatic copies before editing, every 15 minutes while making changes, and before imports or person deletions. The latest 10 are kept.");
        if ui.button("Back up now").clicked() {
            self.notice = match store.backup_now() {
                Ok(_) => "Backup saved.".into(),
                Err(error) => format!("Backup failed: {error}"),
            };
        }
        ui.small("Restore copy creates and opens a separate database. Your current file is kept.")
            .on_hover_text(store.backup_directory().display().to_string());
        let mut selected_backup = None;
        match store.backups() {
            Ok(backups) => {
                if backups.is_empty() {
                    ui.label("A backup will be created before your first change.");
                }
                for backup in backups {
                    let filename = backup.file_stem().unwrap_or_default().to_string_lossy();
                    let stamp = filename
                        .strip_prefix("echelon-backup-")
                        .unwrap_or(&filename);
                    ui.push_id(&backup, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(stamp.get(..19).unwrap_or(stamp).replace('_', " "))
                                .on_hover_text(backup.display().to_string());
                            if ui.button("Restore copy").clicked() {
                                selected_backup = Some(backup.clone());
                            }
                        });
                    });
                }
            }
            Err(error) => {
                ui.label(format!("Cannot list backups: {error}"));
            }
        }
        selected_backup
    }

    fn link_parent(&mut self, parent_id: &str) {
        self.invalidate_views();
        let Some(child_id) = self.selected_id.as_deref() else {
            self.notice = "Select a child first.".into();
            return;
        };
        let Some(store) = self.store.as_mut() else {
            self.notice = "Database unavailable. Nothing was saved.".into();
            return;
        };
        match store.add_parent_with_type(parent_id, child_id, &self.new_parent_relationship_type) {
            Ok(()) => {
                self.links.push((parent_id.to_owned(), child_id.to_owned()));
                self.selected_parent = None;
                self.new_parent_relationship_type = "Biological".into();
                self.notice = "Parent relationship saved.".into();
            }
            Err(error) => self.notice = format!("Relationship not saved: {error}"),
        }
    }

    /// Parents of `child`, derived from the in-memory link cache (no DB query),
    /// sorted by numeric person ID.
    fn cached_parents(&self, child: &str) -> Vec<String> {
        let mut ids: Vec<String> = self
            .links
            .iter()
            .filter(|(_, c)| c == child)
            .map(|(p, _)| p.clone())
            .collect();
        ids.sort_by_key(|id| person_id_num(id));
        ids
    }

    /// Children of `parent`, derived from the in-memory link cache (no DB query),
    /// sorted by numeric person ID.
    fn cached_children(&self, parent: &str) -> Vec<String> {
        let mut ids: Vec<String> = self
            .links
            .iter()
            .filter(|(p, _)| p == parent)
            .map(|(_, c)| c.clone())
            .collect();
        ids.sort_by_key(|id| person_id_num(id));
        ids
    }
    fn begin_edit(&mut self) {
        if let Some(person) = self
            .people
            .iter()
            .find(|p| Some(p.id.as_str()) == self.selected_id.as_deref())
        {
            self.editing_id = Some(person.id.clone());
            self.edit_name = person.name.clone();
            self.edit_place = person.birth_place.clone().unwrap_or_default();
            self.edit_sex = person.sex.clone().unwrap_or_default();
            self.edit_birth_date = person.birth_date.clone().unwrap_or_default();
            self.edit_death_date = person.death_date.clone().unwrap_or_default();
            self.edit_death_place = person.death_place.clone().unwrap_or_default();
        }
    }

    fn save_edit(&mut self) {
        self.invalidate_views();
        let (Some(store), Some(id)) = (self.store.as_mut(), self.editing_id.as_deref()) else {
            self.notice = "No editable person selected.".into();
            return;
        };
        match store.update_profile(
            id,
            &self.edit_name,
            Some(&self.edit_sex),
            Some(&self.edit_place),
            Some(&self.edit_birth_date),
            Some(&self.edit_death_date),
            Some(&self.edit_death_place),
        ) {
            Ok(updated) => {
                if let Some(person) = self.people.iter_mut().find(|p| p.id == updated.id) {
                    *person = updated;
                }
                self.editing_id = None;
                self.notice = "Changes saved to disk.".into();
            }
            Err(error) => self.notice = format!("Changes not saved: {error}"),
        }
    }

    fn confirm_unlink(&mut self) {
        self.invalidate_views();
        let Some((parent, child)) = self.pending_unlink.take() else {
            return;
        };
        let Some(store) = self.store.as_mut() else {
            self.notice = "Database unavailable. Nothing was changed.".into();
            return;
        };
        match store.remove_parent(&parent, &child) {
            Ok(()) => {
                self.links
                    .retain(|link| link != &(parent.clone(), child.clone()));
                self.notice = "Relationship removed.".into();
            }
            Err(error) => self.notice = format!("Relationship not removed: {error}"),
        }
    }

    fn confirm_delete(&mut self) {
        self.invalidate_views();
        let Some(id) = self.pending_delete.take() else {
            return;
        };
        let Some(store) = self.store.as_mut() else {
            self.notice = "Database unavailable. Nothing was changed.".into();
            return;
        };
        match store.delete_person(&id) {
            Ok(()) => {
                self.people.retain(|p| p.id != id);
                self.marriages
                    .retain(|m| m.person != id && m.partner.as_deref() != Some(id.as_str()));
                self.links
                    .retain(|(parent, child)| parent != &id && child != &id);
                if self.selected_id.as_deref() == Some(id.as_str()) {
                    self.selected_id = None;
                }
                self.editing_id = None;
                self.pending_unlink = None;
                self.notice = "Person deleted.".into();
            }
            Err(error) => self.notice = format!("Not deleted: {error}"),
        }
    }
    fn save_alias(&mut self) {
        self.invalidate_views();
        let (Some(store), Some(id)) = (self.store.as_mut(), self.selected_id.as_deref()) else {
            self.notice = "Select a person first.".into();
            return;
        };
        match store.add_alias(id, &self.new_alias) {
            Ok(()) => match store.load_people() {
                Ok(people) => {
                    self.people = people;
                    self.new_alias.clear();
                    self.notice = "Alternate name saved.".into();
                }
                Err(error) => self.notice = format!("Alias saved, but could not refresh: {error}"),
            },
            Err(error) => self.notice = format!("Alternate name not saved: {error}"),
        }
    }

    fn remove_alias(&mut self, value: &str) {
        self.invalidate_views();
        let (Some(store), Some(id)) = (self.store.as_mut(), self.selected_id.as_deref()) else {
            return;
        };
        match store.remove_alias(id, value) {
            Ok(()) => match store.load_people() {
                Ok(people) => {
                    self.people = people;
                    self.notice = "Alternate name removed.".into();
                }
                Err(error) => {
                    self.notice = format!("Alias removed, but could not refresh: {error}")
                }
            },
            Err(error) => self.notice = format!("Alternate name not removed: {error}"),
        }
    }
    fn switch_database(&mut self, path: &Path, create: bool) -> Result<(), String> {
        self.invalidate_views();
        if create && path.exists() {
            return Err(format!("File already exists: {}", path.display()));
        }
        let store = if create {
            Store::open(path)
        } else {
            Store::open_existing(path)
        }
        .map_err(|error| format!("Cannot open database: {error}"))?;
        let people = store
            .load_people()
            .map_err(|error| format!("Cannot load people: {error}"))?;
        let links = store
            .all_links()
            .map_err(|error| format!("Cannot load family: {error}"))?;
        let marriages = store
            .load_marriages()
            .map_err(|error| format!("Cannot load marriages: {error}"))?;
        self.marriages = marriages;
        self.spouse_form_for = None;
        self.parent_query_for = None;
        self.database_path = path
            .canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .display()
            .to_string();
        self.picker_dir = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        self.store = Some(store);
        self.people = people;
        self.notes_for = None;
        self.note_drafts.clear();
        self.search_cache = None;
        self.editing_research = None;
        self.editing_fact = None;
        self.fact_citing = None;
        self.research_for = None;
        self.research_drafts.clear();
        self.research_new.clear();
        self.recent_people.clear();
        self.people_filter = PeopleFilter::All;
        self.links = links;
        self.query.clear();
        self.selected_id = None;
        self.selected_parent = None;
        self.editing_id = None;
        self.pending_unlink = None;
        self.pending_delete = None;
        self.profile_tab = ProfileTab::Overview;
        self.new_name.clear();
        self.new_place.clear();
        self.new_sex.clear();
        self.new_alias.clear();
        if create {
            self.picker_new_name.clear();
        }
        self.notice = format!("Opened database: {} people.", self.people.len());
        self.remember_database();
        Ok(())
    }

    fn remember_database(&mut self) {
        if self.store.is_none() {
            return;
        }
        let current = Path::new(&self.database_path)
            .canonicalize()
            .unwrap_or_else(|_| std::path::PathBuf::from(&self.database_path));
        self.recent_databases.retain(|path| path != &current);
        self.recent_databases.insert(0, current.clone());
        self.recent_databases.truncate(4);
        if let Some(settings) = &self.settings_path {
            let result = save_last_database(settings, &current).and_then(|()| {
                save_recent_databases(
                    &settings.with_file_name("recent-databases.txt"),
                    &self.recent_databases,
                )
            });
            if let Err(error) = result {
                self.notice = format!(
                    "Database opened, but recent database settings could not be saved: {error}"
                );
            }
        }
    }

    fn stage_gedcom_import(&mut self, path: &Path) {
        let result = std::fs::read_to_string(path)
            .map_err(|error| format!("Cannot read file: {error}"))
            .and_then(|text| {
                echelon::gedcom::parse(&text)
                    .map_err(|error| format!("Not a usable GEDCOM: {error}"))
            });
        match result {
            Ok(tree) => {
                let preview = gedcom_import_preview(&tree, &self.people);
                self.import_selection = tree
                    .people
                    .iter()
                    .map(|person| {
                        (
                            person.xref.clone(),
                            !preview.duplicate_xrefs.contains(&person.xref),
                        )
                    })
                    .collect();
                self.pending_import_preview = Some(preview);
                self.pending_import_tree = Some(tree);
                self.pending_import = Some(path.to_path_buf());
            }
            Err(error) => self.notice = error,
        }
    }

    fn import_gedcom_tree(
        &mut self,
        path: &Path,
        tree: &echelon::gedcom::GedcomTree,
    ) -> Result<(), String> {
        self.invalidate_views();
        let keep: std::collections::HashSet<String> = tree
            .people
            .iter()
            .map(|person| person.xref.clone())
            .filter(|xref| self.import_selection.get(xref).copied().unwrap_or(true))
            .collect();
        let skipped = tree.people.len() - keep.len();
        let Some(store) = self.store.as_mut() else {
            return Err("No database is open to import into.".into());
        };
        let opaque_record_count = tree.opaque_records.len();
        let count = store
            .import_gedcom_selected(tree, &keep)
            .map_err(|error| format!("Import failed (nothing changed): {error}"))?;
        self.people = store
            .load_people()
            .map_err(|error| format!("Imported, but reload failed: {error}"))?;
        self.links = store
            .all_links()
            .map_err(|error| format!("Imported, but reload failed: {error}"))?;
        self.marriages = store
            .load_marriages()
            .map_err(|error| format!("Imported, but marriage reload failed: {error}"))?;
        self.spouse_form_for = None;
        self.query.clear();
        self.selected_id = None;
        self.selected_parent = None;
        self.editing_id = None;
        let skipped_note = if skipped > 0 {
            format!(" Skipped {skipped} unselected person/people from the file.")
        } else {
            String::new()
        };
        self.notice = format!(
            "Imported {count} people from {}. Database now holds {} people.{skipped_note} Preserved {opaque_record_count} unsupported top-level record(s) for re-export. Unrecognized subordinate tags in supported records are not retained; links from preserved records to imported records may need review because Echelon assigns new IDs.",
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            self.people.len()
        );
        self.import_selection.clear();
        Ok(())
    }

    /// Write the current in-memory people and links out as a GEDCOM file.
    fn export_gedcom_file(&mut self, path: &Path) -> Result<(), String> {
        let store = self
            .store
            .as_ref()
            .ok_or("No database is open to export.")?;
        let events = store
            .load_events()
            .map_err(|error| format!("Cannot load events: {error}"))?;
        let sources = store
            .load_sources()
            .map_err(|error| format!("Cannot load sources: {error}"))?;
        let facts = self
            .people
            .iter()
            .map(|person| store.load_facts(&person.id))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Cannot load facts: {error}"))?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        let repositories = store
            .load_repositories()
            .map_err(|error| format!("Cannot load repositories: {error}"))?;
        let collections = store
            .load_collections()
            .map_err(|error| format!("Cannot load collections: {error}"))?;
        let opaque_records = store
            .load_gedcom_opaque_records()
            .map_err(|error| format!("Cannot load preserved GEDCOM records: {error}"))?;
        let relationship_types = self
            .links
            .iter()
            .map(|(parent, child)| {
                store
                    .relationship_type(parent, child)
                    .map(|kind| (parent.clone(), child.clone(), kind))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Cannot check relationship types before export: {error}"))?;
        let mixed_relationship_count =
            echelon::gedcom::mixed_relationship_types(&self.links, &relationship_types).len();
        if mixed_relationship_count > 0 {
            return Err(format!(
                "GEDCOM export stopped: {mixed_relationship_count} child/parent link(s) have a different recorded relationship type from their other parent in the same family (for example biological with one parent, adoptive with the other). The current export path can only record one type per child/family link. The database was not changed."
            ));
        }
        let media = store
            .load_media()
            .map_err(|error| format!("Cannot load media: {error}"))?;
        let options = echelon::gedcom::GedcomExportOptions {
            exclude_people_without_death_date: self.export_exclude_undated_deaths,
            include_private_notes: self.export_include_private_notes,
            include_opaque_records: self.export_include_opaque_records,
        };
        let exported_people = self
            .people
            .iter()
            .filter(|person| {
                !options.exclude_people_without_death_date
                    || person
                        .death_date
                        .as_deref()
                        .is_some_and(|date| !date.trim().is_empty())
            })
            .count();
        let text = echelon::gedcom::write_with_options(
            &self.people,
            &self.links,
            &self.marriages,
            &events,
            &sources,
            &repositories,
            &collections,
            &media,
            &relationship_types,
            &facts,
            &opaque_records,
            &options,
        );
        std::fs::write(path, text).map_err(|error| format!("Cannot write file: {error}"))?;
        self.notice = format!(
            "Exported {} people, {} events and {} sources to {}.",
            exported_people,
            events.len(),
            sources.len(),
            path.display()
        );
        Ok(())
    }

    fn export_tree_svg(&mut self, path: &Path, focus: &str) -> Result<(), String> {
        let lay = self.build_tree_layout(focus, self.tree_mode);
        if lay.nodes.is_empty() {
            return Err("There is no family tree to export.".into());
        }
        if self.tree_mode == TreeDisplayMode::Fan {
            return self.export_fan_tree_svg(path, focus, &lay);
        }
        let count = lay.nodes.len();
        let (svg, _, _) = self.build_rectangular_tree_svg(focus, &lay);
        std::fs::write(path, svg).map_err(|error| format!("Cannot write SVG: {error}"))?;
        self.notice = format!(
            "Exported {count} family tree members to {}.",
            path.display()
        );
        Ok(())
    }

    /// Rasterize the current tree chart (whichever mode is selected) to a PNG
    /// at twice the SVG's logical size, for a crisp bitmap export alongside
    /// the scalable SVG.
    fn export_tree_png(&mut self, path: &Path, focus: &str) -> Result<(), String> {
        let lay = self.build_tree_layout(focus, self.tree_mode);
        if lay.nodes.is_empty() {
            return Err("There is no family tree to export.".into());
        }
        let count = lay.nodes.len();
        let (svg, width, height) = if self.tree_mode == TreeDisplayMode::Fan {
            self.build_fan_tree_svg(focus, &lay)
        } else {
            self.build_rectangular_tree_svg(focus, &lay)
        };
        rasterize_svg_to_png(&svg, width, height, path)?;
        self.notice = format!(
            "Exported {count} family tree members to {}.",
            path.display()
        );
        Ok(())
    }

    /// Builds the rectangular (ancestor/descendant/hourglass/family-group)
    /// tree chart as an SVG document, returning it with its logical pixel
    /// width and height.
    fn build_rectangular_tree_svg(
        &self,
        focus: &str,
        lay: &echelon::tree::Layout,
    ) -> (String, f64, f64) {
        let pal = Palette::by_name(&self.theme_name);
        let (col_w, row_h, box_w, box_h, pad) =
            (210.0_f64, 66.0_f64, 182.0_f64, 50.0_f64, 16.0_f64);
        let min_col = lay.nodes.iter().map(|n| n.col).min().unwrap_or(0);
        let max_col = lay.nodes.iter().map(|n| n.col).max().unwrap_or(0);
        let min_row = lay
            .nodes
            .iter()
            .map(|n| n.row)
            .fold(f64::INFINITY, f64::min);
        let max_row = lay
            .nodes
            .iter()
            .map(|n| n.row)
            .fold(f64::NEG_INFINITY, f64::max);
        let width = (max_col - min_col) as f64 * col_w + box_w + pad * 2.0;
        let height = (max_row - min_row) * row_h + box_h + pad * 2.0;
        let pos = |col: i32, row: f64| {
            (
                pad + (max_col - col) as f64 * col_w,
                pad + (row - min_row) * row_h,
            )
        };
        let nodes: std::collections::HashMap<&str, (i32, f64)> = lay
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), (n.col, n.row)))
            .collect();
        let relationship_labels = self.tree_relationship_labels(lay);
        let rgb = |c: egui::Color32| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            rgb(pal.parchment)
        );
        for edge in &lay.edges {
            if let (Some(&(pc, pr)), Some(&(cc, cr))) = (
                nodes.get(edge.parent.as_str()),
                nodes.get(edge.child.as_str()),
            ) {
                let (px, py) = pos(pc, pr);
                let (cx, cy) = pos(cc, cr);
                let (left, right) = if px <= cx {
                    ((px, py), (cx, cy))
                } else {
                    ((cx, cy), (px, py))
                };
                let from_x = left.0 + box_w;
                let from_y = left.1 + box_h / 2.0;
                let to_x = right.0;
                let to_y = right.1 + box_h / 2.0;
                let mid_x = (from_x + to_x) / 2.0;
                svg.push_str(&format!("<path d=\"M {from_x:.1} {from_y:.1} H {mid_x:.1} V {to_y:.1} H {to_x:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"/>\n", rgb(pal.hairline)));
                if let Some(label) =
                    relationship_labels.get(&(edge.parent.clone(), edge.child.clone()))
                {
                    svg.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"10\" fill=\"{}\">{}</text>\n", mid_x + 3.0, (from_y + to_y) / 2.0 - 3.0, rgb(pal.muted), xml_escape(label)));
                }
            }
        }
        for node in &lay.nodes {
            let (x, y) = pos(node.col, node.row);
            let focused = node.id == focus;
            let fill = if focused { pal.accent } else { pal.card };
            let text = if focused { pal.on_accent } else { pal.ink };
            let secondary = if focused { pal.on_accent } else { pal.muted };
            let (name, years) = self
                .people
                .iter()
                .find(|p| p.id == node.id)
                .map(|p| (p.name.clone(), short_years(p)))
                .unwrap_or_else(|| (node.id.clone(), String::new()));
            let name = truncate(&name, 22);
            let sub = if years.is_empty() {
                node.id.clone()
            } else {
                format!("{} · {years}", node.id)
            };
            svg.push_str(&format!("<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{box_w:.0}\" height=\"{box_h:.0}\" rx=\"8\" fill=\"{}\" stroke=\"{}\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"{}\">{}</text>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"sans-serif\" font-size=\"11\" fill=\"{}\">{}</text>\n", rgb(fill), rgb(pal.hairline), x + 10.0, y + 20.0, rgb(text), xml_escape(&name), x + 10.0, y + 40.0, rgb(secondary), xml_escape(&truncate(&sub, 26))));
        }
        svg.push_str("</svg>\n");
        (svg, width, height)
    }

    fn export_family_group_html(&mut self, path: &Path, focus: &str) -> Result<(), String> {
        let store = self
            .store
            .as_ref()
            .ok_or("No database is open to export.")?;
        let people = store
            .load_people()
            .map_err(|e| format!("Cannot load people: {e}"))?;
        let relationships = store
            .load_relationships()
            .map_err(|e| format!("Cannot load relationships: {e}"))?;
        let events = store
            .load_events()
            .map_err(|e| format!("Cannot load events: {e}"))?;
        let sources = store
            .load_sources()
            .map_err(|e| format!("Cannot load sources: {e}"))?;
        let person = people
            .iter()
            .find(|p| p.id == focus)
            .ok_or("Selected person no longer exists.")?;
        let mut member_ids = std::collections::BTreeSet::from([focus.to_owned()]);
        for relation in &relationships {
            if relation.child == focus {
                member_ids.insert(relation.parent.clone());
            }
            if relation.parent == focus {
                member_ids.insert(relation.child.clone());
            }
        }
        for event in &events {
            if event.person == focus {
                if let Some(partner) = &event.partner {
                    member_ids.insert(partner.clone());
                }
            }
            if event.partner.as_deref() == Some(focus) {
                member_ids.insert(event.person.clone());
            }
        }
        member_ids.retain(|id| self.report_person_is_retained(&people, focus, id));
        let display = |id: &str| {
            people
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| id.to_owned())
        };
        let mut html = report_html_head("Family group sheet", self.report_page_size);
        html.push_str(&format!("<h1>Family group sheet: {}</h1><p class=\"muted\">Prepared from the Echelon database · Person ID {}</p><h2>Selected person</h2><p><b>{}</b> · {} · Born: {} at {} · Died: {} at {}</p>", xml_escape(&person.name), xml_escape(&person.id), xml_escape(&person.name), xml_escape(person.sex.as_deref().unwrap_or("Sex not recorded")), xml_escape(person.birth_date.as_deref().unwrap_or("Date not recorded")), xml_escape(person.birth_place.as_deref().unwrap_or("Place not recorded")), xml_escape(person.death_date.as_deref().unwrap_or("Date not recorded")), xml_escape(person.death_place.as_deref().unwrap_or("Place not recorded"))));
        html.push_str("<h2>Immediate family</h2><table><thead><tr><th>Person</th><th>Relationship</th><th>Dates and places</th><th>Sources</th></tr></thead><tbody>");
        for relation in &relationships {
            let (id, role) = if relation.child == focus {
                (
                    &relation.parent,
                    format!("Parent · {}", relation.relationship_type),
                )
            } else if relation.parent == focus {
                (
                    &relation.child,
                    format!("Child · {}", relation.relationship_type),
                )
            } else {
                continue;
            };
            if !member_ids.contains(id) {
                continue;
            }
            let details = [relation.date.as_deref(), relation.place.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
            let cited = relation
                .citations
                .iter()
                .filter_map(|citation| {
                    sources
                        .iter()
                        .find(|source| source.id == citation.source)
                        .map(|source| source.title.as_str())
                })
                .collect::<Vec<_>>()
                .join("; ");
            html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                xml_escape(&display(id)),
                xml_escape(&role),
                xml_escape(&details),
                xml_escape(&cited)
            ));
        }
        for event in &events {
            let partner = if event.person == focus {
                event.partner.as_deref()
            } else if event.partner.as_deref() == Some(focus) {
                Some(event.person.as_str())
            } else {
                None
            };
            if let Some(id) = partner
                && member_ids.contains(id)
            {
                let details = [event.date.as_deref(), event.place.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                    xml_escape(&display(id)),
                    xml_escape(event.partnership_type.as_deref().unwrap_or("Marriage")),
                    xml_escape(&details)
                ));
            }
        }
        html.push_str("</tbody></table><h2>Events</h2><table><thead><tr><th>Event</th><th>Date</th><th>Place</th><th>Source</th></tr></thead><tbody>");
        for event in events.iter().filter(|e| {
            member_ids.contains(&e.person)
                || e.partner.as_ref().is_some_and(|p| member_ids.contains(p))
        }) {
            let source = event
                .source
                .as_deref()
                .and_then(|id| sources.iter().find(|s| s.id == id))
                .map(|s| s.title.as_str())
                .unwrap_or("");
            html.push_str(&format!(
                "<tr><td>{} · {}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                xml_escape(&display(&event.person)),
                xml_escape(&event.kind),
                xml_escape(event.date.as_deref().unwrap_or("")),
                xml_escape(event.place.as_deref().unwrap_or("")),
                xml_escape(source)
            ));
        }
        html.push_str("</tbody></table><h2>Facts and claims</h2><table><thead><tr><th>Person</th><th>Claim</th><th>Date and place</th><th>Status and sources</th></tr></thead><tbody>");
        for id in &member_ids {
            for fact in store
                .load_facts(id)
                .map_err(|e| format!("Cannot load facts: {e}"))?
            {
                let claim = format!(
                    "{}{}",
                    fact.kind,
                    fact.value
                        .as_deref()
                        .map(|v| format!(": {v}"))
                        .unwrap_or_default()
                );
                let date_place = [fact.date.as_deref(), fact.place.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                let cited = fact
                    .citations
                    .iter()
                    .filter_map(|c| {
                        sources
                            .iter()
                            .find(|s| s.id == c.source)
                            .map(|s| s.title.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{} · {}</td></tr>",
                    xml_escape(&display(id)),
                    xml_escape(&claim),
                    xml_escape(&date_place),
                    xml_escape(&fact.status),
                    xml_escape(&cited)
                ));
            }
        }
        html.push_str("</tbody></table><p class=\"muted\">Dates, places, relationships, and conclusions are shown as recorded. Use the browser's Print command to print or save as PDF.</p></body></html>");
        std::fs::write(path, html).map_err(|e| format!("Cannot write report: {e}"))?;
        self.notice = format!("Exported family group sheet to {}.", path.display());
        Ok(())
    }

    /// Whether `id` should appear in a report when the "exclude people
    /// without a recorded death date" privacy option is on: the report's own
    /// focus person is always retained (the report is explicitly about
    /// them), and so is anyone else with a recorded, non-blank death date.
    /// When the option is off, everyone is retained.
    fn report_person_is_retained(&self, people: &[Person], focus: &str, id: &str) -> bool {
        if !self.report_exclude_undated_deaths || id == focus {
            return true;
        }
        people
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.death_date.as_deref())
            .is_some_and(|date| !date.trim().is_empty())
    }

    /// Appends "Events" and "Facts and claims" tables covering every id in
    /// `member_ids`, in the same shape `export_family_group_html` uses, so
    /// ancestor and descendant reports read the same way a group sheet does.
    fn append_events_and_facts_html(
        &self,
        html: &mut String,
        member_ids: &std::collections::BTreeSet<String>,
        people: &[Person],
        events: &[echelon::Event],
        sources: &[echelon::Source],
    ) -> Result<(), String> {
        let store = self
            .store
            .as_ref()
            .ok_or("No database is open to export.")?;
        let display = |id: &str| {
            people
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| id.to_owned())
        };
        html.push_str("<h2>Events</h2><table><thead><tr><th>Event</th><th>Date</th><th>Place</th><th>Source</th></tr></thead><tbody>");
        for event in events.iter().filter(|e| {
            member_ids.contains(&e.person)
                || e.partner.as_ref().is_some_and(|p| member_ids.contains(p))
        }) {
            let source = event
                .source
                .as_deref()
                .and_then(|id| sources.iter().find(|s| s.id == id))
                .map(|s| s.title.as_str())
                .unwrap_or("");
            html.push_str(&format!(
                "<tr><td>{} · {}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                xml_escape(&display(&event.person)),
                xml_escape(&event.kind),
                xml_escape(event.date.as_deref().unwrap_or("")),
                xml_escape(event.place.as_deref().unwrap_or("")),
                xml_escape(source)
            ));
        }
        html.push_str("</tbody></table><h2>Facts and claims</h2><table><thead><tr><th>Person</th><th>Claim</th><th>Date and place</th><th>Status and sources</th></tr></thead><tbody>");
        for id in member_ids {
            for fact in store
                .load_facts(id)
                .map_err(|e| format!("Cannot load facts: {e}"))?
            {
                let claim = format!(
                    "{}{}",
                    fact.kind,
                    fact.value
                        .as_deref()
                        .map(|v| format!(": {v}"))
                        .unwrap_or_default()
                );
                let date_place = [fact.date.as_deref(), fact.place.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                let cited = fact
                    .citations
                    .iter()
                    .filter_map(|c| {
                        sources
                            .iter()
                            .find(|s| s.id == c.source)
                            .map(|s| s.title.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{} · {}</td></tr>",
                    xml_escape(&display(id)),
                    xml_escape(&claim),
                    xml_escape(&date_place),
                    xml_escape(&fact.status),
                    xml_escape(&cited)
                ));
            }
        }
        html.push_str("</tbody></table>");
        Ok(())
    }

    /// How far `distance` generations sit from the focus person, as a plain
    /// English label ("Parents", "Grandparents", "Great-grandparents", ...
    /// or the same words with "children" for the descending direction).
    fn generation_label(distance: i32, ascending: bool) -> String {
        match distance {
            0 => "Self".to_owned(),
            1 if ascending => "Parents".to_owned(),
            1 => "Children".to_owned(),
            2 if ascending => "Grandparents".to_owned(),
            2 => "Grandchildren".to_owned(),
            n if ascending => format!("{}Grandparents", "Great-".repeat((n - 2) as usize)),
            n => format!("{}Grandchildren", "Great-".repeat((n - 2) as usize)),
        }
    }

    /// Shared body for the ancestor and descendant reports: a generation-by-
    /// generation table of the selected person's relatives on one side of
    /// the tree, each row naming the within-report parent(s) that connect it
    /// back toward the focus, followed by the usual events and facts tables.
    fn export_lineage_report_html(
        &mut self,
        path: &Path,
        focus: &str,
        ascending: bool,
    ) -> Result<(), String> {
        let store = self
            .store
            .as_ref()
            .ok_or("No database is open to export.")?;
        let people = store
            .load_people()
            .map_err(|e| format!("Cannot load people: {e}"))?;
        let relationships = store
            .load_relationships()
            .map_err(|e| format!("Cannot load relationships: {e}"))?;
        let events = store
            .load_events()
            .map_err(|e| format!("Cannot load events: {e}"))?;
        let sources = store
            .load_sources()
            .map_err(|e| format!("Cannot load sources: {e}"))?;
        let links = store
            .all_links()
            .map_err(|e| format!("Cannot load family links: {e}"))?;
        let person = people
            .iter()
            .find(|p| p.id == focus)
            .ok_or("Selected person no longer exists.")?;
        let layout = if ascending {
            echelon::tree::layout(&links, focus, 50, 0)
        } else {
            echelon::tree::layout(&links, focus, 0, 50)
        };
        let display = |id: &str| {
            people
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| id.to_owned())
        };
        let mut member_ids: std::collections::BTreeSet<String> =
            layout.nodes.iter().map(|n| n.id.clone()).collect();
        member_ids.retain(|id| self.report_person_is_retained(&people, focus, id));
        let mut by_generation: std::collections::BTreeMap<i32, Vec<&echelon::tree::Node>> =
            std::collections::BTreeMap::new();
        for node in &layout.nodes {
            let distance = if ascending { -node.col } else { node.col };
            by_generation.entry(distance).or_default().push(node);
        }
        let (title, noun) = if ascending {
            ("Ancestor report", "ancestors")
        } else {
            ("Descendant report", "descendants")
        };
        let mut html = report_html_head(title, self.report_page_size);
        html.push_str(&format!(
            "<h1>{}: {}</h1><p class=\"muted\">Prepared from the Echelon database · Person ID {} · {} recorded {}, not counting self</p>",
            xml_escape(title),
            xml_escape(&person.name),
            xml_escape(&person.id),
            member_ids.len().saturating_sub(1),
            noun
        ));
        for (distance, mut nodes) in by_generation {
            nodes.sort_by(|a, b| a.row.total_cmp(&b.row));
            let mut rows = String::new();
            for node in nodes {
                if !member_ids.contains(&node.id) {
                    continue;
                }
                let Some(p) = people.iter().find(|p| p.id == node.id) else {
                    continue;
                };
                let through = relationships
                    .iter()
                    .filter(|r| {
                        if ascending {
                            r.child == node.id && member_ids.contains(&r.parent)
                        } else {
                            r.parent == node.id && member_ids.contains(&r.child)
                        }
                    })
                    .map(|r| {
                        let other = if ascending { &r.parent } else { &r.child };
                        format!("{} ({})", display(other), r.relationship_type)
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                rows.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{} · {}</td><td>{} · {}</td><td>{}</td></tr>",
                    xml_escape(&p.name),
                    xml_escape(p.sex.as_deref().unwrap_or("Not recorded")),
                    xml_escape(p.birth_date.as_deref().unwrap_or("Date not recorded")),
                    xml_escape(p.birth_place.as_deref().unwrap_or("Place not recorded")),
                    xml_escape(p.death_date.as_deref().unwrap_or("Date not recorded")),
                    xml_escape(p.death_place.as_deref().unwrap_or("Place not recorded")),
                    xml_escape(&through)
                ));
            }
            if rows.is_empty() {
                continue;
            }
            html.push_str(&format!(
                "<h2>Generation {} — {}</h2><table><thead><tr><th>Person</th><th>Sex</th><th>Birth</th><th>Death</th><th>Connects through</th></tr></thead><tbody>",
                distance + 1,
                xml_escape(&Self::generation_label(distance, ascending))
            ));
            html.push_str(&rows);
            html.push_str("</tbody></table>");
        }
        self.append_events_and_facts_html(&mut html, &member_ids, &people, &events, &sources)?;
        html.push_str("<p class=\"muted\">Dates, places, relationships, and conclusions are shown as recorded. Use the browser's Print command to print or save as PDF.</p></body></html>");
        std::fs::write(path, html).map_err(|e| format!("Cannot write report: {e}"))?;
        self.notice = format!("Exported {} to {}.", title.to_lowercase(), path.display());
        Ok(())
    }

    /// Every source in the database with its metadata and any linked
    /// repository or collection, independent of any one person.
    fn export_source_list_html(&mut self, path: &Path) -> Result<(), String> {
        let store = self
            .store
            .as_ref()
            .ok_or("No database is open to export.")?;
        let mut sources = store
            .load_sources()
            .map_err(|e| format!("Cannot load sources: {e}"))?;
        let repositories = store
            .load_repositories()
            .map_err(|e| format!("Cannot load repositories: {e}"))?;
        let collections = store
            .load_collections()
            .map_err(|e| format!("Cannot load collections: {e}"))?;
        sources.sort_by(|a, b| a.title.cmp(&b.title));
        let mut html = report_html_head("Source list", self.report_page_size);
        html.push_str(&format!(
            "<h1>Source list</h1><p class=\"muted\">Prepared from the Echelon database · {} source{}</p><table><thead><tr><th>Title</th><th>Type and quality</th><th>Creator</th><th>Publication</th><th>Repository</th><th>Collection</th><th>Date</th><th>Detail</th></tr></thead><tbody>",
            sources.len(),
            if sources.len() == 1 { "" } else { "s" }
        ));
        for source in &sources {
            let repository_name = source
                .repository_id
                .as_deref()
                .and_then(|id| repositories.iter().find(|r| r.id == id))
                .map(|r| r.name.as_str())
                .or(source.repository.as_deref())
                .unwrap_or("");
            let collection_name = source
                .collection_id
                .as_deref()
                .and_then(|id| collections.iter().find(|c| c.id == id))
                .map(|c| c.name.as_str())
                .unwrap_or("");
            let type_quality = [source.source_type.as_deref(), source.quality.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
            html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                xml_escape(&source.title),
                xml_escape(&type_quality),
                xml_escape(source.creator.as_deref().unwrap_or("")),
                xml_escape(source.publication.as_deref().unwrap_or("")),
                xml_escape(repository_name),
                xml_escape(collection_name),
                xml_escape(source.source_date.as_deref().unwrap_or("")),
                xml_escape(source.detail.as_deref().unwrap_or(""))
            ));
        }
        html.push_str("</tbody></table><p class=\"muted\">Use the browser's Print command to print or save as PDF.</p></body></html>");
        std::fs::write(path, html).map_err(|e| format!("Cannot write report: {e}"))?;
        self.notice = format!("Exported source list to {}.", path.display());
        Ok(())
    }

    fn export_fan_tree_svg(
        &mut self,
        path: &Path,
        focus: &str,
        layout: &echelon::tree::Layout,
    ) -> Result<(), String> {
        let count = layout.nodes.len();
        let (svg, _, _) = self.build_fan_tree_svg(focus, layout);
        std::fs::write(path, svg).map_err(|error| format!("Cannot write SVG: {error}"))?;
        self.notice = format!(
            "Exported {count} family tree members to {}.",
            path.display()
        );
        Ok(())
    }

    /// Builds the fan-chart tree view as an SVG document, returning it with
    /// its logical pixel width and height.
    fn build_fan_tree_svg(
        &self,
        focus: &str,
        layout: &echelon::tree::Layout,
    ) -> (String, f64, f64) {
        let max_generation = layout.nodes.iter().map(|node| -node.col).max().unwrap_or(0) as f64;
        let radius_step = 190.0;
        let radius = max_generation * radius_step;
        let width = radius * 2.0 + 210.0;
        let height = radius + 145.0;
        let center = (width / 2.0, height - 82.0);
        let positions = echelon::tree::fan_positions(layout, center.0, center.1, radius_step);
        let labels = self.tree_relationship_labels(layout);
        let pal = Palette::by_name(&self.theme_name);
        let rgb =
            |color: egui::Color32| format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            rgb(pal.parchment)
        );
        for edge in &layout.edges {
            if let (Some(&(px, py)), Some(&(cx, cy))) =
                (positions.get(&edge.parent), positions.get(&edge.child))
            {
                svg.push_str(&format!(
                    "<path d=\"M {px:.1} {py:.1} L {cx:.1} {cy:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>\n",
                    rgb(pal.hairline)
                ));
                if let Some(label) = labels.get(&(edge.parent.clone(), edge.child.clone())) {
                    let (x, y) = ((px + cx) / 2.0, (py + cy) / 2.0 - 4.0);
                    svg.push_str(&format!(
                        "<text x=\"{x:.1}\" y=\"{y:.1}\" font-family=\"sans-serif\" font-size=\"10\" fill=\"{}\">{}</text>\n",
                        rgb(pal.muted),
                        xml_escape(label)
                    ));
                }
            }
        }
        for node in &layout.nodes {
            let (x, y) = positions.get(&node.id).copied().unwrap_or(center);
            let focused = node.id == focus;
            let fill = if focused { pal.accent } else { pal.card };
            let ink = if focused { pal.on_accent } else { pal.ink };
            let secondary = if focused { pal.on_accent } else { pal.muted };
            let (name, years) = self
                .people
                .iter()
                .find(|person| person.id == node.id)
                .map(|person| (person.name.clone(), short_years(person)))
                .unwrap_or_else(|| (node.id.clone(), String::new()));
            svg.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"140\" height=\"44\" rx=\"8\" fill=\"{}\" stroke=\"{}\"/>\n<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\" fill=\"{}\">{}</text>\n<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"10\" fill=\"{}\">{}</text>\n",
                x - 70.0,
                y - 22.0,
                rgb(fill),
                rgb(pal.hairline),
                y - 2.0,
                rgb(ink),
                xml_escape(&truncate(&name, 20)),
                y + 13.0,
                rgb(secondary),
                xml_escape(if years.is_empty() { &node.id } else { &years })
            ));
        }
        svg.push_str("</svg>\n");
        (svg, width, height)
    }

    fn tree_relationship_labels(
        &self,
        layout: &echelon::tree::Layout,
    ) -> std::collections::HashMap<(String, String), String> {
        let Some(store) = self.store.as_ref() else {
            return std::collections::HashMap::new();
        };
        layout
            .edges
            .iter()
            .filter_map(|edge| {
                store
                    .relationship_type(&edge.parent, &edge.child)
                    .ok()
                    .filter(|kind| !kind.eq_ignore_ascii_case("biological"))
                    .map(|kind| ((edge.parent.clone(), edge.child.clone()), kind))
            })
            .collect()
    }

    fn build_tree_layout(&self, focus: &str, mode: TreeDisplayMode) -> echelon::tree::Layout {
        if mode == TreeDisplayMode::FamilyGroup {
            echelon::tree::family_group_layout(&self.links, &self.marriages, focus)
        } else {
            let (max_up, max_down) = mode.depths();
            echelon::tree::layout(&self.links, focus, max_up, max_down)
        }
    }

    fn draw_fan_tree(
        &mut self,
        ui: &mut egui::Ui,
        pal: Palette,
        focus: &str,
        layout: &echelon::tree::Layout,
        info: &std::collections::HashMap<String, (String, String)>,
        relationship_labels: &std::collections::HashMap<(String, String), String>,
    ) {
        let max_generation = layout.nodes.iter().map(|node| -node.col).max().unwrap_or(0) as f32;
        let radius_step = 190.0_f32;
        let radius = max_generation * radius_step;
        let size = egui::vec2(radius * 2.0 + 210.0, radius + 145.0);
        let center = (size.x as f64 / 2.0, size.y as f64 - 82.0);
        let positions =
            echelon::tree::fan_positions(layout, center.0, center.1, radius_step as f64);
        let mut clicked = None;
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let painter = ui.painter_at(rect);
                let point = |id: &str| {
                    let (x, y) = positions.get(id).copied().unwrap_or(center);
                    egui::pos2(rect.left() + x as f32, rect.top() + y as f32)
                };
                for edge in &layout.edges {
                    let parent = point(&edge.parent);
                    let child = point(&edge.child);
                    painter.line_segment([parent, child], egui::Stroke::new(1.5_f32, pal.hairline));
                    if let Some(label) =
                        relationship_labels.get(&(edge.parent.clone(), edge.child.clone()))
                    {
                        let middle = parent.lerp(child, 0.5);
                        painter.text(
                            middle + egui::vec2(3.0, -4.0),
                            egui::Align2::LEFT_BOTTOM,
                            label,
                            egui::FontId::proportional(10.0),
                            pal.muted,
                        );
                    }
                }
                let node_size = egui::vec2(140.0, 44.0);
                for node in &layout.nodes {
                    let center = point(&node.id);
                    let node_rect = egui::Rect::from_center_size(center, node_size);
                    if !ui.is_rect_visible(node_rect) {
                        continue;
                    }
                    let response = ui.interact(
                        node_rect,
                        ui.id().with(("fan_node", &node.id)),
                        egui::Sense::click(),
                    );
                    let is_focus = node.id == focus;
                    let fill = if is_focus {
                        pal.accent
                    } else if response.hovered() {
                        pal.accent_tint
                    } else {
                        pal.card
                    };
                    let text_color = if is_focus { pal.on_accent } else { pal.ink };
                    painter.rect(
                        node_rect,
                        egui::CornerRadius::same(8),
                        fill,
                        egui::Stroke::new(1.0_f32, pal.hairline),
                        egui::StrokeKind::Inside,
                    );
                    let (name, years) = info
                        .get(&node.id)
                        .cloned()
                        .unwrap_or_else(|| (node.id.clone(), String::new()));
                    painter.text(
                        node_rect.center_top() + egui::vec2(0.0, 7.0),
                        egui::Align2::CENTER_TOP,
                        truncate(&name, 20),
                        egui::FontId::proportional(13.0),
                        text_color,
                    );
                    painter.text(
                        node_rect.center_bottom() - egui::vec2(0.0, 5.0),
                        egui::Align2::CENTER_BOTTOM,
                        if years.is_empty() {
                            node.id.clone()
                        } else {
                            years
                        },
                        egui::FontId::proportional(10.0),
                        if is_focus { pal.on_accent } else { pal.muted },
                    );
                    if response.clicked() {
                        clicked = Some(node.id.clone());
                    }
                }
            });
        if let Some(id) = clicked {
            self.selected_id = Some(id);
            self.editing_event = None;
            self.pending_delete_event = None;
            self.new_alias.clear();
            self.selected_parent = None;
            self.editing_id = None;
            self.pending_unlink = None;
            self.pending_delete = None;
        }
    }

    /// Draw the ancestor/descendant tree centered on the selected person.
    /// Nodes are clickable to re-center; the view scrolls in both directions.
    fn draw_tree_view(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(focus) = self.selected_id.clone() else {
            ui.add_space(24.0);
            ui.label(
                egui::RichText::new("Select a person on the left to see their tree.")
                    .color(pal.muted),
            );
            return;
        };
        let mode = self.tree_mode;
        if self
            .tree_cache
            .as_ref()
            .is_none_or(|(id, cached_mode, _, _)| id != &focus || *cached_mode != mode)
        {
            self.tree_cache = Some((
                focus.clone(),
                mode,
                self.build_tree_layout(&focus, mode),
                std::collections::HashMap::new(),
            ));
            let labels = self.tree_relationship_labels(&self.tree_cache.as_ref().unwrap().2);
            self.tree_cache.as_mut().unwrap().3 = labels;
        }
        if self.tree_labels.is_empty() {
            self.tree_labels = self
                .people
                .iter()
                .map(|p| (p.id.clone(), (p.name.clone(), short_years(p))))
                .collect();
        }
        let lay = self.tree_cache.as_ref().unwrap().2.clone();
        let info = self.tree_labels.clone();
        let relationship_labels = self.tree_cache.as_ref().unwrap().3.clone();
        if lay.nodes.is_empty() {
            ui.label("Nothing to show.");
            return;
        }
        let mut export_clicked = false;
        ui.horizontal(|ui| {
            ui.label("Chart:");
            for mode in [
                TreeDisplayMode::Ancestors,
                TreeDisplayMode::Descendants,
                TreeDisplayMode::Hourglass,
                TreeDisplayMode::Fan,
                TreeDisplayMode::FamilyGroup,
            ] {
                ui.selectable_value(&mut self.tree_mode, mode, mode.label());
            }
            if ui.button("Export SVG…").clicked() {
                export_clicked = true;
            }
        });
        if export_clicked {
            let stem = Path::new(&self.database_path)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            self.tree_export_name = format!("{}-tree.svg", stem);
            self.picker_dir = Path::new(&self.database_path)
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf();
            self.set_database_task(Some(PickerTab::ExportTree));
            self.view = MainView::Database;
            return;
        }

        if mode == TreeDisplayMode::Fan {
            self.draw_fan_tree(ui, pal, &focus, &lay, &info, &relationship_labels);
            return;
        }

        const COL_W: f32 = 210.0;
        const ROW_H: f32 = 66.0;
        const BOX_W: f32 = 182.0;
        const BOX_H: f32 = 50.0;
        const PAD: f32 = 16.0;

        let min_col = lay.nodes.iter().map(|n| n.col).min().unwrap_or(0);
        let max_col = lay.nodes.iter().map(|n| n.col).max().unwrap_or(0);
        let min_row = lay
            .nodes
            .iter()
            .map(|n| n.row)
            .fold(f64::INFINITY, f64::min);
        let max_row = lay
            .nodes
            .iter()
            .map(|n| n.row)
            .fold(f64::NEG_INFINITY, f64::max);
        let cols = (max_col - min_col) as f32;
        let rows = (max_row - min_row) as f32;
        let canvas = egui::vec2(
            cols * COL_W + BOX_W + PAD * 2.0,
            rows * ROW_H + BOX_H + PAD * 2.0,
        );

        let mut clicked: Option<String> = None;
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (rect, _resp) = ui.allocate_exact_size(canvas, egui::Sense::hover());
                let painter = ui.painter_at(rect);
                let pos = |col: i32, row: f64| -> egui::Pos2 {
                    // Ancestors (col < 0) render to the RIGHT, descendants to the
                    // LEFT: parents sit to the right of their children, matching a
                    // standard pedigree chart.
                    egui::pos2(
                        rect.left() + PAD + (max_col - col) as f32 * COL_W,
                        rect.top() + PAD + (row - min_row) as f32 * ROW_H,
                    )
                };
                let node_at: std::collections::HashMap<&str, (i32, f64)> = lay
                    .nodes
                    .iter()
                    .map(|n| (n.id.as_str(), (n.col, n.row)))
                    .collect();

                // Connectors first, so boxes sit on top.
                for edge in &lay.edges {
                    if let (Some(&(pc, pr)), Some(&(cc, cr))) = (
                        node_at.get(edge.parent.as_str()),
                        node_at.get(edge.child.as_str()),
                    ) {
                        let p = pos(pc, pr);
                        let c = pos(cc, cr);
                        // Connect the right edge of the left-hand box to the left
                        // edge of the right-hand box, whichever is which.
                        let (left, right) = if p.x <= c.x { (p, c) } else { (c, p) };
                        let from = egui::pos2(left.x + BOX_W, left.y + BOX_H / 2.0);
                        let to = egui::pos2(right.x, right.y + BOX_H / 2.0);
                        let mid_x = (from.x + to.x) / 2.0;
                        let stroke = egui::Stroke::new(1.5_f32, pal.hairline);
                        painter.line_segment([from, egui::pos2(mid_x, from.y)], stroke);
                        painter.line_segment(
                            [egui::pos2(mid_x, from.y), egui::pos2(mid_x, to.y)],
                            stroke,
                        );
                        painter.line_segment([egui::pos2(mid_x, to.y), to], stroke);
                        if let Some(label) =
                            relationship_labels.get(&(edge.parent.clone(), edge.child.clone()))
                        {
                            painter.text(
                                egui::pos2(mid_x + 3.0, (from.y + to.y) / 2.0 - 4.0),
                                egui::Align2::LEFT_BOTTOM,
                                label,
                                egui::FontId::proportional(10.0),
                                pal.muted,
                            );
                        }
                    }
                }

                for node in &lay.nodes {
                    let top_left = pos(node.col, node.row);
                    let node_rect = egui::Rect::from_min_size(top_left, egui::vec2(BOX_W, BOX_H));
                    if !ui.is_rect_visible(node_rect) {
                        continue;
                    }
                    let resp = ui.interact(
                        node_rect,
                        ui.id().with(("treenode", &node.id)),
                        egui::Sense::click(),
                    );
                    let is_focus = node.id == focus;
                    let fill = if is_focus {
                        pal.accent
                    } else if resp.hovered() {
                        pal.accent_tint
                    } else {
                        pal.card
                    };
                    let text_color = if is_focus { pal.on_accent } else { pal.ink };
                    painter.rect(
                        node_rect,
                        egui::CornerRadius::same(8),
                        fill,
                        egui::Stroke::new(1.0_f32, pal.hairline),
                        egui::StrokeKind::Inside,
                    );
                    let (name, years) = info
                        .get(&node.id)
                        .cloned()
                        .unwrap_or_else(|| (node.id.clone(), String::new()));
                    painter.text(
                        egui::pos2(node_rect.left() + 10.0, node_rect.top() + 8.0),
                        egui::Align2::LEFT_TOP,
                        truncate(&name, 22),
                        egui::FontId::proportional(14.0),
                        text_color,
                    );
                    let sub = if years.is_empty() {
                        node.id.clone()
                    } else {
                        format!("{} · {years}", node.id)
                    };
                    painter.text(
                        egui::pos2(node_rect.left() + 10.0, node_rect.top() + 28.0),
                        egui::Align2::LEFT_TOP,
                        truncate(&sub, 26),
                        egui::FontId::proportional(11.0),
                        if is_focus { pal.on_accent } else { pal.muted },
                    );
                    if resp.clicked() {
                        clicked = Some(node.id.clone());
                    }
                }
            });

        if let Some(id) = clicked {
            self.selected_id = Some(id);
            self.editing_event = None;
            self.pending_delete_event = None;
            self.new_alias.clear();
            self.selected_parent = None;
            self.editing_id = None;
            self.pending_unlink = None;
            self.pending_delete = None;
        }
    }
    fn link_spouse(&mut self, person: &str, spouse: &str) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        match store.link_spouses_with_type(
            person,
            spouse,
            Some(&self.marriage_date),
            Some(&self.marriage_place),
            &self.new_partnership_type,
        ) {
            Ok(marriage) => {
                self.marriages.push(marriage);
                self.spouse_form_for = None;
                self.selected_spouse = None;
                self.marriage_date.clear();
                self.marriage_place.clear();
                self.new_partnership_type = "Marriage".into();
                self.notice = "Spouse relationship saved.".into();
            }
            Err(error) => self.notice = format!("Spouse not linked: {error}"),
        }
    }

    fn confirm_marriage_unlink(&mut self) {
        let Some(id) = self.pending_marriage_unlink.take() else {
            return;
        };
        let Some(store) = self.store.as_mut() else {
            return;
        };
        match store.edit("Unlink spouse", |store| store.delete_event(&id)) {
            Ok(()) => {
                self.marriages.retain(|marriage| marriage.id != id);
                self.spouse_form_for = None;
                self.notice = "Spouse relationship removed. Both people remain saved.".into();
            }
            Err(error) => self.notice = format!("Spouse relationship not removed: {error}"),
        }
    }

    /// Suggest co-parents from actual links, never from chart positions alone.
    /// This work runs only when the person or underlying family data changes.
    fn prepare_spouse_form(&mut self, person: &str) {
        if self.spouse_form_for.as_deref() == Some(person) {
            return;
        }
        let children: std::collections::HashSet<&str> = self
            .links
            .iter()
            .filter(|(parent, _)| parent == person)
            .map(|(_, child)| child.as_str())
            .collect();
        let linked: std::collections::HashSet<&str> = self
            .marriages
            .iter()
            .filter_map(|marriage| {
                if marriage.person == person {
                    marriage.partner.as_deref()
                } else if marriage.partner.as_deref() == Some(person) {
                    Some(marriage.person.as_str())
                } else {
                    None
                }
            })
            .collect();
        let valid: std::collections::HashSet<&str> =
            self.people.iter().map(|p| p.id.as_str()).collect();
        let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for (parent, child) in &self.links {
            if parent != person
                && children.contains(child.as_str())
                && valid.contains(parent.as_str())
                && !linked.contains(parent.as_str())
            {
                *counts.entry(parent.as_str()).or_default() += 1;
            }
        }
        self.spouse_suggestions = counts
            .into_iter()
            .map(|(id, count)| (id.to_owned(), count))
            .collect();
        self.spouse_suggestions.sort_by(|(a, ac), (b, bc)| {
            bc.cmp(ac)
                .then_with(|| person_id_num(a).cmp(&person_id_num(b)))
                .then_with(|| a.cmp(b))
        });
        self.selected_spouse = if self.spouse_suggestions.len() == 1 {
            Some(self.spouse_suggestions[0].0.clone())
        } else {
            None
        };
        self.spouse_form_for = Some(person.to_owned());
        self.spouse_query.clear();
        self.marriage_date.clear();
        self.marriage_place.clear();
        self.new_partnership_type = "Marriage".into();
        self.pending_marriage_unlink = None;
    }

    fn draw_spouses(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        self.prepare_spouse_form(&person.id);
        let mut navigate = None;
        let mut link = None;
        let mut unlink = false;
        let mut save_partnership = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Spouses & marriage");
            let mut found = false;
            for marriage in &self.marriages {
                let spouse = if marriage.person == person.id { marriage.partner.as_deref() }
                    else if marriage.partner.as_deref() == Some(person.id.as_str()) { Some(marriage.person.as_str()) }
                    else { None };
                let Some(spouse) = spouse.and_then(|id| self.people.iter().find(|p| p.id == id)) else { continue; };
                found = true;
                let kind = marriage.partnership_type.as_deref().unwrap_or("Marriage");
                let editing = self.editing_partnership.as_deref() == Some(marriage.id.as_str());
                ui.horizontal_wrapped(|ui| {
                    if ui.link(egui::RichText::new(&spouse.name).size(18.0)).clicked() { navigate = Some(spouse.id.clone()); }
                    ui.label(kind);
                    if let Some(date) = &marriage.date { ui.label(date); }
                    if let Some(place) = &marriage.place { ui.label(place); }
                    if ui.small_button("Edit type").clicked() {
                        self.editing_partnership = Some(marriage.id.clone());
                        self.editing_partnership_type = kind.to_owned();
                    }
                    if ui.small_button("Unlink…").clicked() { self.pending_marriage_unlink = Some(marriage.id.clone()); }
                });
                if editing {
                    ui.horizontal(|ui| {
                        partnership_type_picker(
                            ui,
                            ("edit_partnership_type", &marriage.id),
                            &mut self.editing_partnership_type,
                        );
                        if ui.small_button("Save").clicked() {
                            save_partnership = Some(marriage.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_partnership = None;
                        }
                    });
                }
                if self.pending_marriage_unlink.as_deref() == Some(marriage.id.as_str()) {
                    ui.label(format!("Remove the marriage link to {}? Both people remain saved; this marriage's date, place and citation link will be removed.", spouse.name));
                    ui.horizontal(|ui| {
                        if ui.button("Confirm unlink spouse").clicked() { unlink = true; }
                        if ui.button("Keep marriage").clicked() { self.pending_marriage_unlink = None; }
                    });
                }
            }
            if !found { ui.label(egui::RichText::new("No spouses linked yet.").color(pal.muted)); }
            if !self.spouse_suggestions.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Suggested from shared children").color(pal.accent_deep));
                for (id, count) in &self.spouse_suggestions {
                    let Some(candidate) = self.people.iter().find(|p| &p.id == id) else { continue; };
                    ui.push_id(("suggested_spouse", id), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.selectable_label(self.selected_spouse.as_ref() == Some(id), &candidate.name).clicked() {
                                self.selected_spouse = Some(id.clone());
                            }
                            ui.small(format!("{count} shared {}", if *count == 1 { "child" } else { "children" }));
                            if ui.button("Link spouse").clicked() { link = Some(id.clone()); }
                        });
                    });
                }
            }
            ui.add_space(8.0);
            ui.collapsing("Link a spouse / marriage details", |ui| {
                ui.label("Choose an existing person. Add them with + in People first if needed.");
                let mut excluded: std::collections::HashSet<&str> = self.marriages.iter().filter_map(|m| {
                    if m.person == person.id { m.partner.as_deref() }
                    else if m.partner.as_deref() == Some(person.id.as_str()) { Some(m.person.as_str()) }
                    else { None }
                }).collect();
                excluded.insert(person.id.as_str());
                person_picker(ui, ("spouse_picker", &person.id), &self.people, &excluded,
                    &mut self.selected_spouse, &mut self.spouse_query);
                ui.add(egui::TextEdit::singleline(&mut self.marriage_date).hint_text("Marriage date (optional, as recorded)"));
                ui.add(egui::TextEdit::singleline(&mut self.marriage_place).hint_text("Marriage place (optional)"));
                partnership_type_picker(ui, "new_partnership_type", &mut self.new_partnership_type);
                if ui.add_enabled(self.store.is_some() && self.selected_spouse.is_some(), egui::Button::new("Link spouse")).clicked() {
                    link = self.selected_spouse.clone();
                }
            });
        });
        if let Some(spouse) = link {
            self.link_spouse(&person.id, &spouse);
        }
        if unlink {
            self.confirm_marriage_unlink();
        }
        if let Some(id) = save_partnership {
            if let Some(store) = self.store.as_mut() {
                match store.set_partnership_type(&id, &self.editing_partnership_type) {
                    Ok(()) => {
                        if let Some(marriage) = self.marriages.iter_mut().find(|m| m.id == id) {
                            marriage.partnership_type = Some(self.editing_partnership_type.clone());
                        }
                        self.editing_partnership = None;
                        self.notice = "Partnership type updated.".into();
                    }
                    Err(error) => self.notice = format!("Partnership type not saved: {error}"),
                }
            }
        }
        if let Some(id) = navigate {
            self.select_person(id);
        }
    }

    fn draw_profile_dashboard(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(person) = self
            .people
            .iter()
            .find(|p| Some(p.id.as_str()) == self.selected_id.as_deref())
            .cloned()
        else {
            if !self.people.is_empty() {
                card_frame(pal).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.heading("Your family history");
                    ui.label("Select someone from People to explore their profile and family.");
                });
            }
            return;
        };
        self.draw_profile_header(ui, pal, &person);
        ui.add_space(14.0);
        self.draw_profile_tab_bar(ui, pal, &person);
        ui.add_space(10.0);
        match self.profile_tab {
            ProfileTab::Overview => self.draw_profile_overview(ui, pal, &person),
            ProfileTab::Family => self.draw_profile_family(ui, pal, &person),
            ProfileTab::Timeline => self.draw_profile_timeline(ui, pal, &person),
            ProfileTab::Sources => self.draw_profile_sources(ui, pal),
            ProfileTab::Media => self.draw_profile_media(ui, pal, &person),
            ProfileTab::Notes => self.draw_profile_notes(ui, pal, &person),
            ProfileTab::Research => self.draw_profile_research(ui, pal, &person),
            ProfileTab::Facts => self.draw_profile_facts(ui, pal, &person),
        }
    }

    fn draw_profile_header(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        let mut favorite = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("PERSON PROFILE")
                    .small()
                    .color(pal.accent_deep),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&person.name).size(34.0).strong());
                let response = ui
                    .add_enabled(
                        self.store.is_some(),
                        egui::Button::new(if person.favorite { "★" } else { "☆" }),
                    )
                    .on_hover_text(if person.favorite {
                        "Remove favorite"
                    } else {
                        "Add favorite"
                    });
                if response.clicked() {
                    favorite = Some(!person.favorite);
                }
            });
            ui.label(
                egui::RichText::new("Personal details and family relationships")
                    .size(18.0)
                    .color(pal.muted),
            );
            let parents: Vec<&Person> = self
                .cached_parents(&person.id)
                .iter()
                .filter_map(|id| self.people.iter().find(|p| &p.id == id))
                .collect();
            let child_count = self.cached_children(&person.id).len();
            let spouse_names: Vec<&str> = self
                .marriages
                .iter()
                .filter_map(|marriage| {
                    let spouse_id = if marriage.person == person.id {
                        marriage.partner.as_deref()
                    } else if marriage.partner.as_deref() == Some(person.id.as_str()) {
                        Some(marriage.person.as_str())
                    } else {
                        None
                    };
                    spouse_id.and_then(|id| self.people.iter().find(|p| p.id == id))
                })
                .map(|p| p.name.as_str())
                .collect();
            let mut parts = Vec::new();
            for parent in &parents {
                let label = match parent.sex.as_deref() {
                    Some("Male") => "Father",
                    Some("Female") => "Mother",
                    _ => "Parent",
                };
                parts.push(format!("{label}: {}", parent.name));
            }
            if !spouse_names.is_empty() {
                parts.push(format!("Spouse: {}", spouse_names.join(", ")));
            }
            if child_count > 0 {
                parts.push(format!(
                    "{child_count} {}",
                    if child_count == 1 {
                        "child"
                    } else {
                        "children"
                    }
                ));
            }
            if !parts.is_empty() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(parts.join("   ·   ")).color(pal.muted));
            }
        });
        if let Some(favorite) = favorite {
            if let Some(store) = self.store.as_mut() {
                match store.set_favorite(&person.id, favorite) {
                    Ok(()) => {
                        if let Some(person) = self.people.iter_mut().find(|p| p.id == person.id) {
                            person.favorite = favorite;
                        }
                        self.search_cache = None;
                        self.notice = if favorite {
                            "Added to favorites."
                        } else {
                            "Removed from favorites."
                        }
                        .into();
                    }
                    Err(error) => self.notice = format!("Could not update favorite: {error}"),
                }
            }
        }
    }

    fn draw_profile_tab_bar(&mut self, ui: &mut egui::Ui, _pal: Palette, person: &Person) {
        let open_research = self
            .store
            .as_ref()
            .and_then(|store| store.load_research_items(&person.id).ok())
            .map(|items| items.iter().filter(|item| !item.done).count())
            .unwrap_or(0);
        ui.horizontal_wrapped(|ui| {
            for (tab, label) in [
                (ProfileTab::Overview, "Overview".to_owned()),
                (ProfileTab::Family, "Family".to_owned()),
                (ProfileTab::Timeline, "Timeline".to_owned()),
                (ProfileTab::Sources, "Sources".to_owned()),
                (ProfileTab::Media, "Media".to_owned()),
                (
                    ProfileTab::Notes,
                    if person
                        .notes
                        .as_deref()
                        .is_some_and(|notes| !notes.trim().is_empty())
                    {
                        "Notes •".into()
                    } else {
                        "Notes".into()
                    },
                ),
                (ProfileTab::Research, format!("Research ({open_research})")),
                (ProfileTab::Facts, "Facts".to_owned()),
            ] {
                if ui
                    .selectable_label(self.profile_tab == tab, label)
                    .clicked()
                {
                    self.profile_tab = tab;
                }
            }
        });
        ui.separator();
    }

    fn draw_profile_overview(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        let mut edit_action = None;
        let mut delete_action = None;
        let mut report_requested: Option<ReportKind> = None;
        let mut save_alias_requested = false;
        let mut remove_alias_requested = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(format!("Person ID: {}", person.id))
                    .small()
                    .color(pal.muted),
            );
            if self.editing_id.as_deref() == Some(&person.id) {
                ui.label("Name");
                ui.text_edit_singleline(&mut self.edit_name);
                ui.label("Sex");
                egui::ComboBox::from_id_salt("sex_picker")
                    .selected_text(if self.edit_sex.is_empty() {
                        "Not recorded"
                    } else {
                        self.edit_sex.as_str()
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.edit_sex, String::new(), "Not recorded");
                        ui.selectable_value(&mut self.edit_sex, "Male".into(), "Male");
                        ui.selectable_value(&mut self.edit_sex, "Female".into(), "Female");
                    });
                ui.label("Birth date (as recorded; clear to remove)");
                ui.text_edit_singleline(&mut self.edit_birth_date);
                ui.label("Birth place (clear to remove)");
                ui.text_edit_singleline(&mut self.edit_place);
                ui.label("Death date (as recorded; clear to remove)");
                ui.text_edit_singleline(&mut self.edit_death_date);
                ui.label("Death place (clear to remove)");
                ui.text_edit_singleline(&mut self.edit_death_place);
                ui.horizontal(|ui| {
                    if ui.button("Save changes").clicked() {
                        edit_action = Some("save");
                    }
                    if ui.button("Cancel").clicked() {
                        edit_action = Some("cancel");
                    }
                });
            } else {
                ui.label(format!(
                    "Sex: {}",
                    person.sex.as_deref().unwrap_or("Not recorded")
                ));
                ui.label(format!(
                    "Birth: {} · {}",
                    person.birth_date.as_deref().unwrap_or("Date not recorded"),
                    person
                        .birth_place
                        .as_deref()
                        .unwrap_or("Place not recorded")
                ));
                ui.label(format!(
                    "Death: {} · {}",
                    person.death_date.as_deref().unwrap_or("Date not recorded"),
                    person
                        .death_place
                        .as_deref()
                        .unwrap_or("Place not recorded")
                ));
                ui.horizontal(|ui| {
                    if ui.button("Edit person").clicked() {
                        edit_action = Some("begin");
                    }
                    if ui.button("Delete person…").clicked() {
                        self.pending_delete = Some(person.id.clone());
                    }
                    if ui.button("Export family group sheet…").clicked() {
                        report_requested = Some(ReportKind::FamilyGroup);
                    }
                    if ui.button("Export ancestor report…").clicked() {
                        report_requested = Some(ReportKind::Ancestors);
                    }
                    if ui.button("Export descendant report…").clicked() {
                        report_requested = Some(ReportKind::Descendants);
                    }
                });
                if self.pending_delete.as_deref() == Some(person.id.as_str()) {
                    ui.add_space(6.0);
                    ui.colored_label(
                        pal.accent_deep,
                        format!(
                            "Delete {} and all their family links? You can restore this with Undo.",
                            person.name
                        ),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Confirm delete").clicked() {
                            delete_action = Some(true);
                        }
                        if ui.button("Keep person").clicked() {
                            delete_action = Some(false);
                        }
                    });
                }
            }
            ui.add_space(14.0);
            ui.heading("Other names");
            for alias in &person.aliases {
                ui.horizontal(|ui| {
                    ui.label(alias);
                    if ui.small_button("Remove").clicked() {
                        remove_alias_requested = Some(alias.clone());
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_alias)
                        .hint_text("Nickname or alternate spelling"),
                );
                if ui.button("Add name").clicked() {
                    save_alias_requested = true;
                }
            });
        });
        if save_alias_requested {
            self.save_alias();
        }
        if let Some(kind) = report_requested {
            let stem = Path::new(&self.database_path)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            self.report_kind = kind;
            self.report_export_name = format!("{}-{}", stem, kind.default_filename());
            self.picker_dir = Path::new(&self.database_path)
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf();
            self.set_database_task(Some(PickerTab::ExportReport));
            self.view = MainView::Database;
            return;
        }
        if let Some(alias) = remove_alias_requested {
            self.remove_alias(&alias);
        }
        match edit_action {
            Some("begin") => self.begin_edit(),
            Some("save") => self.save_edit(),
            Some("cancel") => self.editing_id = None,
            _ => {}
        }
        if let Some(confirm) = delete_action {
            if confirm {
                self.confirm_delete();
            } else {
                self.pending_delete = None;
            }
        }
    }

    fn draw_profile_family(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        self.draw_spouses(ui, pal, person);
        ui.add_space(14.0);
        let parents: Vec<Person> = self
            .cached_parents(&person.id)
            .iter()
            .filter_map(|id| self.people.iter().find(|p| &p.id == id).cloned())
            .collect();
        let mut navigate = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading("Family relationships");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Expand tree ↗").clicked() {
                        self.set_view(MainView::Tree);
                    }
                });
            });
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 265.0), egui::Sense::hover());
            let count = parents.len().max(2);
            let gap = 18.0;
            let box_width = ((width - 24.0 - gap * (count - 1) as f32) / count as f32).min(360.0);
            let total = count as f32 * box_width + (count - 1) as f32 * gap;
            let selected = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, rect.top() + 196.0),
                egui::vec2(width.min(420.0), 80.0),
            );
            let painter = ui.painter();
            for i in 0..count {
                let parent = parents.get(i);
                let r = egui::Rect::from_min_size(
                    egui::pos2(
                        rect.center().x - total / 2.0 + i as f32 * (box_width + gap),
                        rect.top() + 26.0,
                    ),
                    egui::vec2(box_width, 64.0),
                );
                let from = r.center_bottom();
                let to = selected.center_top();
                let stroke = egui::Stroke::new(2.0_f32, pal.hairline);
                if parent.is_some() {
                    let mid = rect.top() + 124.0;
                    painter.line_segment([from, egui::pos2(from.x, mid)], stroke);
                    painter.line_segment([egui::pos2(from.x, mid), egui::pos2(to.x, mid)], stroke);
                    painter.line_segment([egui::pos2(to.x, mid), to], stroke);
                }
                let response =
                    ui.interact(r, ui.id().with(("profile_parent", i)), egui::Sense::click());
                painter.rect(
                    r,
                    9,
                    if response.hovered() {
                        pal.accent_soft
                    } else {
                        pal.accent_tint
                    },
                    stroke,
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    r.left_top() + egui::vec2(16.0, 12.0),
                    egui::Align2::LEFT_TOP,
                    truncate(
                        parent
                            .map(|p| p.name.as_str())
                            .unwrap_or("Parent not linked"),
                        (box_width / 10.0) as usize,
                    ),
                    egui::FontId::proportional(18.0),
                    pal.ink,
                );
                painter.text(
                    r.left_top() + egui::vec2(16.0, 38.0),
                    egui::Align2::LEFT_TOP,
                    if parent.is_some() {
                        "View profile"
                    } else {
                        "Link a parent below"
                    },
                    egui::FontId::proportional(13.0),
                    pal.muted,
                );
                if response.clicked() {
                    navigate = parent.map(|p| p.id.clone());
                }
            }
            painter.rect(
                selected,
                10,
                pal.accent,
                egui::Stroke::new(2.0_f32, pal.accent_deep),
                egui::StrokeKind::Inside,
            );
            painter.text(
                selected.center() - egui::vec2(0.0, 12.0),
                egui::Align2::CENTER_CENTER,
                truncate(&person.name, (selected.width() / 13.0) as usize),
                egui::FontId::proportional(24.0),
                pal.on_accent,
            );
            painter.text(
                selected.center() + egui::vec2(0.0, 18.0),
                egui::Align2::CENTER_CENTER,
                "Selected person",
                egui::FontId::proportional(15.0),
                pal.on_accent,
            );
        });
        ui.add_space(14.0);
        if self.store.is_some() {
            let parent_ids = self.cached_parents(&person.id);
            let child_ids = self.cached_children(&person.id);
            let sources = self
                .store
                .as_ref()
                .map(|store| store.load_sources().unwrap_or_default())
                .unwrap_or_default();
            let mut link_request = None;
            let mut unlink_action = None;
            let mut save_relationship = None;
            let mut cite_relationship = None;
            let mut remove_relationship_citation = None;
            card_frame(pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.heading("Family");
                for (title, ids) in [("Parents", parent_ids), ("Children", child_ids)] {
                    ui.label(title);
                    if ids.is_empty() {
                        ui.small("None linked yet");
                    } else {
                        for id in ids {
                            if let Some(relative) = self.people.iter().find(|p| p.id == id) {
                                let pair = if title == "Parents" {
                                    (id.clone(), person.id.clone())
                                } else {
                                    (person.id.clone(), id.clone())
                                };
                                let relationship = self
                                    .store
                                    .as_ref()
                                    .and_then(|store| store.relationship(&pair.0, &pair.1).ok());
                                let kind = relationship
                                    .as_ref()
                                    .map(|r| r.relationship_type.clone())
                                    .unwrap_or_else(|| "Biological".to_owned());
                                let editing = self.editing_relationship.as_ref() == Some(&pair);
                                ui.horizontal(|ui| {
                                    if ui.link(format!("{} · {}", relative.name, id)).clicked() {
                                        navigate = Some(id.clone());
                                    }
                                    if kind != "Biological" {
                                        ui.small(format!("({kind})"));
                                    }
                                    if ui.small_button("Edit relationship").clicked() {
                                        self.editing_relationship = Some(pair.clone());
                                        self.editing_relationship_type = kind.clone();
                                        self.editing_relationship_date = relationship
                                            .as_ref()
                                            .and_then(|r| r.date.clone())
                                            .unwrap_or_default();
                                        self.editing_relationship_place = relationship
                                            .as_ref()
                                            .and_then(|r| r.place.clone())
                                            .unwrap_or_default();
                                        self.editing_relationship_note = relationship
                                            .as_ref()
                                            .and_then(|r| r.note.clone())
                                            .unwrap_or_default();
                                    }
                                    if ui.small_button("Unlink…").clicked() {
                                        self.pending_unlink = Some(pair.clone());
                                    }
                                });
                                if !editing {
                                    if let Some(relationship) = &relationship {
                                        let mut parts = Vec::new();
                                        if let Some(date) = relationship.date.as_deref() {
                                            parts.push(date.to_owned());
                                        }
                                        if let Some(place) = relationship.place.as_deref() {
                                            parts.push(place.to_owned());
                                        }
                                        if !parts.is_empty() {
                                            ui.small(parts.join(" · "));
                                        }
                                        if let Some(note) = relationship.note.as_deref() {
                                            ui.small(note);
                                        }
                                    }
                                }
                                if editing {
                                    relationship_type_picker(
                                        ui,
                                        ("edit_relationship_type", &pair),
                                        &mut self.editing_relationship_type,
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.editing_relationship_date,
                                            )
                                            .hint_text("Date as recorded")
                                            .desired_width(130.0),
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.editing_relationship_place,
                                            )
                                            .hint_text("Place as recorded")
                                            .desired_width(170.0),
                                        );
                                    });
                                    ui.add(
                                        egui::TextEdit::singleline(
                                            &mut self.editing_relationship_note,
                                        )
                                        .hint_text("Notes"),
                                    );
                                    ui.horizontal(|ui| {
                                        if ui.small_button("Save").clicked() {
                                            save_relationship = Some(pair.clone());
                                        }
                                        if ui.small_button("Cancel").clicked() {
                                            self.editing_relationship = None;
                                        }
                                    });
                                }
                                if let Some(relationship) = &relationship {
                                    if relationship.citations.is_empty() {
                                        ui.small("No sources cited yet.");
                                    } else {
                                        for citation in &relationship.citations {
                                            let title = sources
                                                .iter()
                                                .find(|source| source.id == citation.source)
                                                .map(|source| source.title.as_str())
                                                .unwrap_or(citation.source.as_str());
                                            ui.horizontal_wrapped(|ui| {
                                                ui.small(format!("Source: {title}"));
                                                if let Some(detail) = &citation.detail {
                                                    ui.small(detail);
                                                }
                                                if ui.small_button("Remove citation").clicked() {
                                                    remove_relationship_citation = Some((
                                                        pair.clone(),
                                                        citation.source.clone(),
                                                    ));
                                                }
                                            });
                                        }
                                    }
                                    if ui.small_button("Add citation").clicked() {
                                        self.relationship_citing = Some(pair.clone());
                                        self.relationship_source = None;
                                        self.relationship_source_query.clear();
                                        self.relationship_citation_detail.clear();
                                    }
                                }
                                if self.relationship_citing.as_ref() == Some(&pair) {
                                    ui.horizontal_wrapped(|ui| {
                                        source_picker(
                                            ui,
                                            ("relationship_source", &pair),
                                            &sources,
                                            &mut self.relationship_source,
                                            &mut self.relationship_source_query,
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.relationship_citation_detail,
                                            )
                                            .hint_text("Page or citation detail")
                                            .desired_width(180.0),
                                        );
                                        if ui
                                            .add_enabled(
                                                self.relationship_source.is_some(),
                                                egui::Button::new("Cite source"),
                                            )
                                            .clicked()
                                        {
                                            cite_relationship = Some(pair.clone());
                                        }
                                        if ui.small_button("Cancel").clicked() {
                                            self.relationship_citing = None;
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
                ui.add_space(12.0);
                ui.label("Link an existing person as a parent");
                if self.parent_query_for.as_deref() != Some(person.id.as_str()) {
                    self.parent_query_for = Some(person.id.clone());
                    self.parent_query.clear();
                }
                let mut excluded: std::collections::HashSet<&str> = self.links.iter()
                    .filter(|(_, child)| child == &person.id).map(|(parent, _)| parent.as_str()).collect();
                excluded.insert(person.id.as_str());
                person_picker(ui, ("parent_picker", &person.id), &self.people, &excluded,
                    &mut self.selected_parent, &mut self.parent_query);
                relationship_type_picker(
                    ui,
                    "new_parent_relationship_type",
                    &mut self.new_parent_relationship_type,
                );
                if ui
                    .add_enabled(
                        self.selected_parent.is_some(),
                        egui::Button::new("Link parent"),
                    )
                    .clicked()
                {
                    link_request = self.selected_parent.clone();
                }
                if let Some((parent_id, child_id)) = &self.pending_unlink {
                    let parent_name = self.people.iter().find(|p| &p.id == parent_id).map(|p| p.name.as_str()).unwrap_or(parent_id);
                    let child_name = self.people.iter().find(|p| &p.id == child_id).map(|p| p.name.as_str()).unwrap_or(child_id);
                    ui.separator();
                    ui.label(format!("Remove parent link: {parent_name} → {child_name}? Both people remain saved."));
                    ui.horizontal(|ui| {
                        if ui.button("Confirm unlink").clicked() { unlink_action = Some(true); }
                        if ui.button("Keep link").clicked() { unlink_action = Some(false); }
                    });
                }
            });
            if let Some(confirm) = unlink_action {
                if confirm {
                    self.confirm_unlink();
                } else {
                    self.pending_unlink = None;
                }
            }
            if let Some(parent) = link_request {
                self.link_parent(&parent);
            }
            if let Some((parent_id, child_id)) = save_relationship {
                if let Some(store) = self.store.as_mut() {
                    let saved = store
                        .set_relationship_type(
                            &parent_id,
                            &child_id,
                            &self.editing_relationship_type,
                        )
                        .and_then(|()| {
                            store.update_relationship_details(
                                &parent_id,
                                &child_id,
                                Some(&self.editing_relationship_date),
                                Some(&self.editing_relationship_place),
                                Some(&self.editing_relationship_note),
                            )
                        });
                    match saved {
                        Ok(()) => {
                            self.editing_relationship = None;
                            self.notice = "Relationship updated.".into();
                        }
                        Err(error) => self.notice = format!("Relationship not saved: {error}"),
                    }
                }
            }
            if let Some((parent_id, child_id)) = cite_relationship {
                if let Some(store) = self.store.as_mut() {
                    let detail = clean_fact_text(&self.relationship_citation_detail);
                    match store.add_relationship_citation(
                        &parent_id,
                        &child_id,
                        self.relationship_source.as_deref().unwrap_or_default(),
                        detail.as_deref(),
                    ) {
                        Ok(()) => {
                            self.relationship_citing = None;
                            self.notice = "Citation added.".into();
                        }
                        Err(error) => self.notice = format!("Citation not added: {error}"),
                    }
                }
            }
            if let Some(((parent_id, child_id), source)) = remove_relationship_citation {
                if let Some(store) = self.store.as_mut() {
                    match store.remove_relationship_citation(&parent_id, &child_id, &source) {
                        Ok(()) => self.notice = "Citation removed.".into(),
                        Err(error) => self.notice = format!("Citation not removed: {error}"),
                    }
                }
            }
        }
        let siblings = echelon::family::siblings_of(&person.id, &self.links, &self.marriages);
        if !siblings.is_empty() {
            ui.add_space(14.0);
            card_frame(pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.heading("Siblings");
                for sibling in &siblings {
                    let Some(relative) = self.people.iter().find(|p| p.id == sibling.id) else {
                        continue;
                    };
                    let label = match sibling.kind {
                        echelon::family::SiblingKind::Full => "Full sibling",
                        echelon::family::SiblingKind::Half => "Half-sibling",
                        echelon::family::SiblingKind::Step => "Step-sibling",
                    };
                    let non_biological: Vec<&str> = sibling
                        .shared_parents
                        .iter()
                        .filter(|parent_id| {
                            let Some(store) = self.store.as_ref() else {
                                return false;
                            };
                            store
                                .relationship_type(parent_id, &person.id)
                                .ok()
                                .as_deref()
                                != Some("Biological")
                                || store
                                    .relationship_type(parent_id, &sibling.id)
                                    .ok()
                                    .as_deref()
                                    != Some("Biological")
                        })
                        .filter_map(|parent_id| {
                            self.people
                                .iter()
                                .find(|p| &p.id == parent_id)
                                .map(|p| p.name.as_str())
                        })
                        .collect();
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(&relative.name).clicked() {
                            navigate = Some(relative.id.clone());
                        }
                        ui.small(label);
                        if !non_biological.is_empty() {
                            ui.small(format!(
                                "(via {} — not Biological on both sides)",
                                non_biological.join(", ")
                            ));
                        }
                    });
                }
            });
        }
        if let Some(id) = navigate {
            self.select_person(id);
        }
    }

    fn draw_profile_timeline(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        let mut timeline_people = std::collections::HashSet::from([person.id.clone()]);
        if self.timeline_family_scope {
            timeline_people.extend(self.cached_parents(&person.id));
            timeline_people.extend(
                self.links
                    .iter()
                    .filter(|(parent, _)| parent == &person.id)
                    .map(|(_, child)| child.clone()),
            );
            for marriage in &self.marriages {
                if marriage.person == person.id {
                    timeline_people.extend(marriage.partner.iter().cloned());
                } else if marriage.partner.as_deref() == Some(person.id.as_str()) {
                    timeline_people.insert(marriage.person.clone());
                }
            }
        }
        let (mut profile_events, sources, mut profile_facts) = self
            .store
            .as_ref()
            .map(|store| {
                let events = store
                    .load_events()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|event| {
                        timeline_people.contains(&event.person)
                            || event
                                .partner
                                .as_ref()
                                .is_some_and(|id| timeline_people.contains(id))
                    })
                    .collect::<Vec<_>>();
                let facts = timeline_people
                    .iter()
                    .flat_map(|id| store.load_facts(id).unwrap_or_default())
                    .collect::<Vec<_>>();
                (events, store.load_sources().unwrap_or_default(), facts)
            })
            .unwrap_or_default();
        profile_events.sort_by_key(timeline_date_key);
        profile_facts.sort_by_key(|fact| timeline_text_date_key(fact.date.as_deref(), &fact.id));
        let place_filter = self.timeline_place_filter.trim().to_lowercase();
        profile_events.retain(|event| {
            place_filter.is_empty()
                || event
                    .place
                    .as_deref()
                    .is_some_and(|place| place.to_lowercase().contains(&place_filter))
        });
        profile_facts.retain(|fact| {
            place_filter.is_empty()
                || fact
                    .place
                    .as_deref()
                    .is_some_and(|place| place.to_lowercase().contains(&place_filter))
        });
        if let Some(source_id) = self.timeline_source_filter.as_deref() {
            profile_events.retain(|event| event.source.as_deref() == Some(source_id));
            profile_facts.retain(|fact| {
                fact.citations
                    .iter()
                    .any(|citation| citation.source == source_id)
            });
        }
        let mut navigate = None;
        let mut add_event = false;
        let mut delete_event = None;
        let mut save_event = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Timeline");
            ui.horizontal_wrapped(|ui| {
                ui.label("Person");
                egui::ComboBox::from_id_salt("timeline_person_filter")
                    .selected_text(&person.name)
                    .show_ui(ui, |ui| {
                        for candidate in &self.people {
                            if ui
                                .selectable_label(candidate.id == person.id, &candidate.name)
                                .clicked()
                            {
                                navigate = Some(candidate.id.clone());
                            }
                        }
                    });
                ui.checkbox(&mut self.timeline_family_scope, "Include immediate family");
                ui.label("Place");
                ui.add(
                    egui::TextEdit::singleline(&mut self.timeline_place_filter)
                        .hint_text("Filter place")
                        .desired_width(150.0),
                );
                egui::ComboBox::from_id_salt("timeline_source_filter")
                    .selected_text(
                        self.timeline_source_filter
                            .as_deref()
                            .and_then(|id| sources.iter().find(|source| source.id == id))
                            .map(|source| source.title.as_str())
                            .unwrap_or("Any source"),
                    )
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.timeline_source_filter,
                            None,
                            "Any source",
                        );
                        for source in &sources {
                            ui.selectable_value(
                                &mut self.timeline_source_filter,
                                Some(source.id.clone()),
                                &source.title,
                            );
                        }
                    });
            });
            ui.label(egui::RichText::new(if self.timeline_family_scope {
                "Showing this person and immediate family."
            } else {
                "Showing this person. Enable family to include parents, partners, and children."
            }).small().color(pal.muted));
            ui.add_space(10.0);
            if self.timeline_source_filter.is_none() {
                for (label, date, place) in [
                    ("Birth", &person.birth_date, &person.birth_place),
                    ("Death", &person.death_date, &person.death_place),
                ] {
                    if place_filter.is_empty()
                        || place
                            .as_deref()
                            .is_some_and(|place| place.to_lowercase().contains(&place_filter))
                    {
                        ui.label(format!(
                            "{label}: {}",
                            [date.as_deref(), place.as_deref()]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join(" · ")
                        ));
                    }
                }
            }
            for event in &profile_events {
                let other = event
                    .partner
                    .as_ref()
                    .and_then(|id| self.people.iter().find(|p| &p.id == id));
                ui.horizontal_wrapped(|ui| {
                    let mut description = event.kind.clone();
                    if let Some(date) = &event.date {
                        description.push_str(&format!(" · {date}"));
                    }
                    if let Some(place) = &event.place {
                        description.push_str(&format!(" · {place}"));
                    }
                    ui.label(description);
                    if let Some(date) = event.date.as_deref()
                        && let Some(qualifier) = date_uncertainty_label(date)
                    {
                        ui.small(egui::RichText::new(qualifier).color(pal.accent_deep));
                    }
                    if event.person != person.id
                        && let Some(recorded_person) =
                            self.people.iter().find(|candidate| candidate.id == event.person)
                    {
                        ui.small(format!("· {}", recorded_person.name));
                    }
                    if let Some(other) = other {
                        if ui.link(format!("with {}", other.name)).clicked() {
                            navigate = Some(other.id.clone());
                        }
                    }
                    if event.kind.trim().eq_ignore_ascii_case("marriage")
                        || event.kind.trim().eq_ignore_ascii_case("marr")
                    {
                        ui.small("Manage in Spouses & marriage");
                    } else {
                        if ui.small_button("Edit").clicked() {
                            self.editing_event = Some(event.id.clone());
                            self.event_kind = event.kind.clone();
                            self.event_date = event.date.clone().unwrap_or_default();
                            self.event_place = event.place.clone().unwrap_or_default();
                            self.event_source = event.source.clone();
                            self.event_partner = event.partner.clone();
                        }
                        if ui.small_button("Remove…").clicked() {
                            self.pending_delete_event = Some(event.id.clone());
                        }
                    }
                });
                if self.editing_event.as_deref() == Some(event.id.as_str()) {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.event_kind)
                                .hint_text("Event type"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.event_date).hint_text("Date"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.event_place)
                                .hint_text("Place"),
                        );
                        source_picker(ui, ("edit_event_source", &event.id), &sources, &mut self.event_source, &mut self.event_source_query);
                    });
                    let excluded = std::collections::HashSet::from([event.person.as_str()]);
                    ui.horizontal(|ui| {
                        ui.label("Other person (optional)");
                        person_picker(
                            ui,
                            ("edit_event_partner", &event.id),
                            &self.people,
                            &excluded,
                            &mut self.event_partner,
                            &mut self.event_partner_query,
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Save event").clicked() {
                            save_event = Some(event.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_event = None;
                        }
                    });
                }
                if self.pending_delete_event.as_deref() == Some(event.id.as_str()) {
                    ui.label("Remove this event and its source citation? You can undo this in Recent edits.");
                    ui.horizontal(|ui| {
                        if ui.button("Confirm remove event").clicked() { delete_event = Some(event.id.clone()); }
                        if ui.small_button("Keep event").clicked() { self.pending_delete_event = None; }
                    });
                }
                if let Some(source_id) = &event.source {
                    if let Some(source) = sources.iter().find(|source| &source.id == source_id)
                    {
                        ui.small(format!("  Source: {}", source.title));
                    }
                }
            }
            ui.separator();
            ui.label(egui::RichText::new("Facts and claims").strong());
            for fact in &profile_facts {
                let recorded_person = self
                    .people
                    .iter()
                    .find(|candidate| candidate.id == fact.person);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&fact.kind).strong());
                    if let Some(value) = &fact.value {
                        ui.label(value);
                    }
                    if let Some(date) = &fact.date {
                        ui.label(format!("· {date}"));
                    }
                    let qualifier = fact.date_qualifier.trim();
                    if fact.date.is_some()
                        && !qualifier.is_empty()
                        && !qualifier.eq_ignore_ascii_case("exact")
                    {
                        let label = if qualifier.eq_ignore_ascii_case("about") {
                            "Approximate"
                        } else {
                            qualifier
                        };
                        ui.label(
                            egui::RichText::new(label)
                                .small()
                                .color(pal.accent_deep),
                        );
                    }
                    if let Some(place) = &fact.place {
                        ui.label(format!("· {place}"));
                    }
                    if let Some(recorded_person) = recorded_person
                        && recorded_person.id != person.id
                    {
                        ui.label(format!("· {}", recorded_person.name));
                    }
                    ui.small(&fact.status);
                });
                for citation in &fact.citations {
                    if let Some(source) = sources.iter().find(|source| source.id == citation.source)
                    {
                        ui.small(format!("  Source: {}", source.title));
                    }
                }
            }
            if self.editing_event.is_none() {
                ui.separator();
                ui.label(egui::RichText::new("Add life event").strong());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.event_kind)
                            .hint_text("Type (baptism, census…)")
                            .desired_width(145.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.event_date)
                            .hint_text("Date")
                            .desired_width(110.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.event_place)
                            .hint_text("Place (optional)")
                            .desired_width(160.0),
                    );
                    source_picker(ui, "event_source_picker", &sources, &mut self.event_source, &mut self.event_source_query);
                });
                let excluded = std::collections::HashSet::from([person.id.as_str()]);
                ui.horizontal(|ui| {
                    ui.label("Other person (optional)");
                    person_picker(
                        ui,
                        ("new_event_partner", &person.id),
                        &self.people,
                        &excluded,
                        &mut self.event_partner,
                        &mut self.event_partner_query,
                    );
                });
                if ui
                    .add_enabled(self.store.is_some(), egui::Button::new("Add event"))
                    .clicked()
                {
                    add_event = true;
                }
            }
        });
        if let Some(store) = self.store.as_mut() {
            if add_event {
                match store.add_event(
                    &self.event_kind,
                    &person.id,
                    self.event_partner.as_deref(),
                    Some(&self.event_date),
                    Some(&self.event_place),
                    self.event_source.as_deref(),
                ) {
                    Ok(_) => {
                        self.event_kind.clear();
                        self.event_date.clear();
                        self.event_place.clear();
                        self.event_partner = None;
                        self.event_partner_query.clear();
                        self.event_source = None;
                        self.notice = "Life event added.".into();
                    }
                    Err(error) => self.notice = format!("Could not add event: {error}"),
                }
            }
            if let Some(id) = delete_event {
                match store.delete_event(&id) {
                    Ok(()) => {
                        self.pending_delete_event = None;
                        self.notice = "Life event removed.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove event: {error}"),
                }
            }
            if let Some(id) = save_event {
                match store.update_event(
                    &id,
                    &self.event_kind,
                    self.event_partner.as_deref(),
                    Some(&self.event_date),
                    Some(&self.event_place),
                    self.event_source.as_deref(),
                ) {
                    Ok(()) => {
                        self.editing_event = None;
                        self.notice = "Life event updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update event: {error}"),
                }
            }
        }
        if let Some(id) = navigate {
            self.select_person(id);
        }
    }

    fn draw_profile_sources(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let sources = self
            .store
            .as_ref()
            .map(|store| store.load_sources().unwrap_or_default())
            .unwrap_or_default();
        let repositories = self
            .store
            .as_ref()
            .map(|store| store.load_repositories().unwrap_or_default())
            .unwrap_or_default();
        let collections = self
            .store
            .as_ref()
            .map(|store| store.load_collections().unwrap_or_default())
            .unwrap_or_default();
        let mut add_source = false;
        let mut save_source = None;
        let mut delete_source = None;
        let mut source_list_requested = false;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading("Sources");
                if ui.button("Export source list…").clicked() {
                    source_list_requested = true;
                }
            });
            ui.add_space(10.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.source_query)
                    .hint_text("Filter sources by title or details…")
                    .desired_width(ui.available_width()),
            );
            let source_filter = self.source_query.trim().to_lowercase();
            let matching_sources: Vec<_> =
                sources
                    .iter()
                    .filter(|source| {
                        source_filter.is_empty()
                            || source.title.to_lowercase().contains(&source_filter)
                            || source.detail.as_deref().is_some_and(|detail| {
                                detail.to_lowercase().contains(&source_filter)
                            })
                            || source.creator.as_deref().is_some_and(|creator| {
                                creator.to_lowercase().contains(&source_filter)
                            })
                            || source.repository.as_deref().is_some_and(|repository| {
                                repository.to_lowercase().contains(&source_filter)
                            })
                    })
                    .collect();
            egui::ScrollArea::vertical()
                .id_salt("research_source_list")
                .max_height(420.0)
                .show(ui, |ui| {
                    for source in matching_sources {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&source.title).strong());
                            if ui.small_button("Edit").clicked() {
                                self.editing_source = Some(source.id.clone());
                                self.source_title = source.title.clone();
                                self.source_detail = source.detail.clone().unwrap_or_default();
                                self.source_type = source.source_type.clone().unwrap_or_default();
                                self.source_creator = source.creator.clone().unwrap_or_default();
                                self.source_publication =
                                    source.publication.clone().unwrap_or_default();
                                self.source_repository =
                                    source.repository.clone().unwrap_or_default();
                                self.source_date = source.source_date.clone().unwrap_or_default();
                                self.source_transcription =
                                    source.transcription.clone().unwrap_or_default();
                                self.source_research_notes =
                                    source.research_notes.clone().unwrap_or_default();
                                self.source_quality = source.quality.clone().unwrap_or_default();
                                self.source_repository_id = source.repository_id.clone();
                                self.source_collection_id = source.collection_id.clone();
                            }
                            if ui.small_button("Remove").clicked() {
                                self.pending_delete_source = Some(source.id.clone());
                            }
                        });
                        if self.editing_source.as_deref() == Some(source.id.as_str()) {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.source_title)
                                    .hint_text("Source title"),
                            );
                            source_metadata_fields(
                                ui,
                                &mut self.source_detail,
                                &mut self.source_type,
                                &mut self.source_creator,
                                &mut self.source_publication,
                                &mut self.source_repository,
                                &mut self.source_date,
                                &mut self.source_transcription,
                                &mut self.source_research_notes,
                                &mut self.source_quality,
                                &repositories,
                                &mut self.source_repository_id,
                                &collections,
                                &mut self.source_collection_id,
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Save source").clicked() {
                                    save_source = Some(source.id.clone());
                                }
                                if ui.small_button("Cancel").clicked() {
                                    self.editing_source = None;
                                }
                            });
                        } else if let Some(detail) = &source.detail {
                            ui.small(detail);
                        }
                        let repository_name = source
                            .repository_id
                            .as_deref()
                            .and_then(|id| repositories.iter().find(|r| r.id == id))
                            .map(|r| r.name.as_str());
                        let collection_name = source
                            .collection_id
                            .as_deref()
                            .and_then(|id| collections.iter().find(|c| c.id == id))
                            .map(|c| c.name.as_str());
                        let metadata = [
                            source.source_type.as_deref(),
                            source.quality.as_deref(),
                            source.creator.as_deref(),
                            source.publication.as_deref(),
                            source.repository.as_deref(),
                            repository_name,
                            collection_name,
                            source.source_date.as_deref(),
                        ]
                        .into_iter()
                        .flatten()
                        .filter(|value| !value.trim().is_empty())
                        .collect::<Vec<_>>();
                        if !metadata.is_empty() {
                            ui.small(metadata.join(" · "));
                        }
                        if let Some(transcription) = &source.transcription {
                            if !transcription.trim().is_empty() {
                                ui.collapsing("Transcription", |ui| ui.label(transcription));
                            }
                        }
                        if let Some(notes) = &source.research_notes {
                            if !notes.trim().is_empty() {
                                ui.collapsing("Research notes", |ui| ui.label(notes));
                            }
                        }
                        if self.pending_delete_source.as_deref() == Some(source.id.as_str()) {
                            ui.label(
                        "Remove this source? Events keep their details but lose this citation.",
                    );
                            ui.horizontal(|ui| {
                                if ui.button("Confirm remove source").clicked() {
                                    delete_source = Some(source.id.clone());
                                }
                                if ui.small_button("Keep source").clicked() {
                                    self.pending_delete_source = None;
                                }
                            });
                        }
                    }
                });
            if self.editing_source.is_none() {
                ui.separator();
                ui.label(egui::RichText::new("Add source").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.source_title)
                        .hint_text("Title (book, record, archive…)")
                        .desired_width(ui.available_width()),
                );
                source_metadata_fields(
                    ui,
                    &mut self.source_detail,
                    &mut self.source_type,
                    &mut self.source_creator,
                    &mut self.source_publication,
                    &mut self.source_repository,
                    &mut self.source_date,
                    &mut self.source_transcription,
                    &mut self.source_research_notes,
                    &mut self.source_quality,
                    &repositories,
                    &mut self.source_repository_id,
                    &collections,
                    &mut self.source_collection_id,
                );
                if ui
                    .add_enabled(self.store.is_some(), egui::Button::new("Add source"))
                    .clicked()
                {
                    add_source = true;
                }
            }
        });
        if source_list_requested {
            let stem = Path::new(&self.database_path)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            self.report_kind = ReportKind::SourceList;
            self.report_export_name =
                format!("{}-{}", stem, ReportKind::SourceList.default_filename());
            self.picker_dir = Path::new(&self.database_path)
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf();
            self.set_database_task(Some(PickerTab::ExportReport));
            self.view = MainView::Database;
            return;
        }
        if let Some(store) = self.store.as_mut() {
            if add_source {
                match store.add_source_with_metadata(
                    &self.source_title,
                    Some(&self.source_detail),
                    Some(&self.source_type),
                    Some(&self.source_creator),
                    Some(&self.source_publication),
                    Some(&self.source_repository),
                    Some(&self.source_date),
                    Some(&self.source_transcription),
                    Some(&self.source_research_notes),
                    Some(&self.source_quality),
                ) {
                    Ok(source) => {
                        let linked = store
                            .set_source_repository(&source.id, self.source_repository_id.as_deref())
                            .and_then(|()| {
                                store.set_source_collection(
                                    &source.id,
                                    self.source_collection_id.as_deref(),
                                )
                            });
                        self.source_title.clear();
                        self.source_detail.clear();
                        self.source_type.clear();
                        self.source_creator.clear();
                        self.source_publication.clear();
                        self.source_repository.clear();
                        self.source_date.clear();
                        self.source_transcription.clear();
                        self.source_research_notes.clear();
                        self.source_quality.clear();
                        self.source_repository_id = None;
                        self.source_collection_id = None;
                        self.notice = match linked {
                            Ok(()) => "Source added.".into(),
                            Err(error) => {
                                format!(
                                    "Source added, but repository/collection link failed: {error}"
                                )
                            }
                        };
                    }
                    Err(error) => self.notice = format!("Could not add source: {error}"),
                }
            }
            if let Some(id) = save_source {
                match store.update_source_with_metadata(
                    &id,
                    &self.source_title,
                    Some(&self.source_detail),
                    Some(&self.source_type),
                    Some(&self.source_creator),
                    Some(&self.source_publication),
                    Some(&self.source_repository),
                    Some(&self.source_date),
                    Some(&self.source_transcription),
                    Some(&self.source_research_notes),
                    Some(&self.source_quality),
                ) {
                    Ok(_) => {
                        let linked = store
                            .set_source_repository(&id, self.source_repository_id.as_deref())
                            .and_then(|()| {
                                store.set_source_collection(
                                    &id,
                                    self.source_collection_id.as_deref(),
                                )
                            });
                        self.editing_source = None;
                        self.notice = match linked {
                            Ok(()) => "Source updated.".into(),
                            Err(error) => {
                                format!(
                                    "Source updated, but repository/collection link failed: {error}"
                                )
                            }
                        };
                    }
                    Err(error) => self.notice = format!("Could not update source: {error}"),
                }
            }
            if let Some(id) = delete_source {
                match store.delete_source(&id) {
                    Ok(()) => {
                        self.pending_delete_source = None;
                        if self.event_source.as_deref() == Some(id.as_str()) {
                            self.event_source = None;
                        }
                        self.notice = "Source removed; event citations were cleared.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove source: {error}"),
                }
            }
        }
        self.draw_repositories_and_collections(ui, pal, &repositories, &collections);
    }

    fn draw_repositories_and_collections(
        &mut self,
        ui: &mut egui::Ui,
        pal: Palette,
        repositories: &[echelon::Repository],
        collections: &[echelon::Collection],
    ) {
        ui.add_space(14.0);
        let mut add_repository = false;
        let mut save_repository = None;
        let mut delete_repository = None;
        let mut add_collection = false;
        let mut save_collection = None;
        let mut delete_collection = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Repositories & collections");
            ui.label(
                egui::RichText::new(
                    "Institutions, archives, and named record groups, kept once and linked \
                     from any source above.",
                )
                .color(pal.muted),
            );
            ui.add_space(8.0);
            ui.collapsing("Repositories", |ui| {
                if repositories.is_empty() {
                    ui.small("No repositories recorded yet.");
                }
                for repository in repositories {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&repository.name).strong());
                        if ui.small_button("Edit").clicked() {
                            self.editing_repository = Some(repository.id.clone());
                            self.repository_name = repository.name.clone();
                            self.repository_address =
                                repository.address.clone().unwrap_or_default();
                            self.repository_url = repository.url.clone().unwrap_or_default();
                            self.repository_contact =
                                repository.contact.clone().unwrap_or_default();
                            self.repository_notes = repository.notes.clone().unwrap_or_default();
                        }
                        if ui.small_button("Remove").clicked() {
                            self.pending_delete_repository = Some(repository.id.clone());
                        }
                    });
                    if self.editing_repository.as_deref() == Some(repository.id.as_str()) {
                        repository_fields(
                            ui,
                            &mut self.repository_name,
                            &mut self.repository_address,
                            &mut self.repository_url,
                            &mut self.repository_contact,
                            &mut self.repository_notes,
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Save repository").clicked() {
                                save_repository = Some(repository.id.clone());
                            }
                            if ui.small_button("Cancel").clicked() {
                                self.editing_repository = None;
                            }
                        });
                    } else {
                        let metadata = [
                            repository.address.as_deref(),
                            repository.url.as_deref(),
                            repository.contact.as_deref(),
                        ]
                        .into_iter()
                        .flatten()
                        .filter(|value| !value.trim().is_empty())
                        .collect::<Vec<_>>();
                        if !metadata.is_empty() {
                            ui.small(metadata.join(" · "));
                        }
                    }
                    if self.pending_delete_repository.as_deref() == Some(repository.id.as_str()) {
                        ui.label(
                            "Remove this repository? Collections and sources keep their data \
                             but lose this link.",
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Confirm remove repository").clicked() {
                                delete_repository = Some(repository.id.clone());
                            }
                            if ui.small_button("Keep repository").clicked() {
                                self.pending_delete_repository = None;
                            }
                        });
                    }
                }
                if self.editing_repository.is_none() {
                    ui.separator();
                    ui.label(egui::RichText::new("Add repository").strong());
                    repository_fields(
                        ui,
                        &mut self.repository_name,
                        &mut self.repository_address,
                        &mut self.repository_url,
                        &mut self.repository_contact,
                        &mut self.repository_notes,
                    );
                    if ui
                        .add_enabled(
                            self.store.is_some() && !self.repository_name.trim().is_empty(),
                            egui::Button::new("Add repository"),
                        )
                        .clicked()
                    {
                        add_repository = true;
                    }
                }
            });
            ui.add_space(8.0);
            ui.collapsing("Collections", |ui| {
                if collections.is_empty() {
                    ui.small("No collections recorded yet.");
                }
                for collection in collections {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&collection.name).strong());
                        if ui.small_button("Edit").clicked() {
                            self.editing_collection = Some(collection.id.clone());
                            self.collection_name = collection.name.clone();
                            self.collection_description =
                                collection.description.clone().unwrap_or_default();
                            self.collection_repository_id = collection.repository.clone();
                        }
                        if ui.small_button("Remove").clicked() {
                            self.pending_delete_collection = Some(collection.id.clone());
                        }
                    });
                    if self.editing_collection.as_deref() == Some(collection.id.as_str()) {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.collection_name)
                                .hint_text("Name")
                                .desired_width(ui.available_width()),
                        );
                        repository_picker(
                            ui,
                            ("collection_repository_picker", &collection.id),
                            repositories,
                            &mut self.collection_repository_id,
                        );
                        ui.add(
                            egui::TextEdit::multiline(&mut self.collection_description)
                                .hint_text("Description (optional)")
                                .desired_rows(2)
                                .desired_width(ui.available_width()),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Save collection").clicked() {
                                save_collection = Some(collection.id.clone());
                            }
                            if ui.small_button("Cancel").clicked() {
                                self.editing_collection = None;
                            }
                        });
                    } else {
                        let repository_name = collection
                            .repository
                            .as_deref()
                            .and_then(|id| repositories.iter().find(|r| r.id == id))
                            .map(|r| r.name.as_str());
                        if let Some(name) = repository_name {
                            ui.small(name);
                        }
                        if let Some(description) = &collection.description {
                            if !description.trim().is_empty() {
                                ui.small(description);
                            }
                        }
                    }
                    if self.pending_delete_collection.as_deref() == Some(collection.id.as_str()) {
                        ui.label(
                            "Remove this collection? Sources keep their data but lose this link.",
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Confirm remove collection").clicked() {
                                delete_collection = Some(collection.id.clone());
                            }
                            if ui.small_button("Keep collection").clicked() {
                                self.pending_delete_collection = None;
                            }
                        });
                    }
                }
                if self.editing_collection.is_none() {
                    ui.separator();
                    ui.label(egui::RichText::new("Add collection").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.collection_name)
                            .hint_text("Name")
                            .desired_width(ui.available_width()),
                    );
                    repository_picker(
                        ui,
                        "new_collection_repository_picker",
                        repositories,
                        &mut self.collection_repository_id,
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut self.collection_description)
                            .hint_text("Description (optional)")
                            .desired_rows(2)
                            .desired_width(ui.available_width()),
                    );
                    if ui
                        .add_enabled(
                            self.store.is_some() && !self.collection_name.trim().is_empty(),
                            egui::Button::new("Add collection"),
                        )
                        .clicked()
                    {
                        add_collection = true;
                    }
                }
            });
        });
        if let Some(store) = self.store.as_mut() {
            if add_repository {
                match store.add_repository(
                    &self.repository_name,
                    Some(&self.repository_address),
                    Some(&self.repository_url),
                    Some(&self.repository_contact),
                    Some(&self.repository_notes),
                ) {
                    Ok(_) => {
                        self.repository_name.clear();
                        self.repository_address.clear();
                        self.repository_url.clear();
                        self.repository_contact.clear();
                        self.repository_notes.clear();
                        self.notice = "Repository added.".into();
                    }
                    Err(error) => self.notice = format!("Could not add repository: {error}"),
                }
            }
            if let Some(id) = save_repository {
                match store.update_repository(
                    &id,
                    &self.repository_name,
                    Some(&self.repository_address),
                    Some(&self.repository_url),
                    Some(&self.repository_contact),
                    Some(&self.repository_notes),
                ) {
                    Ok(()) => {
                        self.editing_repository = None;
                        self.notice = "Repository updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update repository: {error}"),
                }
            }
            if let Some(id) = delete_repository {
                match store.delete_repository(&id) {
                    Ok(()) => {
                        self.pending_delete_repository = None;
                        self.notice =
                            "Repository removed; collections and sources keep their data.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove repository: {error}"),
                }
            }
            if add_collection {
                match store.add_collection(
                    self.collection_repository_id.as_deref(),
                    &self.collection_name,
                    Some(&self.collection_description),
                ) {
                    Ok(_) => {
                        self.collection_name.clear();
                        self.collection_description.clear();
                        self.collection_repository_id = None;
                        self.notice = "Collection added.".into();
                    }
                    Err(error) => self.notice = format!("Could not add collection: {error}"),
                }
            }
            if let Some(id) = save_collection {
                match store.update_collection(
                    &id,
                    self.collection_repository_id.as_deref(),
                    &self.collection_name,
                    Some(&self.collection_description),
                ) {
                    Ok(()) => {
                        self.editing_collection = None;
                        self.notice = "Collection updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update collection: {error}"),
                }
            }
            if let Some(id) = delete_collection {
                match store.delete_collection(&id) {
                    Ok(()) => {
                        self.pending_delete_collection = None;
                        self.notice = "Collection removed; sources keep their data.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove collection: {error}"),
                }
            }
        }
    }

    fn draw_profile_media(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        let media = self
            .store
            .as_ref()
            .map(|store| store.load_media().unwrap_or_default())
            .unwrap_or_default();
        let sources = self
            .store
            .as_ref()
            .map(|store| store.load_sources().unwrap_or_default())
            .unwrap_or_default();
        let mut add_media = false;
        let mut save_media = None;
        let mut delete_media = None;
        let mut link_person = None;
        let mut unlink_person = None;
        let mut relocate_media = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Media");
            ui.label(
                egui::RichText::new(
                    "Images, documents, audio, and video, kept by reference to the original \
                     file. Echelon never copies, moves, or edits the file itself.",
                )
                .color(pal.muted),
            );
            ui.add_space(10.0);
            if media.is_empty() {
                ui.label("No media yet.");
            }
            egui::ScrollArea::vertical()
                .id_salt("profile_media_list")
                .max_height(480.0)
                .show(ui, |ui| {
                    for item in &media {
                        self.draw_media_item(
                            ui,
                            pal,
                            item,
                            &sources,
                            &mut save_media,
                            &mut delete_media,
                            &mut link_person,
                            &mut unlink_person,
                        );
                        ui.add_space(8.0);
                    }
                });
            ui.separator();
            ui.label(egui::RichText::new("Add media").strong());
            if self.media_new_path.is_empty() {
                if ui.button("Choose file…").clicked() {
                    self.media_picker_open = true;
                    self.media_picker_location = self.media_picker_dir.display().to_string();
                    self.media_picker_location_error = None;
                }
            } else {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.media_new_path).strong());
                    if ui.small_button("Change file…").clicked() {
                        self.media_picker_open = true;
                    }
                });
            }
            if self.media_picker_open {
                if self.relocating_media.is_some() {
                    ui.label(egui::RichText::new("Choose the file's new location:").strong());
                }
                if let Some(path) = file_browser(
                    ui,
                    pal,
                    &mut self.media_picker_dir,
                    &mut self.media_picker_location,
                    &mut self.media_picker_location_error,
                    |_| true,
                    "No files in this folder.",
                ) {
                    if let Some(id) = self.relocating_media.take() {
                        relocate_media = Some((id, path.display().to_string()));
                    } else {
                        self.media_new_kind = guess_media_kind(&path.display().to_string()).into();
                        self.media_new_path = path.display().to_string();
                    }
                    self.media_picker_open = false;
                }
            }
            if !self.media_new_path.is_empty() {
                media_kind_picker(ui, "new_media_kind", &mut self.media_new_kind);
                ui.add(
                    egui::TextEdit::singleline(&mut self.media_new_caption)
                        .hint_text("Caption (optional)")
                        .desired_width(ui.available_width()),
                );
                ui.horizontal(|ui| {
                    ui.label("Date");
                    ui.add(egui::TextEdit::singleline(&mut self.media_new_date));
                    ui.label("Place");
                    ui.add(egui::TextEdit::singleline(&mut self.media_new_place));
                });
                source_picker(
                    ui,
                    "new_media_source",
                    &sources,
                    &mut self.media_new_source_id,
                    &mut self.media_source_query,
                );
                ui.add(
                    egui::TextEdit::multiline(&mut self.media_new_notes)
                        .hint_text("Transcription or description (optional)")
                        .desired_rows(2)
                        .desired_width(ui.available_width()),
                );
                ui.label("People shown or concerned:");
                ui.horizontal_wrapped(|ui| {
                    for id in &self.media_new_people {
                        let name = self
                            .people
                            .iter()
                            .find(|p| &p.id == id)
                            .map(|p| p.name.as_str())
                            .unwrap_or("Unknown");
                        ui.label(name);
                    }
                });
                let excluded: std::collections::HashSet<&str> =
                    self.media_new_people.iter().map(String::as_str).collect();
                let mut chosen = None;
                person_picker(
                    ui,
                    "new_media_person",
                    &self.people,
                    &excluded,
                    &mut chosen,
                    &mut self.media_people_query,
                );
                if let Some(id) = chosen {
                    self.media_new_people.push(id);
                }
                if !self.media_new_people.contains(&person.id) {
                    if ui
                        .small_button(format!("Add {} to this list", person.name))
                        .clicked()
                    {
                        self.media_new_people.push(person.id.clone());
                    }
                }
                if ui
                    .add_enabled(self.store.is_some(), egui::Button::new("Add media"))
                    .clicked()
                {
                    add_media = true;
                }
            }
        });
        if let Some(store) = self.store.as_mut() {
            if add_media {
                match store.add_media(
                    &self.media_new_path,
                    &self.media_new_kind,
                    Some(&self.media_new_caption),
                    Some(&self.media_new_date),
                    Some(&self.media_new_place),
                    self.media_new_source_id.as_deref(),
                    Some(&self.media_new_notes),
                    &self.media_new_people,
                ) {
                    Ok(_) => {
                        self.media_new_path.clear();
                        self.media_new_kind = "Image".into();
                        self.media_new_caption.clear();
                        self.media_new_date.clear();
                        self.media_new_place.clear();
                        self.media_new_source_id = None;
                        self.media_new_notes.clear();
                        self.media_new_people.clear();
                        self.notice = "Media added.".into();
                    }
                    Err(error) => self.notice = format!("Could not add media: {error}"),
                }
            }
            if let Some(id) = save_media {
                match store.update_media(
                    &id,
                    Some(&self.media_edit_caption),
                    Some(&self.media_edit_date),
                    Some(&self.media_edit_place),
                    self.media_edit_source_id.as_deref(),
                    Some(&self.media_edit_notes),
                ) {
                    Ok(()) => {
                        self.editing_media = None;
                        self.notice = "Media updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update media: {error}"),
                }
            }
            if let Some(id) = delete_media {
                match store.delete_media(&id) {
                    Ok(()) => {
                        self.pending_delete_media = None;
                        self.notice = "Media removed.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove media: {error}"),
                }
            }
            if let Some((media_id, person_id)) = link_person {
                if let Err(error) = store.link_media_person(&media_id, &person_id) {
                    self.notice = format!("Could not link person to media: {error}");
                }
            }
            if let Some((media_id, person_id)) = unlink_person {
                if let Err(error) = store.unlink_media_person(&media_id, &person_id) {
                    self.notice = format!("Could not unlink person from media: {error}");
                }
            }
            if let Some((id, path)) = relocate_media {
                match store.set_media_path(&id, &path) {
                    Ok(()) => self.notice = "Media file relocated.".into(),
                    Err(error) => self.notice = format!("Could not relocate media file: {error}"),
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_media_item(
        &mut self,
        ui: &mut egui::Ui,
        pal: Palette,
        item: &echelon::Media,
        sources: &[echelon::Source],
        save_media: &mut Option<String>,
        delete_media: &mut Option<String>,
        link_person: &mut Option<(String, String)>,
        unlink_person: &mut Option<(String, String)>,
    ) {
        let missing = !Path::new(&item.path).exists();
        egui::Frame::new()
            .fill(pal.card)
            .corner_radius(8)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if item.kind == "Image" && !missing {
                        ui.add(
                            egui::Image::from_uri(format!("file://{}", item.path))
                                .fit_to_exact_size(egui::vec2(72.0, 72.0))
                                .corner_radius(4),
                        );
                    } else {
                        ui.label(egui::RichText::new(format!("[{}]", item.kind)).strong());
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(
                                item.caption.clone().unwrap_or_else(|| item.path.clone()),
                            )
                            .strong(),
                        );
                        ui.small(&item.path);
                    });
                });
                if missing {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(
                                "⚠ File not found. It may have been moved or deleted.",
                            )
                            .color(pal.accent_deep),
                        );
                        if ui.small_button("Locate file…").clicked() {
                            self.relocating_media = Some(item.id.clone());
                            self.media_picker_open = true;
                            self.media_picker_location =
                                self.media_picker_dir.display().to_string();
                            self.media_picker_location_error = None;
                        }
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    if let Some(date) = item.media_date.as_deref().filter(|d| !d.trim().is_empty())
                    {
                        ui.small(date);
                    }
                    if let Some(place) = item.place.as_deref().filter(|p| !p.trim().is_empty()) {
                        ui.small(format!("· {place}"));
                    }
                    if let Some(source) = item
                        .source_id
                        .as_deref()
                        .and_then(|id| sources.iter().find(|source| source.id == id))
                    {
                        ui.small(format!("· Source: {}", source.title));
                    }
                });
                if !item.people.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.small("People:");
                        for id in &item.people {
                            let name = self
                                .people
                                .iter()
                                .find(|p| &p.id == id)
                                .map(|p| p.name.as_str())
                                .unwrap_or("Unknown");
                            ui.small(name);
                            if ui.small_button("×").clicked() {
                                *unlink_person = Some((item.id.clone(), id.clone()));
                            }
                        }
                    });
                }
                if let Some(notes) = item.notes.as_deref().filter(|n| !n.trim().is_empty()) {
                    ui.label(egui::RichText::new(notes).color(pal.muted));
                }
                ui.horizontal(|ui| {
                    if item.kind == "Image" && !missing {
                        let viewing = self.viewing_media.as_deref() == Some(item.id.as_str());
                        if ui
                            .small_button(if viewing { "Hide" } else { "View" })
                            .clicked()
                        {
                            self.viewing_media = if viewing { None } else { Some(item.id.clone()) };
                        }
                    }
                    if ui.small_button("Edit").clicked() {
                        self.editing_media = Some(item.id.clone());
                        self.media_edit_caption = item.caption.clone().unwrap_or_default();
                        self.media_edit_date = item.media_date.clone().unwrap_or_default();
                        self.media_edit_place = item.place.clone().unwrap_or_default();
                        self.media_edit_source_id = item.source_id.clone();
                        self.media_edit_notes = item.notes.clone().unwrap_or_default();
                    }
                    if ui.small_button("Remove").clicked() {
                        self.pending_delete_media = Some(item.id.clone());
                    }
                });
                if self.viewing_media.as_deref() == Some(item.id.as_str()) {
                    ui.add(
                        egui::Image::from_uri(format!("file://{}", item.path))
                            .max_width(ui.available_width().min(640.0)),
                    );
                }
                if self.editing_media.as_deref() == Some(item.id.as_str()) {
                    ui.separator();
                    ui.add(
                        egui::TextEdit::singleline(&mut self.media_edit_caption)
                            .hint_text("Caption")
                            .desired_width(ui.available_width()),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Date");
                        ui.add(egui::TextEdit::singleline(&mut self.media_edit_date));
                        ui.label("Place");
                        ui.add(egui::TextEdit::singleline(&mut self.media_edit_place));
                    });
                    source_picker(
                        ui,
                        ("edit_media_source", &item.id),
                        sources,
                        &mut self.media_edit_source_id,
                        &mut self.media_source_query,
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut self.media_edit_notes)
                            .hint_text("Transcription or description")
                            .desired_rows(2)
                            .desired_width(ui.available_width()),
                    );
                    let excluded: std::collections::HashSet<&str> =
                        item.people.iter().map(String::as_str).collect();
                    let mut chosen = None;
                    person_picker(
                        ui,
                        ("edit_media_person", &item.id),
                        &self.people,
                        &excluded,
                        &mut chosen,
                        &mut self.media_people_query,
                    );
                    if let Some(id) = chosen {
                        *link_person = Some((item.id.clone(), id));
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            *save_media = Some(item.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_media = None;
                        }
                    });
                }
                if self.pending_delete_media.as_deref() == Some(item.id.as_str()) {
                    ui.label("Remove this media record? The original file is never deleted.");
                    ui.horizontal(|ui| {
                        if ui.button("Confirm remove media").clicked() {
                            *delete_media = Some(item.id.clone());
                        }
                        if ui.small_button("Keep media").clicked() {
                            self.pending_delete_media = None;
                        }
                    });
                }
            });
    }

    fn draw_profile_notes(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        if self.notes_for.as_deref() != Some(person.id.as_str()) {
            self.notes_for = Some(person.id.clone());
            self.note_text = self
                .note_drafts
                .get(&person.id)
                .cloned()
                .unwrap_or_else(|| person.notes.clone().unwrap_or_default());
        }
        let mut save = false;
        let mut draft_changed = false;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Notes");
            ui.label("Private notes for this person. They stay in this database and are not exported to GEDCOM.");
            ui.add_space(8.0);
            draft_changed = ui.add_sized(
                [ui.available_width(), 240.0],
                egui::TextEdit::multiline(&mut self.note_text)
                    .hint_text("Research questions, context, or details to follow up…"),
            ).changed();
            let saved = person.notes.as_deref().unwrap_or_default();
            if self.note_text.trim() != saved {
                ui.small("Unsaved note changes");
            }
            if ui.add_enabled(
                self.store.is_some() && self.note_text.trim() != saved,
                egui::Button::new("Save notes (Ctrl/Cmd+S)"),
            ).clicked() {
                save = true;
            }
        });
        if draft_changed {
            self.note_drafts
                .insert(person.id.clone(), self.note_text.clone());
        }
        if save {
            self.save_note_draft(&person.id);
        }
    }

    fn save_note_draft(&mut self, person_id: &str) {
        let Some(notes) = self.note_drafts.get(person_id).cloned() else {
            return;
        };
        let current = self
            .people
            .iter()
            .find(|person| person.id == person_id)
            .and_then(|person| person.notes.clone())
            .unwrap_or_default();
        if notes.trim() == current {
            self.note_drafts.remove(person_id);
            if self.notes_for.as_deref() == Some(person_id) {
                self.note_text = current;
            }
            return;
        }
        let Some(store) = self.store.as_mut() else {
            return;
        };
        match store.update_notes(person_id, Some(&notes)) {
            Ok(()) => {
                if let Some(person) = self.people.iter_mut().find(|person| person.id == person_id) {
                    person.notes = (!notes.trim().is_empty()).then(|| notes.trim().to_owned());
                }
                if self.notes_for.as_deref() == Some(person_id) {
                    self.note_text = notes.trim().to_owned();
                }
                self.note_drafts.remove(person_id);
                self.search_cache = None;
                self.notice = "Person notes saved.".into();
            }
            Err(error) => self.notice = format!("Could not save notes: {error}"),
        }
    }

    fn draw_profile_facts(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        let person_id = person.id.clone();
        let (facts, sources) = self
            .store
            .as_ref()
            .map(|store| {
                (
                    store.load_facts(&person.id).unwrap_or_default(),
                    store.load_sources().unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        let mut add = false;
        let mut save = None;
        let mut delete = None;
        let mut cite = None;
        let mut remove_citation = None;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Facts and evidence");
            ui.label("Record each claim separately and attach every source that supports it.");
            ui.add_space(10.0);
            if facts.is_empty() {
                ui.label("No claims recorded here yet. Existing vital details remain on Overview.");
            }
            let grouped_facts = group_facts_by_kind(&facts);
            let mut kind_counts: std::collections::HashMap<&str, usize> =
                std::collections::HashMap::new();
            for fact in &facts {
                *kind_counts.entry(fact.kind.as_str()).or_insert(0) += 1;
            }
            let mut last_kind: Option<&str> = None;
            for fact in grouped_facts.iter().copied() {
                let count = kind_counts[fact.kind.as_str()];
                if last_kind != Some(fact.kind.as_str()) {
                    last_kind = Some(fact.kind.as_str());
                    if count > 1 {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} — {count} conflicting claims on record",
                                fact.kind
                            ))
                            .strong()
                            .color(pal.accent_deep),
                        );
                    }
                }
                ui.separator();
                if self.editing_fact.as_deref() == Some(fact.id.as_str()) {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fact_kind)
                                .hint_text("Fact type")
                                .desired_width(120.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fact_value)
                                .hint_text("Value")
                                .desired_width(150.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fact_date)
                                .hint_text("Date as recorded")
                                .desired_width(130.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fact_place)
                                .hint_text("Place as recorded")
                                .desired_width(170.0),
                        );
                    });
                    structured_place_fields(
                        ui,
                        &mut self.fact_place_locality,
                        &mut self.fact_place_region,
                        &mut self.fact_place_country,
                        &mut self.fact_place_latitude,
                        &mut self.fact_place_longitude,
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_note).hint_text("Claim notes"),
                    );
                    fact_date_qualifier_picker(
                        ui,
                        ("edit_fact_date_qualifier", &fact.id),
                        &mut self.fact_date_qualifier,
                    );
                    fact_status_picker(ui, ("edit_fact_status", &fact.id), &mut self.fact_status);
                    ui.horizontal(|ui| {
                        if ui.button("Save fact").clicked() {
                            save = Some(fact.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_fact = None;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&fact.kind).strong());
                        ui.small(format!("Conclusion: {}", fact.status));
                        if ui.small_button("Edit").clicked() {
                            self.editing_fact = Some(fact.id.clone());
                            self.fact_kind = fact.kind.clone();
                            self.fact_value = fact.value.clone().unwrap_or_default();
                            self.fact_date = fact.date.clone().unwrap_or_default();
                            self.fact_date_qualifier = fact.date_qualifier.clone();
                            self.fact_place = fact.place.clone().unwrap_or_default();
                            self.fact_place_locality = fact
                                .structured_place
                                .as_ref()
                                .and_then(|place| place.locality.clone())
                                .unwrap_or_default();
                            self.fact_place_region = fact
                                .structured_place
                                .as_ref()
                                .and_then(|place| place.region.clone())
                                .unwrap_or_default();
                            self.fact_place_country = fact
                                .structured_place
                                .as_ref()
                                .and_then(|place| place.country.clone())
                                .unwrap_or_default();
                            self.fact_place_latitude = fact
                                .structured_place
                                .as_ref()
                                .and_then(|place| place.latitude)
                                .map(|value| value.to_string())
                                .unwrap_or_default();
                            self.fact_place_longitude = fact
                                .structured_place
                                .as_ref()
                                .and_then(|place| place.longitude)
                                .map(|value| value.to_string())
                                .unwrap_or_default();
                            self.fact_note = fact.note.clone().unwrap_or_default();
                            self.fact_status = fact.status.clone();
                        }
                        if ui.small_button("Delete").clicked() {
                            delete = Some(fact.id.clone());
                        }
                        if ui.small_button("Add citation").clicked() {
                            self.fact_citing = Some(fact.id.clone());
                            self.fact_source = None;
                            self.fact_source_query.clear();
                            self.fact_citation_detail.clear();
                        }
                    });
                    let mut values = Vec::new();
                    if let Some(value) = fact.value.as_deref() {
                        values.push(value.to_owned());
                    }
                    if let Some(date) = fact.date.as_deref() {
                        let date = if fact.date_qualifier == "Exact" {
                            date.to_owned()
                        } else {
                            format!("{} {date}", fact.date_qualifier)
                        };
                        values.push(date);
                    }
                    if let Some(place) = fact.place.as_deref() {
                        values.push(place.to_owned());
                    }
                    let values = values.join(" · ");
                    if !values.is_empty() {
                        ui.label(values);
                    }
                    if let Some(place) = &fact.structured_place {
                        let hierarchy = [
                            place.locality.as_deref(),
                            place.region.as_deref(),
                            place.country.as_deref(),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(", ");
                        let coordinates = match (place.latitude, place.longitude) {
                            (Some(latitude), Some(longitude)) => {
                                format!("{latitude:.5}, {longitude:.5}")
                            }
                            (Some(latitude), None) => format!("lat {latitude:.5}"),
                            (None, Some(longitude)) => format!("lon {longitude:.5}"),
                            (None, None) => String::new(),
                        };
                        let summary = [hierarchy, coordinates]
                            .into_iter()
                            .filter(|part| !part.is_empty())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        if !summary.is_empty() {
                            ui.small(format!("Structured place: {summary}"));
                        }
                    }
                    if let Some(note) = &fact.note {
                        ui.small(note);
                    }
                    if fact.citations.is_empty() {
                        ui.small("No sources cited yet.");
                    } else {
                        for citation in &fact.citations {
                            let title = sources
                                .iter()
                                .find(|source| source.id == citation.source)
                                .map(|source| source.title.as_str())
                                .unwrap_or(citation.source.as_str());
                            ui.horizontal_wrapped(|ui| {
                                ui.small(format!("Source: {title}"));
                                if let Some(detail) = &citation.detail {
                                    ui.small(detail);
                                }
                                if ui.small_button("Remove citation").clicked() {
                                    remove_citation =
                                        Some((fact.id.clone(), citation.source.clone()));
                                }
                            });
                        }
                    }
                }
                if self.fact_citing.as_deref() == Some(fact.id.as_str()) {
                    ui.horizontal_wrapped(|ui| {
                        source_picker(
                            ui,
                            ("fact_source", &fact.id),
                            &sources,
                            &mut self.fact_source,
                            &mut self.fact_source_query,
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fact_citation_detail)
                                .hint_text("Page or citation detail")
                                .desired_width(180.0),
                        );
                        if ui
                            .add_enabled(
                                self.fact_source.is_some(),
                                egui::Button::new("Cite source"),
                            )
                            .clicked()
                        {
                            cite = Some(fact.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.fact_citing = None;
                        }
                    });
                }
            }
            if self.editing_fact.is_none() {
                ui.separator();
                ui.label(egui::RichText::new("Add a fact claim").strong());
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_kind)
                            .hint_text("Type (Birth…)")
                            .desired_width(120.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_value)
                            .hint_text("Value")
                            .desired_width(150.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_date)
                            .hint_text("Date as recorded")
                            .desired_width(130.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_place)
                            .hint_text("Place as recorded")
                            .desired_width(170.0),
                    );
                });
                structured_place_fields(
                    ui,
                    &mut self.fact_place_locality,
                    &mut self.fact_place_region,
                    &mut self.fact_place_country,
                    &mut self.fact_place_latitude,
                    &mut self.fact_place_longitude,
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.fact_note)
                        .hint_text("Why this claim matters or remains uncertain"),
                );
                fact_date_qualifier_picker(
                    ui,
                    "new_fact_date_qualifier",
                    &mut self.fact_date_qualifier,
                );
                fact_status_picker(ui, "new_fact_status", &mut self.fact_status);
                ui.horizontal_wrapped(|ui| {
                    source_picker(
                        ui,
                        "new_fact_source",
                        &sources,
                        &mut self.fact_source,
                        &mut self.fact_source_query,
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fact_citation_detail)
                            .hint_text("Page or citation detail")
                            .desired_width(180.0),
                    );
                    if ui
                        .add_enabled(
                            self.store.is_some() && !self.fact_kind.trim().is_empty(),
                            egui::Button::new("Add fact"),
                        )
                        .clicked()
                    {
                        add = true;
                    }
                });
            }
        });

        let structured_place_result = structured_place_from_inputs(
            &self.fact_place_locality,
            &self.fact_place_region,
            &self.fact_place_country,
            &self.fact_place_latitude,
            &self.fact_place_longitude,
        );
        if let Some(store) = self.store.as_mut() {
            if add {
                let place = match &structured_place_result {
                    Ok(place) => place.as_ref(),
                    Err(error) => {
                        self.notice = format!("Could not add fact: {error}");
                        None
                    }
                };
                if structured_place_result.is_ok() {
                    match store.add_fact_with_place_details(
                        &person_id,
                        &self.fact_kind,
                        Some(&self.fact_value),
                        Some(&self.fact_date),
                        &self.fact_date_qualifier,
                        Some(&self.fact_place),
                        place,
                        Some(&self.fact_note),
                        &self.fact_status,
                        self.fact_source.as_deref(),
                        Some(&self.fact_citation_detail),
                    ) {
                        Ok(fact) => {
                            if let Some(person) = self
                                .people
                                .iter_mut()
                                .find(|person| person.id == fact.person)
                            {
                                person.fact_texts.push(fact_search_text(&fact));
                            }
                            self.search_cache = None;
                            self.fact_kind = "Birth".into();
                            self.fact_value.clear();
                            self.fact_date.clear();
                            self.fact_date_qualifier = "Exact".into();
                            self.fact_place.clear();
                            self.fact_place_locality.clear();
                            self.fact_place_region.clear();
                            self.fact_place_country.clear();
                            self.fact_place_latitude.clear();
                            self.fact_place_longitude.clear();
                            self.fact_note.clear();
                            self.fact_status = "Working".into();
                            self.fact_source = None;
                            self.fact_source_query.clear();
                            self.fact_citation_detail.clear();
                            self.notice = "Fact added.".into();
                        }
                        Err(error) => self.notice = format!("Could not add fact: {error}"),
                    }
                }
            }
            if let Some(id) = save {
                let place = match &structured_place_result {
                    Ok(place) => place.as_ref(),
                    Err(error) => {
                        self.notice = format!("Could not update fact: {error}");
                        None
                    }
                };
                if structured_place_result.is_ok() {
                    match store.update_fact_with_place_details(
                        &id,
                        &self.fact_kind,
                        Some(&self.fact_value),
                        Some(&self.fact_date),
                        &self.fact_date_qualifier,
                        Some(&self.fact_place),
                        place,
                        Some(&self.fact_note),
                        &self.fact_status,
                    ) {
                        Ok(()) => {
                            if let Some(person) =
                                self.people.iter_mut().find(|person| person.id == person_id)
                            {
                                if let Some(fact) = facts.iter().find(|fact| fact.id == id) {
                                    if let Some(index) = person
                                        .fact_texts
                                        .iter()
                                        .position(|text| text == &fact_search_text(fact))
                                    {
                                        let mut updated = fact.clone();
                                        updated.kind = self.fact_kind.trim().to_owned();
                                        updated.value = clean_fact_text(&self.fact_value);
                                        updated.date = clean_fact_text(&self.fact_date);
                                        updated.date_qualifier = self.fact_date_qualifier.clone();
                                        updated.place = clean_fact_text(&self.fact_place);
                                        updated.structured_place = structured_place_result
                                            .as_ref()
                                            .ok()
                                            .and_then(|place| place.clone());
                                        updated.note = clean_fact_text(&self.fact_note);
                                        updated.status = self.fact_status.clone();
                                        person.fact_texts[index] = fact_search_text(&updated);
                                    }
                                }
                            }
                            self.search_cache = None;
                            self.editing_fact = None;
                            self.notice = "Fact updated.".into();
                        }
                        Err(error) => self.notice = format!("Could not update fact: {error}"),
                    }
                }
            }
            if let Some(id) = delete {
                match store.delete_fact(&id) {
                    Ok(()) => {
                        if let Some(person) =
                            self.people.iter_mut().find(|person| person.id == person_id)
                        {
                            if let Some(fact) = facts.iter().find(|fact| fact.id == id) {
                                person
                                    .fact_texts
                                    .retain(|text| text != &fact_search_text(fact));
                            }
                        }
                        self.search_cache = None;
                        self.notice = "Fact deleted.".into();
                    }
                    Err(error) => self.notice = format!("Could not delete fact: {error}"),
                }
            }
            if let Some(id) = cite {
                if let Some(source) = self.fact_source.as_deref() {
                    match store.add_fact_citation(&id, source, Some(&self.fact_citation_detail)) {
                        Ok(()) => {
                            self.fact_citing = None;
                            self.fact_source = None;
                            self.fact_source_query.clear();
                            self.fact_citation_detail.clear();
                            self.notice = "Fact citation added.".into();
                        }
                        Err(error) => self.notice = format!("Could not cite fact: {error}"),
                    }
                }
            }
            if let Some((fact, source)) = remove_citation {
                match store.delete_fact_citation(&fact, &source) {
                    Ok(()) => self.notice = "Fact citation removed.".into(),
                    Err(error) => self.notice = format!("Could not remove citation: {error}"),
                }
            }
        }
    }

    fn draw_profile_research(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        if self.research_for.as_deref() != Some(person.id.as_str()) {
            self.research_for = Some(person.id.clone());
            self.research_new = self
                .research_drafts
                .get(&person.id)
                .cloned()
                .unwrap_or_default();
        }
        let items = self
            .store
            .as_ref()
            .and_then(|store| store.load_research_items(&person.id).ok())
            .unwrap_or_default();
        let mut add = false;
        let mut toggle = None;
        let mut remove = None;
        let mut save_edit = None;
        let mut draft_changed = false;
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Research checklist");
            ui.label("Keep track of records to find and questions to answer for this person.");
            ui.add_space(10.0);
            if items.is_empty() {
                ui.label("No research items yet.");
            }
            for item in &items {
                if self.editing_research.as_deref() == Some(item.id.as_str()) {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.research_edit_text)
                                .desired_width(ui.available_width() - 120.0),
                        );
                        if ui.button("Save").clicked() {
                            save_edit = Some(item.id.clone());
                        }
                        if ui.small_button("Cancel").clicked() {
                            self.editing_research = None;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        let mut done = item.done;
                        if ui.checkbox(&mut done, "").changed() {
                            toggle = Some((item.id.clone(), done));
                        }
                        let text = egui::RichText::new(&item.text);
                        ui.label(if item.done {
                            text.strikethrough()
                        } else {
                            text
                        });
                        if ui.small_button("Edit").clicked() {
                            self.editing_research = Some(item.id.clone());
                            self.research_edit_text = item.text.clone();
                        }
                        if ui.small_button("Remove").clicked() {
                            remove = Some(item.id.clone());
                        }
                    });
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.research_new)
                        .hint_text("Research question or next step…")
                        .desired_width(ui.available_width() - 90.0),
                );
                draft_changed = input.changed();
                if ui
                    .add_enabled(
                        self.store.is_some() && !self.research_new.trim().is_empty(),
                        egui::Button::new("Add item"),
                    )
                    .clicked()
                    || (input.has_focus()
                        && !self.research_new.trim().is_empty()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                {
                    add = true;
                }
            });
        });
        if draft_changed {
            self.research_drafts
                .insert(person.id.clone(), self.research_new.clone());
        }
        if let Some(store) = self.store.as_mut() {
            if add {
                match store.add_research_item(&person.id, &self.research_new) {
                    Ok(item) => {
                        if let Some(person) = self.people.iter_mut().find(|p| p.id == item.person) {
                            person.research_items.push(item.text);
                        }
                        self.search_cache = None;
                        self.research_new.clear();
                        self.research_drafts.remove(&person.id);
                        self.notice = "Research item added.".into();
                    }
                    Err(error) => self.notice = format!("Could not add research item: {error}"),
                }
            }
            if let Some((id, done)) = toggle {
                match store.set_research_item_done(&id, done) {
                    Ok(()) => {
                        self.notice = if done {
                            "Research item completed."
                        } else {
                            "Research item reopened."
                        }
                        .into()
                    }
                    Err(error) => self.notice = format!("Could not update research item: {error}"),
                }
            }
            if let Some(id) = save_edit {
                match store.update_research_item(&id, &self.research_edit_text) {
                    Ok(()) => {
                        if let Some(person) = self.people.iter_mut().find(|p| p.id == person.id) {
                            if let Some(current) = items.iter().find(|item| item.id == id) {
                                if let Some(text) = person
                                    .research_items
                                    .iter_mut()
                                    .find(|text| **text == current.text)
                                {
                                    *text = self.research_edit_text.trim().to_owned();
                                }
                            }
                        }
                        self.search_cache = None;
                        self.editing_research = None;
                        self.research_edit_text.clear();
                        self.notice = "Research item updated.".into();
                    }
                    Err(error) => self.notice = format!("Could not update research item: {error}"),
                }
            }
            if let Some(id) = remove {
                match store.delete_research_item(&id) {
                    Ok(()) => {
                        if let Some(person) = self.people.iter_mut().find(|p| p.id == person.id) {
                            if let Some(current) = items.iter().find(|item| item.id == id) {
                                person.research_items.retain(|text| text != &current.text);
                            }
                        }
                        self.search_cache = None;
                        if self.editing_research.as_deref() == Some(id.as_str()) {
                            self.editing_research = None;
                        }
                        self.notice = "Research item removed.".into();
                    }
                    Err(error) => self.notice = format!("Could not remove research item: {error}"),
                }
            }
        }
    }

    fn set_view(&mut self, view: MainView) {
        if self.view != view {
            self.pending_person_merge = None;
            if view != MainView::DatabaseHealth {
                self.pending_database_repair = false;
            }
        }
        if self.view == MainView::Database && view != MainView::Database {
            self.pending_switch = None;
            self.pending_import = None;
            self.pending_import_tree = None;
            self.pending_import_preview = None;
            self.import_selection.clear();
            self.picker_task = None;
        }
        self.view = view;
    }

    fn set_database_task(&mut self, task: Option<PickerTab>) {
        self.picker_task = task;
        self.pending_switch = None;
        self.pending_import = None;
        self.pending_import_tree = None;
        self.pending_import_preview = None;
        self.import_selection.clear();
        self.picker_location = self.picker_dir.display().to_string();
        self.picker_location_error = None;
    }

    fn draw_database_picker(&mut self, ui: &mut egui::Ui) {
        let mut confirmed = false;
        let mut import_confirmed = false;
        let mut export_requested = false;
        let mut tree_export_requested = false;
        let mut tree_export_png_requested = false;
        let mut report_export_requested = false;
        let mut recent_requested = None;
        let mut restore_requested = None;
        let pal = Palette::by_name(&self.theme_name);
        egui::ScrollArea::vertical()
            .id_salt("database_contents")
            .show(ui, |ui| {
                card_frame(pal).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 12.0;
                    ui.label(
                        egui::RichText::new("Current database")
                            .small()
                            .color(pal.muted),
                    );
                    egui::Frame::new()
                        .fill(pal.accent_tint)
                        .stroke(egui::Stroke::new(1.0_f32, pal.accent_deep))
                        .corner_radius(8)
                        .inner_margin(14)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let filename = Path::new(&self.database_path)
                                    .file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| self.database_path.clone());
                                ui.label(
                                    egui::RichText::new(filename)
                                        .size(22.0)
                                        .strong()
                                        .color(pal.accent_deep),
                                )
                                .on_hover_text(&self.database_path);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "·  {} {}",
                                        self.people.len(),
                                        if self.people.len() == 1 {
                                            "person"
                                        } else {
                                            "people"
                                        }
                                    ))
                                    .color(pal.muted),
                                );
                            });
                        });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Recent databases")
                                .small()
                                .color(pal.muted),
                        );
                        if ui.small_button("Browse…").clicked() {
                            self.set_database_task(Some(PickerTab::Open));
                        }
                    });
                    let current = Path::new(&self.database_path)
                        .canonicalize()
                        .unwrap_or_else(|_| std::path::PathBuf::from(&self.database_path));
                    let mut has_recents = false;
                    for path in self
                        .recent_databases
                        .iter()
                        .filter(|path| **path != current)
                    {
                        has_recents = true;
                        let filename = path.file_name().unwrap_or_default().to_string_lossy();
                        let folder = path
                            .parent()
                            .unwrap_or_else(|| Path::new(""))
                            .display()
                            .to_string();
                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(filename.as_ref()).frame(false))
                                .on_hover_text(path.display().to_string())
                                .clicked()
                            {
                                recent_requested = Some(path.clone());
                            }
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(folder).small().color(pal.muted),
                                )
                                .truncate(),
                            );
                        });
                    }
                    if !has_recents {
                        ui.label(
                            egui::RichText::new("Other databases you open will appear here.")
                                .small()
                                .color(pal.muted),
                        );
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        for task in [
                            PickerTab::New,
                            PickerTab::Import,
                            PickerTab::Export,
                            PickerTab::Backups,
                        ] {
                            if ui
                                .selectable_label(self.picker_task == Some(task), task.title())
                                .clicked()
                            {
                                self.set_database_task(Some(task));
                            }
                        }
                    });
                    let Some(task) = self.picker_task else {
                        return;
                    };
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.heading(task.title());
                        if ui.small_button("Close").clicked() {
                            self.set_database_task(None);
                        }
                    });
                    if self.picker_task.is_none() {
                        return;
                    }
                    ui.add_space(4.0);
                    if let Some(path) = self.pending_import.clone() {
                        ui.strong("Review GEDCOM import before writing:");
                        ui.label(
                            egui::RichText::new(path.display().to_string())
                                .monospace()
                                .color(pal.muted),
                        );
                        if let Some(preview) = &self.pending_import_preview {
                            ui.label(format!(
                                "{} people · {} parent links · {} partnerships · {} events · {} facts · {} sources · {} repositories · {} collections · {} media · {} unsupported records",
                                preview.people,
                                preview.relationships,
                                preview.marriages,
                                preview.events,
                                preview.facts,
                                preview.sources,
                                preview.repositories,
                                preview.collections,
                                preview.media,
                                preview.opaque_records,
                            ));
                            ui.label(format!(
                                "Potential duplicate candidates: {} · Conflicting details: {}",
                                preview.duplicate_candidates.len(),
                                preview.conflicts.len()
                            ));
                            if !preview.duplicate_candidates.is_empty() {
                                ui.strong("Name matches to review");
                                for candidate in preview.duplicate_candidates.iter().take(6) {
                                    ui.label(candidate);
                                }
                                if preview.duplicate_candidates.len() > 6 {
                                    ui.label(format!(
                                        "and {} more",
                                        preview.duplicate_candidates.len() - 6
                                    ));
                                }
                            }
                            if !preview.conflicts.is_empty() {
                                ui.strong("Possible detail conflicts");
                                for conflict in preview.conflicts.iter().take(6) {
                                    ui.label(conflict);
                                }
                                if preview.conflicts.len() > 6 {
                                    ui.label(format!(
                                        "and {} more",
                                        preview.conflicts.len() - 6
                                    ));
                                }
                            }
                            ui.label(
                                egui::RichText::new(
                                    "Import adds these records; duplicate candidates are not merged automatically.",
                                )
                                .small()
                                .color(pal.muted),
                            );
                            if let Some(tree) = &self.pending_import_tree {
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label("Choose who to import:");
                                    if ui.button("Select all").clicked() {
                                        for selected in self.import_selection.values_mut() {
                                            *selected = true;
                                        }
                                    }
                                    if ui.button("Select none").clicked() {
                                        for selected in self.import_selection.values_mut() {
                                            *selected = false;
                                        }
                                    }
                                    if ui.button("Select non-duplicates").clicked() {
                                        for person in &tree.people {
                                            self.import_selection.insert(
                                                person.xref.clone(),
                                                !preview.duplicate_xrefs.contains(&person.xref),
                                            );
                                        }
                                    }
                                });
                                egui::ScrollArea::vertical()
                                    .max_height(220.0)
                                    .id_salt("gedcom_import_people")
                                    .show(ui, |ui| {
                                        for person in &tree.people {
                                            ui.horizontal(|ui| {
                                                let selected = self
                                                    .import_selection
                                                    .entry(person.xref.clone())
                                                    .or_insert(true);
                                                ui.checkbox(selected, &person.name);
                                                if preview.duplicate_xrefs.contains(&person.xref)
                                                {
                                                    ui.label(
                                                        egui::RichText::new(
                                                            "possible duplicate",
                                                        )
                                                        .small()
                                                        .color(pal.muted),
                                                    );
                                                }
                                                if ui.small_button("+ family").clicked() {
                                                    for xref in immediate_family_xrefs(
                                                        tree,
                                                        &person.xref,
                                                    ) {
                                                        self.import_selection
                                                            .insert(xref, true);
                                                    }
                                                }
                                            });
                                        }
                                    });
                                let selected_count =
                                    self.import_selection.values().filter(|v| **v).count();
                                ui.label(format!(
                                    "{selected_count} of {} people selected for import.",
                                    tree.people.len()
                                ));
                            }
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Confirm import").clicked() {
                                import_confirmed = true;
                            }
                            if ui.button("Cancel").clicked() {
                                self.pending_import = None;
                                self.pending_import_tree = None;
                                self.pending_import_preview = None;
                                self.import_selection.clear();
                            }
                        });
                        return;
                    }
                    if let Some((path, create)) = self.pending_switch.clone() {
                        ui.strong(if create {
                            "Create and switch to:"
                        } else {
                            "Open this database:"
                        });
                        ui.label(
                            egui::RichText::new(path.display().to_string())
                                .monospace()
                                .color(pal.muted),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Unsaved text in the current form will be discarded.",
                            )
                            .color(pal.muted),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Confirm").clicked() {
                                confirmed = true;
                            }
                            if ui.button("Cancel").clicked() {
                                self.pending_switch = None;
                            }
                        });
                        return;
                    }

                    match task {
                        PickerTab::Backups => {
                            restore_requested = self.draw_backups(ui);
                        }

                        PickerTab::Open => {
                            ui.label(
                                egui::RichText::new(
                                    "Pick a database to open, or a folder to browse.",
                                )
                                .color(pal.muted),
                            );
                            if let Some(path) = file_browser(
                                ui,
                                pal,
                                &mut self.picker_dir,
                                &mut self.picker_location,
                                &mut self.picker_location_error,
                                |p| {
                                    p.extension()
                                        .is_some_and(|x| x == "ech" || x == "db" || x == "sqlite")
                                },
                                "No databases or folders here.",
                            ) {
                                self.pending_switch = Some((path, false));
                            }
                        }
                        PickerTab::New => {
                            ui.label(
                                egui::RichText::new(
                                    "Browse to a folder, then name the new database.",
                                )
                                .color(pal.muted),
                            );
                            file_browser(
                                ui,
                                pal,
                                &mut self.picker_dir,
                                &mut self.picker_location,
                                &mut self.picker_location_error,
                                |_| false,
                                "No subfolders here.",
                            );
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.picker_new_name)
                                        .hint_text("family.ech")
                                        .desired_width(260.0),
                                );
                                if ui.button("Create").clicked() {
                                    match new_database_filename(&self.picker_new_name) {
                                        Ok(name) => {
                                            self.picker_new_name =
                                                name.to_string_lossy().into_owned();
                                            self.pending_switch =
                                                Some((self.picker_dir.join(name), true));
                                        }
                                        Err(error) => self.notice = error.into(),
                                    }
                                }
                            });
                        }
                        PickerTab::Import => {
                            ui.label(
                                egui::RichText::new(
                                    "Add people from a GEDCOM file to this database.",
                                )
                                .color(pal.muted),
                            );
                            if let Some(path) = file_browser(
                                ui,
                                pal,
                                &mut self.picker_dir,
                                &mut self.picker_location,
                                &mut self.picker_location_error,
                                |p| {
                                    p.extension().is_some_and(|x| {
                                        let x = x.to_ascii_lowercase();
                                        x == "ged" || x == "gedcom"
                                    })
                                },
                                "No GEDCOM files or folders here.",
                            ) {
                                self.stage_gedcom_import(&path);
                            }
                        }
                        PickerTab::Export => {
                            ui.label(
                                egui::RichText::new(
                                    "Browse to a folder, then name the GEDCOM file to write.",
                                )
                                .color(pal.muted),
                            );
                            ui.checkbox(
                                &mut self.export_exclude_undated_deaths,
                                "Exclude people without a recorded death date",
                            );
                            ui.checkbox(
                                &mut self.export_include_private_notes,
                                "Include private notes and research text",
                            );
                            ui.checkbox(
                                &mut self.export_include_opaque_records,
                                "Include unsupported GEDCOM records",
                            );
                            ui.label(egui::RichText::new(
                                "Research checklist items are never exported. Unsupported records may contain private data. People without death dates may include deceased relatives whose death was not recorded.",
                            ).color(pal.muted));
                            file_browser(
                                ui,
                                pal,
                                &mut self.picker_dir,
                                &mut self.picker_location,
                                &mut self.picker_location_error,
                                |_| false,
                                "No subfolders here.",
                            );
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.export_name)
                                        .hint_text("echelon-export.ged")
                                        .desired_width(260.0),
                                );
                                if ui.button("Export").clicked() {
                                    export_requested = true;
                                }
                            });
                        }
                        PickerTab::ExportTree => {
                            ui.label(egui::RichText::new("Save the selected person's four-generation ancestor and descendant chart as a scalable SVG image, or as a PNG picture.").color(pal.muted));
                            file_browser(
                                ui, pal, &mut self.picker_dir, &mut self.picker_location,
                                &mut self.picker_location_error, |_| false, "No subfolders here.",
                            );
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.tree_export_name)
                                    .hint_text("family-tree.svg").desired_width(260.0));
                                if ui.button("Export SVG").clicked() { tree_export_requested = true; }
                                if ui.button("Export PNG").clicked() { tree_export_png_requested = true; }
                            });
                        }
                        PickerTab::ExportReport => {
                            ui.horizontal(|ui| {
                                for kind in [ReportKind::FamilyGroup, ReportKind::Ancestors, ReportKind::Descendants, ReportKind::SourceList] {
                                    if ui.selectable_label(self.report_kind == kind, kind.label()).clicked()
                                        && self.report_kind != kind
                                    {
                                        self.report_kind = kind;
                                        self.report_export_name = kind.default_filename().to_owned();
                                    }
                                }
                            });
                            ui.label(egui::RichText::new(self.report_kind.description()).color(pal.muted));
                            if self.report_kind.needs_focus() && self.selected_id.is_none() {
                                ui.colored_label(pal.accent_deep, "Select a person first to report on their lineage.");
                            }
                            ui.horizontal(|ui| {
                                ui.label("Page size:");
                                for size in [ReportPageSize::Letter, ReportPageSize::A4] {
                                    ui.selectable_value(&mut self.report_page_size, size, size.label());
                                }
                            });
                            if self.report_kind.needs_focus() {
                                ui.checkbox(
                                    &mut self.report_exclude_undated_deaths,
                                    "Exclude people without a recorded death date (treat as possibly living)",
                                );
                            }
                            file_browser(ui, pal, &mut self.picker_dir, &mut self.picker_location,
                                &mut self.picker_location_error, |_| false, "No subfolders here.");
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.report_export_name)
                                    .hint_text(self.report_kind.default_filename()).desired_width(260.0));
                                if ui.button("Export report").clicked() { report_export_requested = true; }
                            });
                        }
                    }
                });
            });
        if let Some(backup) = restore_requested {
            let result = self
                .store
                .as_ref()
                .ok_or_else(|| "No database open".to_owned())
                .and_then(|store| {
                    store
                        .restore_copy(&backup)
                        .map_err(|error| error.to_string())
                });
            match result {
                Ok(path) => match self.switch_database(&path, false) {
                    Ok(()) => {
                        self.set_database_task(None);
                        self.notice =
                            "Opened a restored copy. The original database is unchanged.".into();
                    }
                    Err(error) => self.notice = error,
                },
                Err(error) => self.notice = format!("Restore failed: {error}"),
            }
        }
        if let Some(path) = recent_requested {
            match self.switch_database(&path, false) {
                Ok(()) => self.set_database_task(None),
                Err(error) => self.notice = error,
            }
        }
        if import_confirmed
            && let Some(path) = self.pending_import.take()
            && let Some(tree) = self.pending_import_tree.take()
        {
            self.pending_import_preview = None;
            match self.import_gedcom_tree(&path, &tree) {
                Ok(()) => self.set_database_task(None),
                Err(error) => self.notice = error,
            }
        }
        if export_requested {
            let name = Path::new(self.export_name.trim());
            if self.export_name.trim().is_empty()
                || name.components().count() != 1
                || name.file_name().is_none()
            {
                self.notice = "Use a filename with no folder separators for export.".into();
            } else {
                let name = if name.extension().is_some() {
                    name.to_path_buf()
                } else {
                    name.with_extension("ged")
                };
                let target = self.picker_dir.join(name);
                match self.export_gedcom_file(&target) {
                    Ok(()) => self.set_database_task(None),
                    Err(error) => self.notice = error,
                }
            }
        }
        if tree_export_requested || tree_export_png_requested {
            let name = Path::new(self.tree_export_name.trim());
            if self.tree_export_name.trim().is_empty()
                || name.components().count() != 1
                || name.file_name().is_none()
            {
                self.notice = "Use a filename with no folder separators for export.".into();
            } else {
                let extension = if tree_export_png_requested {
                    "png"
                } else {
                    "svg"
                };
                let target = self.picker_dir.join(name.with_extension(extension));
                let result = self
                    .selected_id
                    .clone()
                    .ok_or_else(|| "Select a person before exporting a tree.".to_owned())
                    .and_then(|focus| {
                        if tree_export_png_requested {
                            self.export_tree_png(&target, &focus)
                        } else {
                            self.export_tree_svg(&target, &focus)
                        }
                    });
                match result {
                    Ok(()) => self.set_database_task(None),
                    Err(error) => self.notice = error,
                }
            }
        }
        if report_export_requested {
            let name = Path::new(self.report_export_name.trim());
            if self.report_export_name.trim().is_empty()
                || name.components().count() != 1
                || name.file_name().is_none()
            {
                self.notice = "Use a filename with no folder separators for export.".into();
            } else {
                let name = if name.extension().is_some() {
                    name.to_path_buf()
                } else {
                    name.with_extension("html")
                };
                let target = self.picker_dir.join(name);
                let kind = self.report_kind;
                let result = if kind == ReportKind::SourceList {
                    self.export_source_list_html(&target)
                } else {
                    self.selected_id
                        .clone()
                        .ok_or_else(|| "Select a person before exporting a report.".to_owned())
                        .and_then(|focus| match kind {
                            ReportKind::FamilyGroup => {
                                self.export_family_group_html(&target, &focus)
                            }
                            ReportKind::Ancestors => {
                                self.export_lineage_report_html(&target, &focus, true)
                            }
                            ReportKind::Descendants => {
                                self.export_lineage_report_html(&target, &focus, false)
                            }
                            ReportKind::SourceList => unreachable!(),
                        })
                };
                match result {
                    Ok(()) => self.set_database_task(None),
                    Err(error) => self.notice = error,
                }
            }
        }
        if confirmed {
            if let Some((path, create)) = self.pending_switch.clone() {
                match self.switch_database(&path, create) {
                    Ok(()) => {
                        self.set_database_task(None);
                    }
                    Err(error) => self.notice = error,
                }
            }
        }
    }
}

/// Native decorations are disabled for the themed title bar, so provide
/// narrow resize handles on their own foreground layers around the window.
fn window_resize_handles(ctx: &egui::Context, rect: egui::Rect) {
    if ctx.input(|input| {
        input.viewport().maximized.unwrap_or(false) || input.viewport().fullscreen.unwrap_or(false)
    }) {
        return;
    }
    use egui::{CursorIcon as C, ResizeDirection as D};
    let edge = 6.0;
    let corner = 14.0;
    let r = |x1, y1, x2, y2| egui::Rect::from_min_max(egui::pos2(x1, y1), egui::pos2(x2, y2));
    let (l, t, right, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    for (index, (region, direction, cursor)) in [
        (
            r(l, t, l + corner, t + corner),
            D::NorthWest,
            C::ResizeNorthWest,
        ),
        (
            r(right - corner, t, right, t + corner),
            D::NorthEast,
            C::ResizeNorthEast,
        ),
        (
            r(l, b - corner, l + corner, b),
            D::SouthWest,
            C::ResizeSouthWest,
        ),
        (
            r(right - corner, b - corner, right, b),
            D::SouthEast,
            C::ResizeSouthEast,
        ),
        (
            r(l + corner, t, right - corner, t + edge),
            D::North,
            C::ResizeNorth,
        ),
        (
            r(l + corner, b - edge, right - corner, b),
            D::South,
            C::ResizeSouth,
        ),
        (
            r(l, t + corner, l + edge, b - corner),
            D::West,
            C::ResizeWest,
        ),
        (
            r(right - edge, t + corner, right, b - corner),
            D::East,
            C::ResizeEast,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        egui::Area::new(egui::Id::new(("window_resize", index)))
            .order(egui::Order::Foreground)
            .default_size(region.size())
            .sense(egui::Sense::hover())
            .fixed_pos(region.min)
            .movable(false)
            .constrain(false)
            .show(ctx, |ui| {
                let response = ui
                    .allocate_exact_size(region.size(), egui::Sense::drag())
                    .1
                    .on_hover_cursor(cursor);
                if response.is_pointer_button_down_on()
                    && ui.input(|input| input.pointer.primary_pressed())
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                }
            });
    }
}

/// One location bar and a folder-first file list, shown only for an active task.
fn file_browser(
    ui: &mut egui::Ui,
    pal: Palette,
    dir: &mut std::path::PathBuf,
    location: &mut String,
    location_error: &mut Option<String>,
    accept: impl Fn(&Path) -> bool,
    empty_msg: &str,
) -> Option<std::path::PathBuf> {
    let mut navigate = None;
    ui.horizontal(|ui| {
        ui.menu_button("Locations", |ui| {
            if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
                for (label, path) in [
                    ("Home", home.clone()),
                    ("Documents", home.join("Documents")),
                    ("Downloads", home.join("Downloads")),
                    ("Desktop", home.join("Desktop")),
                ] {
                    if path.is_dir() && ui.button(label).clicked() {
                        navigate = Some(path);
                        ui.close();
                    }
                }
            }
        });
        if ui
            .add_enabled(dir.parent().is_some(), egui::Button::new("Up"))
            .clicked()
        {
            navigate = dir.parent().map(Path::to_path_buf);
        }
        let input = ui
            .add(egui::TextEdit::singleline(location).desired_width(ui.available_width()))
            .on_hover_text("Enter a folder path and press Enter");
        if input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            let path = std::path::PathBuf::from(location.trim());
            if path.is_dir() {
                navigate = Some(path);
            } else {
                *location_error = Some("Folder not found. Enter a valid folder path.".into());
            }
        }
        if input.changed() {
            *location_error = None;
        }
    });
    if let Some(path) = navigate.take() {
        *dir = path;
        *location = dir.display().to_string();
        *location_error = None;
    }
    if let Some(error) = location_error {
        ui.label(egui::RichText::new(error.as_str()).color(pal.accent_deep));
    }
    let mut picked = None;
    let height = (ui.available_height() - 100.0).clamp(160.0, 360.0);
    match std::fs::read_dir(&*dir) {
        Ok(entries) => {
            let mut items: Vec<_> = entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let folder = entry.file_type().ok()?.is_dir() || entry.path().is_dir();
                    (folder || accept(&entry.path())).then(|| {
                        (
                            folder,
                            entry.path(),
                            entry.file_name().to_string_lossy().into_owned(),
                        )
                    })
                })
                .collect();
            items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.2.cmp(&b.2)));
            if items.is_empty() {
                ui.label(egui::RichText::new(empty_msg).color(pal.muted));
            }
            egui::ScrollArea::vertical()
                .id_salt(("database_file_list", &*dir))
                .max_height(height)
                .show_rows(ui, 30.0, items.len(), |ui, visible| {
                    ui.set_min_width(ui.available_width());
                    for index in visible {
                        let (folder, path, name) = &items[index];
                        let text = if *folder {
                            format!("{name}/")
                        } else {
                            name.clone()
                        };
                        if ui
                            .push_id(path, |ui| {
                                ui.add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::selectable(false, text)
                                        .right_text("")
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            if *folder {
                                navigate = Some(path.clone());
                            } else {
                                picked = Some(path.clone());
                            }
                        }
                    }
                });
        }
        Err(error) => {
            ui.label(format!("Cannot read folder: {error}"));
        }
    }
    if let Some(path) = navigate {
        *dir = path;
        *location = dir.display().to_string();
        *location_error = None;
    }
    picked
}

impl eframe::App for EchelonApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(Palette::by_name(&self.theme_name).parchment).to_array()
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw_app(root);
    }
}

impl EchelonApp {
    fn draw_app(&mut self, root: &mut egui::Ui) {
        if root.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.focus_people_search = true;
        }
        if root.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            if let Some(id) = self.selected_id.clone() {
                self.save_note_draft(&id);
            }
        }
        if !root.ctx().egui_wants_keyboard_input() {
            let request = root.input_mut(|input| {
                if input.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::Z,
                ) || input.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
                {
                    Some(true)
                } else if input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z) {
                    Some(false)
                } else {
                    None
                }
            });
            if let Some(redo) = request {
                self.replay_history(redo);
            }
        }
        window_resize_handles(root.ctx(), root.max_rect());
        let pal = Palette::by_name(&self.theme_name);
        // Panel margins and rounded corners expose the root canvas.
        root.painter()
            .rect_filled(root.max_rect(), 0, pal.parchment);
        egui::Panel::top("window_title_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.panel)
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show_inside(root, |ui| {
                ui.horizontal(|ui| {
                    let controls_width = 126.0;
                    let title_width = (ui.available_width() - controls_width).max(40.0);
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(title_width, 28.0),
                        egui::Sense::click_and_drag(),
                    );
                    ui.painter().text(
                        rect.left_center(),
                        egui::Align2::LEFT_CENTER,
                        "Echelon — Genealogy",
                        egui::FontId::proportional(14.0),
                        pal.ink,
                    );
                    if response.drag_started() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                    if response.double_clicked() {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    if ui.button("−").on_hover_text("Minimize").clicked() {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    if ui
                        .button(if maximized { "❐" } else { "□" })
                        .on_hover_text("Maximize / restore")
                        .clicked()
                    {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    if ui.button("×").on_hover_text("Close").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        let mut theme_changed = false;
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(pal.parchment)
                    .inner_margin(egui::Margin::symmetric(24, 20)),
            )
            .show_inside(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Echelon")
                            .size(30.0)
                            .color(pal.accent_deep),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(match self.view {
                            MainView::Database => "/ Family Tree / Database",
                            MainView::Profile => "/ Family Tree / Person",
                            MainView::Tree => "/ Family Tree / Tree view",
                            MainView::RecentEdits => "/ Family Tree / Recent edits",
                            MainView::Review => "/ Family Tree / Relationship review",
                            MainView::ResearchQueue => "/ Family Tree / Research queue",
                            MainView::Duplicates => "/ Family Tree / Duplicate comparison",
                            MainView::DatabaseHealth => "/ Family Tree / Database validation",
                            MainView::Places => "/ Family Tree / Places",
                        })
                        .color(pal.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("theme_picker")
                            .selected_text(self.theme_name.clone())
                            .show_ui(ui, |ui| {
                                for theme in Palette::all() {
                                    let selected = self.theme_name == theme.name;
                                    let resp = ui
                                        .horizontal(|ui| {
                                            theme_swatch(ui, theme, pal.hairline);
                                            ui.selectable_label(selected, theme.name)
                                        })
                                        .inner;
                                    if resp.clicked() && !selected {
                                        self.theme_name = theme.name.to_string();
                                        theme_changed = true;
                                    }
                                }
                            });
                        ui.label(egui::RichText::new("Theme").color(pal.muted));
                    });
                });
            });
        if theme_changed {
            apply_theme(root.ctx(), Palette::by_name(&self.theme_name));
            if let Some(theme_path) = &self.theme_path {
                if let Err(error) = save_theme(theme_path, &self.theme_name) {
                    self.notice = format!("Theme changed, but choice won't persist: {error}");
                }
            }
        }

        egui::Panel::left("people")
            .default_size(320.0)
            .min_size(240.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.panel)
                    .corner_radius(12)
                    .inner_margin(22)
                    .outer_margin(egui::Margin::symmetric(14, 10)),
            )
            .show_inside(root, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.heading("People");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(egui::RichText::new("+").size(26.0).color(pal.accent_deep))
                            .clicked()
                        {
                            self.adding_person = !self.adding_person;
                            self.set_view(MainView::Profile);
                        }
                    });
                });
                ui.add_space(12.0);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id_salt("people_search")
                        .hint_text("Find anyone…  Ctrl/Cmd+K · Enter opens · Esc clears")
                        .desired_width(f32::INFINITY)
                        .min_size(egui::vec2(0.0, 40.0)),
                );
                if self.focus_people_search {
                    search.request_focus();
                    self.focus_people_search = false;
                }
                let search_enter = (search.has_focus() || search.lost_focus())
                    && !self.query.trim().is_empty()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if search.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    self.query.clear();
                }
                ui.add_space(8.0);
                let favorite_count = self.people.iter().filter(|person| person.favorite).count();
                let recent_count = self
                    .people
                    .iter()
                    .filter(|person| self.recent_people.contains(&person.id))
                    .count();
                ui.horizontal(|ui| {
                    for (filter, label) in [
                        (PeopleFilter::All, format!("All {}", self.people.len())),
                        (PeopleFilter::Favorites, format!("★ {favorite_count}")),
                        (PeopleFilter::Recent, format!("Recent {recent_count}")),
                    ] {
                        let response = ui.selectable_label(self.people_filter == filter, label);
                        let clicked = response.clicked();
                        if filter == PeopleFilter::Favorites {
                            response.on_hover_text("Favorites");
                        } else if filter == PeopleFilter::Recent {
                            response.on_hover_text("Recently opened profiles");
                        }
                        if clicked {
                            self.people_filter = filter;
                        }
                    }
                });
                if self.people.is_empty() {
                    ui.label("No people yet. Add your first person on the right.");
                } else {
                    self.refresh_search();
                    let rows: Vec<_> = self
                        .search_cache
                        .as_ref()
                        .unwrap()
                        .1
                        .iter()
                        .filter(|(index, _)| match self.people_filter {
                            PeopleFilter::All => true,
                            PeopleFilter::Favorites => self.people[*index].favorite,
                            PeopleFilter::Recent => {
                                self.recent_people.contains(&self.people[*index].id)
                            }
                        })
                        .cloned()
                        .collect();
                    if rows.is_empty() {
                        ui.label(match self.people_filter {
                            PeopleFilter::All => "No matches. Try a different spelling or place.",
                            PeopleFilter::Favorites if self.query.trim().is_empty() => {
                                "No favorites yet. Mark someone with the star beside their name."
                            }
                            PeopleFilter::Favorites => "No favorite people match this search.",
                            PeopleFilter::Recent if self.query.trim().is_empty() => {
                                "Profiles you open will appear here."
                            }
                            PeopleFilter::Recent => "No recent people match this search.",
                        });
                    }
                    let row_height = 82.0;
                    let mut clicked_person: Option<(String, Option<String>)> = if search_enter {
                        rows.first()
                            .map(|(index, reason)| (self.people[*index].id.clone(), reason.clone()))
                    } else {
                        None
                    };
                    let mut favorite_person = None;
                    egui::ScrollArea::vertical().show_rows(
                        ui,
                        row_height,
                        rows.len(),
                        |ui, visible| {
                            for row in visible {
                                let (index, reason) = &rows[row];
                                let person = &self.people[*index];
                                ui.push_id(&person.id, |ui| {
                                    ui.set_min_height(row_height);
                                    let label = format!(
                                        "{}\n{}",
                                        person.name,
                                        if self.selected_id.as_deref() == Some(&person.id) {
                                            "Selected"
                                        } else {
                                            "View profile"
                                        }
                                    );
                                    let mut text = egui::text::LayoutJob::simple(
                                        label,
                                        egui::FontId::proportional(15.0),
                                        pal.ink,
                                        (ui.available_width() - 24.0).max(1.0),
                                    );
                                    text.wrap.max_rows = 2;
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add_sized(
                                                [ui.available_width() - 35.0, 58.0],
                                                egui::Button::selectable(
                                                    self.selected_id.as_deref() == Some(&person.id),
                                                    text,
                                                ),
                                            )
                                            .clicked()
                                        {
                                            clicked_person =
                                                Some((person.id.clone(), reason.clone()));
                                        }
                                        if ui
                                            .small_button(if person.favorite {
                                                "★"
                                            } else {
                                                "☆"
                                            })
                                            .on_hover_text(if person.favorite {
                                                "Remove favorite"
                                            } else {
                                                "Add favorite"
                                            })
                                            .clicked()
                                        {
                                            favorite_person =
                                                Some((person.id.clone(), !person.favorite));
                                        }
                                    });
                                    // Reserve one fixed-height line so virtualization stays exact.
                                    let text = reason
                                        .as_ref()
                                        .map(|reason| format!("Matched {reason}"))
                                        .unwrap_or_default();
                                    ui.add(
                                        egui::Label::new(egui::RichText::new(text).small())
                                            .truncate(),
                                    );
                                });
                            }
                        },
                    );
                    if let Some((id, reason)) = clicked_person {
                        self.select_person(id);
                        if let Some(reason) = reason {
                            if reason.contains("research item") {
                                self.profile_tab = ProfileTab::Research;
                            } else if reason.contains("notes") {
                                self.profile_tab = ProfileTab::Notes;
                            }
                        }
                    }
                    if let Some((id, favorite)) = favorite_person {
                        if let Some(store) = self.store.as_mut() {
                            match store.set_favorite(&id, favorite) {
                                Ok(()) => {
                                    if let Some(person) =
                                        self.people.iter_mut().find(|p| p.id == id)
                                    {
                                        person.favorite = favorite;
                                    }
                                    self.search_cache = None;
                                    self.notice = if favorite {
                                        "Added to favorites."
                                    } else {
                                        "Removed from favorites."
                                    }
                                    .into();
                                }
                                Err(error) => {
                                    self.notice = format!("Could not update favorite: {error}")
                                }
                            }
                        }
                    }
                }
            });

        if !self.notice.is_empty() {
            egui::Panel::bottom("status")
                .frame(egui::Frame::new().fill(pal.parchment).inner_margin(10))
                .show_inside(root, |ui| {
                    ui.label(egui::RichText::new(&self.notice).color(pal.accent_deep));
                });
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(pal.parchment)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show_inside(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (view, label) in [
                        (MainView::Database, "Database"),
                        (MainView::Profile, "Profile"),
                        (MainView::Tree, "Tree view"),
                        (MainView::RecentEdits, "Recent edits"),
                        (MainView::Review, "Relationship review"),
                        (MainView::ResearchQueue, "Research queue"),
                        (MainView::Duplicates, "Duplicate comparison"),
                        (MainView::DatabaseHealth, "Database validation"),
                        (MainView::Places, "Places"),
                    ] {
                        if ui.selectable_label(self.view == view, label).clicked() {
                            self.set_view(view);
                        }
                    }
                });
                ui.separator();
                if self.view == MainView::Database {
                    self.draw_database_picker(ui);
                } else if self.view == MainView::RecentEdits {
                    self.draw_recent_edits(ui, pal);
                } else if self.view == MainView::Review {
                    self.draw_relationship_review(ui, pal);
                } else if self.view == MainView::ResearchQueue {
                    self.draw_research_queue(ui, pal);
                } else if self.view == MainView::Duplicates {
                    self.draw_duplicate_review(ui, pal);
                } else if self.view == MainView::DatabaseHealth {
                    self.draw_database_health(ui, pal);
                } else if self.view == MainView::Places {
                    self.draw_places_view(ui, pal);
                } else if self.view == MainView::Tree {
                    self.draw_tree_view(ui, pal);
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if self.adding_person || self.people.is_empty() {
                            card_frame(pal).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.heading("Add a person");
                                ui.label(
                                    egui::RichText::new(
                                        "New people are saved to the current database.",
                                    )
                                    .color(pal.muted),
                                );
                                ui.add_space(16.0);
                                ui.label("Name");
                                ui.add_sized(
                                    [360.0, 28.0],
                                    egui::TextEdit::singleline(&mut self.new_name)
                                        .hint_text("e.g. Ada Lovelace"),
                                );
                                ui.add_space(8.0);
                                ui.label("Birth place (optional)");
                                ui.add_sized(
                                    [360.0, 28.0],
                                    egui::TextEdit::singleline(&mut self.new_place)
                                        .hint_text("e.g. London, England"),
                                );
                                ui.add_space(8.0);
                                ui.label("Sex (optional)");
                                egui::ComboBox::from_id_salt("new_sex_picker")
                                    .selected_text(if self.new_sex.is_empty() {
                                        "Not recorded"
                                    } else {
                                        self.new_sex.as_str()
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.new_sex,
                                            String::new(),
                                            "Not recorded",
                                        );
                                        ui.selectable_value(
                                            &mut self.new_sex,
                                            "Male".into(),
                                            "Male",
                                        );
                                        ui.selectable_value(
                                            &mut self.new_sex,
                                            "Female".into(),
                                            "Female",
                                        );
                                    });
                                ui.add_space(12.0);
                                if ui
                                    .add_enabled(
                                        self.store.is_some(),
                                        egui::Button::new("Add person"),
                                    )
                                    .clicked()
                                {
                                    self.save_person();
                                }
                                if !self.notice.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(&self.notice)
                                            .color(pal.accent_deep)
                                            .italics(),
                                    );
                                }
                            });
                        }
                        self.draw_profile_dashboard(ui, pal);
                    });
                }
            });
    }
}

#[derive(Default)]
struct PersonPickerState {
    query: String,
    matches: Option<(String, Vec<usize>)>,
}

impl PersonPickerState {
    fn clear(&mut self) {
        self.query.clear();
        self.matches = None;
    }

    fn refresh(&mut self, people: &[Person]) {
        if self
            .matches
            .as_ref()
            .is_some_and(|(query, _)| query == &self.query)
        {
            return;
        }
        let indices = if self.query.trim().is_empty() {
            (0..people.len()).collect()
        } else {
            let by_id: std::collections::HashMap<&str, usize> = people
                .iter()
                .enumerate()
                .map(|(index, person)| (person.id.as_str(), index))
                .collect();
            echelon::search(people, &self.query)
                .into_iter()
                .map(|result| by_id[result.person.id.as_str()])
                .collect()
        };
        self.matches = Some((self.query.clone(), indices));
    }
}

/// Search stays outside the scrolling result list, and clicks inside do not dismiss it.
fn person_picker(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    people: &[Person],
    excluded: &std::collections::HashSet<&str>,
    selected: &mut Option<String>,
    state: &mut PersonPickerState,
) -> egui::Response {
    let salt = egui::Id::new(id_salt);
    let id = ui.make_persistent_id(egui::Id::new(salt));
    let was_open = egui::ComboBox::is_open(ui.ctx(), id);
    let label = selected
        .as_ref()
        .and_then(|id| people.iter().find(|person| &person.id == id))
        .map(|person| format!("{} · {}", person.name, person.id))
        .unwrap_or_else(|| "Choose a person…".into());
    egui::ComboBox::from_id_salt(salt)
        .selected_text(label)
        .width(320.0)
        .height(340.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let filter = ui.add(
                egui::TextEdit::singleline(&mut state.query)
                    .id(id.with("filter"))
                    .hint_text("Search name, alternate name, or ID…")
                    .desired_width(320.0),
            );
            if !was_open {
                filter.request_focus();
            }
            state.refresh(people);
            let candidates: Vec<_> = state
                .matches
                .as_ref()
                .unwrap()
                .1
                .iter()
                .map(|&index| &people[index])
                .filter(|person| !excluded.contains(person.id.as_str()))
                .collect();
            ui.small(format!("{} matching people", candidates.len()));
            if candidates.is_empty() {
                ui.label("No matching people available.");
            }
            let mut scroll = egui::ScrollArea::vertical()
                .id_salt(id.with("results"))
                .max_height(240.0);
            if filter.changed() {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll.show_rows(ui, 30.0, candidates.len(), |ui, visible| {
                for index in visible {
                    let person = candidates[index];
                    if ui
                        .push_id(&person.id, |ui| {
                            ui.add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::selectable(
                                    selected.as_deref() == Some(person.id.as_str()),
                                    format!("{} · {}", person.name, person.id),
                                )
                                .right_text(""),
                            )
                        })
                        .inner
                        .clicked()
                    {
                        *selected = Some(person.id.clone());
                        ui.close();
                    }
                }
            });
        })
        .response
}

const RELATIONSHIP_TYPES: [&str; 6] = [
    "Biological",
    "Adoptive",
    "Step",
    "Foster",
    "Guardian",
    "Other",
];

fn relationship_type_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, kind: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Relationship type");
        egui::ComboBox::from_id_salt(id)
            .selected_text(kind.as_str())
            .show_ui(ui, |ui| {
                for value in RELATIONSHIP_TYPES {
                    ui.selectable_value(kind, value.to_owned(), value);
                }
            });
    });
}

const PARTNERSHIP_TYPES: [&str; 5] = [
    "Marriage",
    "Civil union",
    "Religious union",
    "Informal",
    "Unknown",
];

fn partnership_type_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, kind: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Partnership type");
        egui::ComboBox::from_id_salt(id)
            .selected_text(kind.as_str())
            .show_ui(ui, |ui| {
                for value in PARTNERSHIP_TYPES {
                    ui.selectable_value(kind, value.to_owned(), value);
                }
            });
    });
}

fn fact_status_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, status: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Conclusion status");
        egui::ComboBox::from_id_salt(id)
            .selected_text(status.as_str())
            .show_ui(ui, |ui| {
                for value in ["Working", "Supported", "Disputed", "Rejected"] {
                    ui.selectable_value(status, value.to_owned(), value);
                }
            });
    });
}

/// `quality` is empty for "Unspecified" (stored as NULL), or one of the four
/// genealogical source classifications.
fn source_quality_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, quality: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Source quality");
        let selected = if quality.is_empty() {
            "Unspecified"
        } else {
            quality.as_str()
        };
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(quality.is_empty(), "Unspecified")
                    .clicked()
                {
                    quality.clear();
                }
                for value in ["Original", "Derivative", "Authored", "Uncertain"] {
                    if ui
                        .selectable_label(quality.as_str() == value, value)
                        .clicked()
                    {
                        *quality = value.to_owned();
                    }
                }
            });
    });
}

fn media_kind_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, kind: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Kind");
        egui::ComboBox::from_id_salt(id)
            .selected_text(kind.as_str())
            .show_ui(ui, |ui| {
                for value in Store::MEDIA_KINDS {
                    if ui.selectable_label(kind.as_str() == value, value).clicked() {
                        *kind = value.to_owned();
                    }
                }
            });
    });
}

/// Guesses a media kind from a file's extension, for a sensible default the
/// user can still change; unrecognized extensions default to Document.
fn guess_media_kind(path: &str) -> &'static str {
    let extension = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();
    match extension.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" => "Image",
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => "Audio",
        "mp4" | "mov" | "avi" | "mkv" | "webm" => "Video",
        _ => "Document",
    }
}

fn priority_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, priority: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Priority");
        let selected = if priority.is_empty() {
            "Unspecified"
        } else {
            priority.as_str()
        };
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(priority.is_empty(), "Unspecified")
                    .clicked()
                {
                    priority.clear();
                }
                for value in ["High", "Medium", "Low"] {
                    if ui
                        .selectable_label(priority.as_str() == value, value)
                        .clicked()
                    {
                        *priority = value.to_owned();
                    }
                }
            });
    });
}

fn fact_date_qualifier_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, qualifier: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Date qualifier");
        egui::ComboBox::from_id_salt(id)
            .selected_text(qualifier.as_str())
            .show_ui(ui, |ui| {
                for value in ["Exact", "About", "Before", "After", "Between", "Year only"] {
                    ui.selectable_value(qualifier, value.to_owned(), value);
                }
            });
        if qualifier == "Between" {
            ui.small("Enter both bounds in the date field");
        }
    });
}

fn structured_place_fields(
    ui: &mut egui::Ui,
    locality: &mut String,
    region: &mut String,
    country: &mut String,
    latitude: &mut String,
    longitude: &mut String,
) {
    ui.collapsing("Structured place (optional)", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(locality).hint_text("Locality"));
            ui.add(egui::TextEdit::singleline(region).hint_text("Region or state"));
            ui.add(egui::TextEdit::singleline(country).hint_text("Country"));
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(latitude).hint_text("Latitude"));
            ui.add(egui::TextEdit::singleline(longitude).hint_text("Longitude"));
            ui.small("Latitude −90 to 90, longitude −180 to 180");
        });
    });
}

fn structured_place_from_inputs(
    locality: &str,
    region: &str,
    country: &str,
    latitude: &str,
    longitude: &str,
) -> Result<Option<echelon::StructuredPlace>, String> {
    let latitude = parse_optional_coordinate(latitude, "Latitude")?;
    let longitude = parse_optional_coordinate(longitude, "Longitude")?;
    let place = echelon::StructuredPlace {
        locality: clean_fact_text(locality),
        region: clean_fact_text(region),
        country: clean_fact_text(country),
        latitude,
        longitude,
    };
    let has_details = place.locality.is_some()
        || place.region.is_some()
        || place.country.is_some()
        || place.latitude.is_some()
        || place.longitude.is_some();
    Ok(has_details.then_some(place))
}

fn parse_optional_coordinate(value: &str, label: &str) -> Result<Option<f64>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let coordinate = value
        .parse::<f64>()
        .map_err(|_| format!("{label} must be a number"))?;
    if !coordinate.is_finite() {
        return Err(format!("{label} must be a finite number"));
    }
    let range = if label == "Latitude" {
        -90.0..=90.0
    } else {
        -180.0..=180.0
    };
    if !range.contains(&coordinate) {
        return Err(format!("{label} is outside its valid range"));
    }
    Ok(Some(coordinate))
}

fn repository_fields(
    ui: &mut egui::Ui,
    name: &mut String,
    address: &mut String,
    url: &mut String,
    contact: &mut String,
    notes: &mut String,
) {
    ui.add(
        egui::TextEdit::singleline(name)
            .hint_text("Name")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(address)
            .hint_text("Address (optional)")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(url)
            .hint_text("URL (optional)")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(contact)
            .hint_text("Contact (optional)")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::multiline(notes)
            .hint_text("Notes (optional)")
            .desired_rows(2)
            .desired_width(ui.available_width()),
    );
}

fn repository_picker(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    repositories: &[echelon::Repository],
    selected: &mut Option<String>,
) {
    let selected_name = selected
        .as_deref()
        .and_then(|id| repositories.iter().find(|r| r.id == id))
        .map(|r| r.name.as_str())
        .unwrap_or("None");
    ui.horizontal(|ui| {
        ui.label("Repository record");
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(selected, None, "None");
                for repository in repositories {
                    ui.selectable_value(selected, Some(repository.id.clone()), &repository.name);
                }
            });
    });
}

fn collection_picker(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    collections: &[echelon::Collection],
    repositories: &[echelon::Repository],
    selected: &mut Option<String>,
) {
    let label_of = |collection: &echelon::Collection| -> String {
        match collection
            .repository
            .as_deref()
            .and_then(|id| repositories.iter().find(|r| r.id == id))
        {
            Some(repository) => format!("{} ({})", collection.name, repository.name),
            None => collection.name.clone(),
        }
    };
    let selected_label = selected
        .as_deref()
        .and_then(|id| collections.iter().find(|c| c.id == id))
        .map(label_of)
        .unwrap_or_else(|| "None".to_owned());
    ui.horizontal(|ui| {
        ui.label("Collection");
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected_label)
            .show_ui(ui, |ui| {
                ui.selectable_value(selected, None, "None");
                for collection in collections {
                    let label = label_of(collection);
                    ui.selectable_value(selected, Some(collection.id.clone()), label);
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn source_metadata_fields(
    ui: &mut egui::Ui,
    detail: &mut String,
    source_type: &mut String,
    creator: &mut String,
    publication: &mut String,
    repository: &mut String,
    source_date: &mut String,
    transcription: &mut String,
    research_notes: &mut String,
    quality: &mut String,
    repositories: &[echelon::Repository],
    repository_id: &mut Option<String>,
    collections: &[echelon::Collection],
    collection_id: &mut Option<String>,
) {
    source_quality_picker(ui, "source_quality_picker", quality);
    ui.add(
        egui::TextEdit::singleline(source_type)
            .hint_text("Source type (census, register, letter…)")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(creator)
            .hint_text("Author or creator")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(publication)
            .hint_text("Publication or collection")
            .desired_width(ui.available_width()),
    );
    ui.add(
        egui::TextEdit::singleline(repository)
            .hint_text("Repository or archive (free text)")
            .desired_width(ui.available_width()),
    );
    repository_picker(ui, "source_repository_picker", repositories, repository_id);
    collection_picker(
        ui,
        "source_collection_picker",
        collections,
        repositories,
        collection_id,
    );
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(source_date)
                .hint_text("Source date")
                .desired_width(150.0),
        );
        ui.add(
            egui::TextEdit::singleline(detail)
                .hint_text("Page or locator")
                .desired_width(ui.available_width()),
        );
    });
    ui.label("Transcription");
    ui.add(
        egui::TextEdit::multiline(transcription)
            .hint_text("Transcribe the relevant passage")
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );
    ui.label("Research notes");
    ui.add(
        egui::TextEdit::multiline(research_notes)
            .hint_text("How this source was found or interpreted")
            .desired_rows(2)
            .desired_width(ui.available_width()),
    );
}

fn source_picker(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    sources: &[echelon::Source],
    selected: &mut Option<String>,
    query: &mut String,
) {
    let salt = egui::Id::new(id_salt);
    let id = ui.make_persistent_id(egui::Id::new(salt));
    let label = selected
        .as_ref()
        .and_then(|id| sources.iter().find(|source| &source.id == id))
        .map(|source| source.title.as_str())
        .unwrap_or("No source");
    let was_open = egui::ComboBox::is_open(ui.ctx(), id);
    egui::ComboBox::from_id_salt(salt)
        .selected_text(label)
        .width(300.0)
        .height(320.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let filter = ui.add(
                egui::TextEdit::singleline(query)
                    .id(id.with("filter"))
                    .hint_text("Search source title or details…")
                    .desired_width(280.0),
            );
            if !was_open {
                filter.request_focus();
            }
            ui.selectable_value(selected, None, "No source");
            let needle = query.trim().to_lowercase();
            let matches: Vec<_> = sources
                .iter()
                .filter(|source| {
                    needle.is_empty()
                        || source.title.to_lowercase().contains(&needle)
                        || source
                            .detail
                            .as_deref()
                            .is_some_and(|detail| detail.to_lowercase().contains(&needle))
                })
                .collect();
            ui.small(format!("{} matching sources", matches.len()));
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for source in matches {
                        if ui
                            .selectable_label(
                                selected.as_deref() == Some(source.id.as_str()),
                                &source.title,
                            )
                            .clicked()
                        {
                            *selected = Some(source.id.clone());
                            ui.close();
                        }
                    }
                });
        });
}

/// Compact "b.1900–d.1970" style lifespan from whatever date text is recorded,
/// extracting a 4-digit year where possible. Returns "" when nothing is known.
fn short_years(person: &echelon::Person) -> String {
    let year = |text: &Option<String>| -> Option<String> {
        let text = text.as_deref()?;
        text.split(|c: char| !c.is_ascii_digit())
            .find(|t| t.len() == 4)
            .map(str::to_owned)
    };
    let birth = year(&person.birth_date);
    let death = year(&person.death_date);
    match (birth, death) {
        (Some(b), Some(d)) => format!("{b}–{d}"),
        (Some(b), None) => format!("b. {b}"),
        (None, Some(d)) => format!("d. {d}"),
        (None, None) => String::new(),
    }
}

/// Truncate `text` to at most `max` characters, adding an ellipsis when cut.
fn clean_fact_text(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Group facts by kind, in order of each kind's first appearance, keeping each
/// group's facts in their original (creation) order. This keeps conflicting
/// claims of the same kind adjacent on a profile instead of scattered among
/// unrelated facts.
fn group_facts_by_kind(facts: &[echelon::Fact]) -> Vec<&echelon::Fact> {
    let mut kind_order: Vec<&str> = Vec::new();
    for fact in facts {
        let kind = fact.kind.as_str();
        if !kind_order.contains(&kind) {
            kind_order.push(kind);
        }
    }
    kind_order
        .iter()
        .flat_map(|kind| facts.iter().filter(move |fact| fact.kind == *kind))
        .collect()
}

fn fact_search_text(fact: &echelon::Fact) -> String {
    let mut values = vec![
        Some(fact.kind.as_str()),
        fact.value.as_deref(),
        fact.date.as_deref(),
        fact.place.as_deref(),
        fact.note.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    if let Some(place) = &fact.structured_place {
        values.extend(
            [
                place.locality.as_deref(),
                place.region.as_deref(),
                place.country.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::to_owned),
        );
    }
    values.join(" ")
}

fn date_uncertainty_label(date: &str) -> Option<&'static str> {
    let value = date.trim().to_ascii_uppercase();
    if ["ABT", "ABOUT", "EST", "CALC"]
        .iter()
        .any(|prefix| value == *prefix || value.starts_with(&format!("{prefix} ")))
    {
        Some("Approximate")
    } else if ["BEF", "BEFORE"]
        .iter()
        .any(|prefix| value == *prefix || value.starts_with(&format!("{prefix} ")))
    {
        Some("Before")
    } else if ["AFT", "AFTER"]
        .iter()
        .any(|prefix| value == *prefix || value.starts_with(&format!("{prefix} ")))
    {
        Some("After")
    } else if ["BET", "BETWEEN"]
        .iter()
        .any(|prefix| value == *prefix || value.starts_with(&format!("{prefix} ")))
    {
        Some("Range")
    } else {
        None
    }
}

fn timeline_date_key(event: &echelon::Event) -> (i32, u8, u8, i64) {
    timeline_text_date_key(event.date.as_deref(), &event.id)
}

fn timeline_text_date_key(date: Option<&str>, id: &str) -> (i32, u8, u8, i64) {
    let tokens: Vec<String> = date
        .unwrap_or_default()
        .to_ascii_uppercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .collect();
    let year_index = tokens.iter().position(|token| {
        token.len() == 4
            && token
                .parse::<i32>()
                .is_ok_and(|year| (1000..=2999).contains(&year))
    });
    let Some(year_index) = year_index else {
        return (
            i32::MAX,
            0,
            0,
            id.trim_start_matches('E').parse().unwrap_or(i64::MAX),
        );
    };
    let year = tokens[year_index].parse().unwrap_or(i32::MAX);
    let month_names = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let named_month = tokens
        .iter()
        .position(|token| month_names.contains(&token.as_str()));
    let numeric_month = if named_month.is_none() {
        [
            year_index.checked_sub(1),
            (year_index + 1 < tokens.len()).then_some(year_index + 1),
        ]
        .into_iter()
        .flatten()
        .find_map(|index| {
            tokens[index]
                .parse::<u8>()
                .ok()
                .filter(|month| (1..=12).contains(month))
                .map(|month| (index, month))
        })
    } else {
        None
    };
    let month_index = named_month.or_else(|| numeric_month.map(|(index, _)| index));
    let month = named_month
        .map(|index| {
            month_names
                .iter()
                .position(|name| *name == tokens[index])
                .unwrap() as u8
                + 1
        })
        .or_else(|| numeric_month.map(|(_, month)| month))
        .unwrap_or(0);
    let day = month_index
        .and_then(|index| {
            [
                index.checked_sub(1),
                (index + 1 < tokens.len()).then_some(index + 1),
            ]
            .into_iter()
            .flatten()
            .find_map(|candidate| {
                if candidate == year_index {
                    return None;
                }
                tokens[candidate]
                    .parse::<u8>()
                    .ok()
                    .filter(|day| (1..=31).contains(day))
            })
        })
        .unwrap_or(0);
    (
        year,
        month,
        day,
        id.trim_start_matches('E').parse().unwrap_or(i64::MAX),
    )
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let kept: String = text.chars().take(max.saturating_sub(1)).collect();
        format!("{kept}…")
    }
}

fn new_database_filename(input: &str) -> Result<std::path::PathBuf, &'static str> {
    let input = input.trim();
    let path = Path::new(input);
    if input.is_empty()
        || input.contains(['/', '\\'])
        || path.components().count() != 1
        || path.file_name().is_none()
    {
        return Err("Enter a database name without folder separators.");
    }
    match path.extension() {
        None => Ok(path.with_extension("ech")),
        Some(extension) if extension.is_empty() || extension.eq_ignore_ascii_case("ech") => {
            Ok(path.with_extension("ech"))
        }
        _ => Err("Use the .ech extension, or leave it off to add it automatically."),
    }
}

fn save_recent_databases(path: &Path, databases: &[std::path::PathBuf]) -> std::io::Result<()> {
    let mut lines = Vec::new();
    for database in databases.iter().take(4) {
        let value = database.to_str().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Database path is not UTF-8",
            )
        })?;
        if value.contains(['\n', '\r']) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Database path contains a newline",
            ));
        }
        lines.push(value);
    }
    std::fs::write(path, lines.join("\n"))
}

fn load_recent_databases(path: &Path) -> std::io::Result<Vec<std::path::PathBuf>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut databases = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        let path = std::path::PathBuf::from(line);
        let path = path.canonicalize().unwrap_or(path);
        if !databases.contains(&path) {
            databases.push(path);
        }
        if databases.len() == 4 {
            break;
        }
    }
    Ok(databases)
}

fn save_last_database(settings: &Path, database: &Path) -> std::io::Result<()> {
    let text = database.to_str().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Database path is not UTF-8",
        )
    })?;
    if text.contains(['\n', '\r']) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Database path contains a newline",
        ));
    }
    std::fs::write(settings, text)
}

fn load_last_database(settings: &Path) -> std::io::Result<Option<std::path::PathBuf>> {
    match std::fs::read_to_string(settings) {
        Ok(text) if !text.is_empty() => Ok(Some(text.into())),
        Ok(_) => Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Named color themes for Echelon. A gallery of modern light and dark palettes,
/// selectable at runtime; the choice persists across restarts.
#[derive(Clone, Copy)]
struct Palette {
    name: &'static str,
    dark: bool,
    ink: egui::Color32,
    muted: egui::Color32,
    parchment: egui::Color32,
    panel: egui::Color32,
    card: egui::Color32,
    faint: egui::Color32,
    hairline: egui::Color32,
    accent: egui::Color32,
    accent_deep: egui::Color32,
    accent_soft: egui::Color32,
    accent_tint: egui::Color32,
    on_accent: egui::Color32,
}

const fn c(rgb: (u8, u8, u8)) -> egui::Color32 {
    egui::Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

impl Palette {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        name: &'static str,
        dark: bool,
        ink: (u8, u8, u8),
        muted: (u8, u8, u8),
        bg: (u8, u8, u8),
        panel: (u8, u8, u8),
        card: (u8, u8, u8),
        faint: (u8, u8, u8),
        hairline: (u8, u8, u8),
        accent: (u8, u8, u8),
        accent_deep: (u8, u8, u8),
        accent_soft: (u8, u8, u8),
        accent_tint: (u8, u8, u8),
        on_accent: (u8, u8, u8),
    ) -> Self {
        Self {
            name,
            dark,
            ink: c(ink),
            muted: c(muted),
            parchment: c(bg),
            panel: c(panel),
            card: c(card),
            faint: c(faint),
            hairline: c(hairline),
            accent: c(accent),
            accent_deep: c(accent_deep),
            accent_soft: c(accent_soft),
            accent_tint: c(accent_tint),
            on_accent: c(on_accent),
        }
    }

    /// All selectable themes, in display order. First entry is the default.
    fn all() -> [Palette; 13] {
        const W: (u8, u8, u8) = (255, 255, 255);
        [
            Palette::new(
                "Echelon",
                true,
                (226, 232, 240),
                (170, 182, 199),
                (40, 46, 58),
                (47, 55, 69),
                (53, 62, 77),
                (57, 68, 85),
                (87, 105, 125),
                (63, 101, 107),
                (143, 188, 187),
                (68, 84, 103),
                (68, 81, 100),
                (225, 242, 241),
            ),
            Palette::new(
                "Forest",
                true,
                (227, 231, 228),
                (167, 177, 171),
                (37, 41, 40),
                (45, 50, 48),
                (53, 59, 56),
                (58, 64, 61),
                (81, 94, 86),
                (69, 89, 77),
                (161, 184, 165),
                (70, 82, 74),
                (60, 71, 64),
                (235, 241, 236),
            ),
            Palette::new(
                "Plum",
                true,
                (232, 229, 234),
                (176, 170, 183),
                (39, 39, 44),
                (47, 47, 53),
                (56, 55, 63),
                (62, 60, 69),
                (92, 86, 101),
                (89, 76, 96),
                (186, 166, 192),
                (81, 72, 89),
                (67, 62, 76),
                (243, 237, 245),
            ),
            Palette::new(
                "Sand",
                false,
                (61, 48, 32),
                (128, 109, 82),
                (247, 242, 231),
                (237, 228, 209),
                (255, 251, 242),
                (241, 231, 209),
                (211, 192, 160),
                (152, 108, 48),
                (128, 85, 32),
                (231, 209, 173),
                (247, 236, 216),
                (255, 250, 237),
            ),
            Palette::new(
                "Lavender",
                false,
                (51, 42, 72),
                (124, 111, 147),
                (246, 243, 251),
                (235, 228, 245),
                (255, 252, 255),
                (236, 229, 246),
                (211, 197, 229),
                (130, 91, 176),
                (105, 65, 150),
                (222, 204, 242),
                (242, 232, 252),
                (255, 255, 255),
            ),
            // --- Light themes ---
            Palette::new(
                "Indigo",
                false,
                (30, 32, 44),
                (108, 112, 134),
                (245, 246, 251),
                (238, 240, 248),
                W,
                (234, 236, 246),
                (219, 222, 236),
                (99, 102, 241),
                (67, 56, 202),
                (210, 214, 251),
                (238, 239, 253),
                W,
            ),
            Palette::new(
                "Ocean",
                false,
                (16, 42, 46),
                (90, 118, 122),
                (242, 249, 250),
                (232, 244, 245),
                W,
                (227, 242, 243),
                (203, 227, 229),
                (13, 148, 136),
                (15, 118, 110),
                (191, 231, 226),
                (223, 243, 240),
                W,
            ),
            Palette::new(
                "Rose",
                false,
                (48, 26, 36),
                (140, 100, 114),
                (252, 245, 248),
                (250, 237, 242),
                W,
                (250, 234, 240),
                (241, 214, 226),
                (225, 29, 109),
                (190, 24, 93),
                (250, 207, 226),
                (252, 230, 240),
                W,
            ),
            Palette::new(
                "Graphite",
                false,
                (28, 32, 38),
                (104, 112, 122),
                (244, 245, 247),
                (236, 238, 241),
                W,
                (233, 235, 238),
                (215, 218, 223),
                (37, 99, 235),
                (29, 78, 216),
                (203, 217, 250),
                (233, 239, 253),
                W,
            ),
            // --- Dark themes ---
            Palette::new(
                "Midnight",
                true,
                (226, 228, 240),
                (148, 150, 176),
                (18, 18, 30),
                (26, 26, 42),
                (33, 34, 52),
                (30, 30, 48),
                (52, 54, 78),
                (129, 140, 248),
                (165, 180, 252),
                (55, 58, 96),
                (42, 44, 72),
                W,
            ),
            Palette::new(
                "Nord",
                true,
                (229, 233, 240),
                (150, 160, 180),
                (46, 52, 64),
                (52, 58, 72),
                (59, 66, 82),
                (55, 61, 76),
                (76, 86, 106),
                (136, 192, 208),
                (143, 188, 187),
                (67, 76, 94),
                (59, 66, 82),
                (46, 52, 64),
            ),
            Palette::new(
                "Slate",
                true,
                (226, 232, 240),
                (148, 163, 184),
                (15, 23, 42),
                (24, 33, 54),
                (30, 41, 59),
                (26, 36, 52),
                (51, 65, 85),
                (56, 189, 248),
                (125, 211, 252),
                (51, 65, 85),
                (37, 50, 72),
                (15, 23, 42),
            ),
            Palette::new(
                "Carbon",
                true,
                (228, 230, 233),
                (140, 145, 152),
                (14, 15, 17),
                (22, 23, 26),
                (28, 30, 34),
                (24, 25, 28),
                (48, 50, 55),
                (34, 211, 238),
                (103, 232, 249),
                (34, 52, 58),
                (24, 34, 38),
                (14, 15, 17),
            ),
        ]
    }

    fn by_name(name: &str) -> Palette {
        Palette::all()
            .into_iter()
            .find(|p| p.name == name)
            .unwrap_or_else(Palette::default_theme)
    }

    fn default_theme() -> Palette {
        Palette::all()[0]
    }
}

fn apply_theme(ctx: &egui::Context, pal: Palette) {
    use egui::{CornerRadius, FontFamily, FontId, Stroke, TextStyle};

    let mut style = (*ctx.global_style()).clone();
    let mut v = if pal.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.override_text_color = Some(pal.ink);
    v.weak_text_color = Some(pal.muted);
    v.panel_fill = pal.panel;
    v.window_fill = pal.parchment;
    v.extreme_bg_color = pal.card;
    v.faint_bg_color = pal.faint;
    v.hyperlink_color = pal.accent_deep;
    v.window_stroke = Stroke::new(1.0_f32, pal.hairline);
    v.window_corner_radius = CornerRadius::same(10);
    v.selection.bg_fill = pal.accent_soft;
    v.selection.stroke = Stroke::new(1.0_f32, pal.accent_deep);

    let r = CornerRadius::same(8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = pal.panel;
    w.noninteractive.weak_bg_fill = pal.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = pal.accent_tint;
    w.inactive.weak_bg_fill = pal.accent_tint;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = pal.accent_soft;
    w.hovered.weak_bg_fill = pal.accent_soft;
    w.hovered.bg_stroke = Stroke::new(1.2_f32, pal.accent);
    w.hovered.fg_stroke = Stroke::new(1.5_f32, pal.accent_deep);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 1.0;

    w.active.bg_fill = pal.accent;
    w.active.weak_bg_fill = pal.accent;
    w.active.bg_stroke = Stroke::new(1.0_f32, pal.accent_deep);
    w.active.fg_stroke = Stroke::new(1.5_f32, pal.on_accent);
    w.active.corner_radius = r;
    w.active.expansion = 1.0;

    w.open.bg_fill = pal.accent_tint;
    w.open.weak_bg_fill = pal.accent_tint;
    w.open.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    w.open.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    w.open.corner_radius = r;

    style.visuals = v;
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(24.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(15.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(15.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.0, FontFamily::Monospace),
    );
    style.spacing.item_spacing = egui::vec2(9.0, 9.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.window_margin = egui::Margin::same(14);

    ctx.set_global_style(style);
}

/// A soft rounded "card" frame for grouping content on the parchment background.
fn card_frame(pal: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(pal.card)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(24))
}

/// Paints a small two-tone chip previewing a theme: its background on the left,
/// its accent on the right, with a thin border.
fn theme_swatch(ui: &mut egui::Ui, theme: Palette, border: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(32.0, 16.0), egui::Sense::hover());
    let radius = egui::CornerRadius::same(3);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, theme.parchment);
    let mut accent = rect;
    accent.min.x = rect.center().x;
    painter.rect_filled(accent, radius, theme.accent);
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
}

fn person_id_num(id: &str) -> i64 {
    id.strip_prefix('I')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(i64::MAX)
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Rasterizes an SVG document (as produced by the tree-chart export builders)
/// to a PNG file at twice its logical size, for a crisp bitmap alongside the
/// scalable SVG export.
fn rasterize_svg_to_png(svg: &str, width: f64, height: f64, path: &Path) -> Result<(), String> {
    let options = usvg::Options {
        font_family: "sans-serif".to_owned(),
        ..usvg::Options::default()
    };
    let font_resolver = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers {
        font: &font_resolver,
        ..usvg::Resolvers::default()
    };
    let tree = usvg::Tree::from_str(svg, &options, &resolvers)
        .map_err(|error| format!("Cannot rasterize chart: {error}"))?;
    let scale = 2.0_f32;
    let pixel_width = ((width as f32) * scale).round().max(1.0) as u32;
    let pixel_height = ((height as f32) * scale).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(pixel_width, pixel_height)
        .ok_or("Chart is too large to render as an image.")?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap
        .save_png(path)
        .map_err(|error| format!("Cannot write PNG: {error}"))?;
    Ok(())
}

fn save_theme(path: &Path, name: &str) -> std::io::Result<()> {
    std::fs::write(path, name)
}

/// The saved theme name, falling back to the default when the file is missing
/// or names a theme that no longer exists.
fn load_theme(path: &Path) -> String {
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    let name = raw.trim();
    Palette::all()
        .into_iter()
        .find(|p| p.name == name)
        .unwrap_or_else(Palette::default_theme)
        .name
        .to_string()
}

fn main() -> eframe::Result {
    let path = default_database_path()
        .map_err(|error| eframe::Error::AppCreation(Box::new(std::io::Error::other(error))))?;
    let settings = path.with_file_name("last-database.txt");
    let theme_file = path.with_file_name("theme.txt");
    let theme_name = load_theme(&theme_file);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_resizable(true)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([720.0, 480.0]),
        // Use the wgpu (Vulkan) backend: the glow/OpenGL path renders a black,
        // frozen window on hybrid Intel+NVIDIA (Optimus) setups under X11.
        renderer: eframe::Renderer::Wgpu,
        // Prefer the low-power / integrated GPU. The default HighPerformance
        // adapter grabs the discrete NVIDIA GPU, which under PRIME blanks the
        // whole screen on launch. LowPower targets the GPU that drives the
        // display on hybrid machines and is harmless on single-GPU systems.
        wgpu_options: {
            let mut cfg = eframe::egui_wgpu::WgpuConfiguration::default();
            if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut setup) = cfg.wgpu_setup {
                setup.power_preference = eframe::wgpu::PowerPreference::LowPower;
            }
            cfg
        },
        ..Default::default()
    };
    eframe::run_native(
        "Echelon — Genealogy",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, Palette::by_name(&theme_name));
            let mut app = EchelonApp::open(&path);
            app.recent_databases =
                load_recent_databases(&settings.with_file_name("recent-databases.txt"))
                    .unwrap_or_default();
            app.settings_path = Some(settings.clone());
            app.theme_path = Some(theme_file.clone());
            app.theme_name = theme_name.clone();
            match load_last_database(&settings) {
                Ok(Some(selected)) if selected != path => {
                    if let Err(error) = app.switch_database(&selected, false) {
                        app.notice =
                            format!("Last selected database unavailable; using default. {error}");
                    }
                }
                Err(error) => {
                    app.notice = format!("Cannot read last database choice; using default. {error}")
                }
                _ => {}
            }
            app.remember_database();
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Canonicalize `path` the same way the app does before storing it, so
    /// tests can compare against stored paths portably. On Windows this also
    /// expands any 8.3 short name a CI runner's temp directory may use.
    fn canon(path: &std::path::Path) -> std::path::PathBuf {
        path.canonicalize().unwrap()
    }

    fn test_fact(id: &str, kind: &str) -> echelon::Fact {
        echelon::Fact {
            id: id.to_owned(),
            person: "P1".to_owned(),
            kind: kind.to_owned(),
            value: None,
            date: None,
            date_qualifier: "Exact".to_owned(),
            place: None,
            structured_place: None,
            note: None,
            status: "Working".to_owned(),
            citations: Vec::new(),
        }
    }

    #[test]
    fn gedcom_import_preview_counts_records_and_flags_duplicate_conflicting_details() {
        let existing = Person {
            id: "I8".into(),
            name: "Ada Lovelace".into(),
            aliases: vec!["Augusta Ada King".into()],
            sex: Some("F".into()),
            birth_place: Some("London".into()),
            birth_date: Some("10 DEC 1815".into()),
            death_date: None,
            death_place: None,
            favorite: false,
            notes: None,
            research_items: Vec::new(),
            fact_texts: Vec::new(),
        };
        let mut tree = echelon::gedcom::GedcomTree::default();
        tree.people.push(echelon::gedcom::GedcomPerson {
            xref: "X1".into(),
            name: "ada lovelace".into(),
            birth_date: Some("11 DEC 1815".into()),
            birth_place: Some("London".into()),
            sex: Some("F".into()),
            ..Default::default()
        });
        tree.links.push(("X1".into(), "X2".into()));
        tree.events.push(echelon::gedcom::GedcomEvent {
            person: "X1".into(),
            kind: "Baptism".into(),
            ..Default::default()
        });
        tree.sources.push(echelon::gedcom::GedcomSource {
            xref: "S1".into(),
            title: "Parish register".into(),
            ..Default::default()
        });
        tree.opaque_records.push("0 @V1@ _VENDOR".into());
        let preview = gedcom_import_preview(&tree, &[existing.clone()]);
        assert_eq!(preview.people, 1);
        assert_eq!(preview.relationships, 1);
        assert_eq!(preview.events, 1);
        assert_eq!(preview.sources, 1);
        assert_eq!(preview.opaque_records, 1);
        assert_eq!(preview.duplicate_candidates.len(), 1);
        assert!(preview.conflicts[0].contains("birth date"));
    }

    #[test]
    fn group_facts_by_kind_clusters_conflicting_claims_by_first_appearance() {
        let facts = vec![
            test_fact("F1", "Birth"),
            test_fact("F2", "Residence"),
            test_fact("F3", "Birth"),
            test_fact("F4", "Death"),
            test_fact("F5", "Residence"),
        ];
        let grouped = group_facts_by_kind(&facts);
        let ids: Vec<&str> = grouped.iter().map(|fact| fact.id.as_str()).collect();
        // Birth appeared first (F1), so both Birth claims lead, in their
        // original relative order; Residence (first seen as F2) follows with
        // its two claims together; Death, seen only once, comes last.
        assert_eq!(ids, ["F1", "F3", "F2", "F5", "F4"]);
    }

    #[test]
    fn recent_edits_screen_lists_details_and_undoes_redoes_selected_ranges() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().into(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, position: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("recent.ech"));
        app.new_name = "Alex".into();
        app.save_person();
        app.begin_edit();
        app.edit_name = "Alex Updated".into();
        app.save_edit();
        let ctx = egui::Context::default();
        let text = frame(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            text.iter()
                .find(|(label, _)| label == "Recent edits")
                .unwrap()
                .1,
        );
        assert_eq!(app.view, MainView::RecentEdits);
        let text = frame(&ctx, &mut app, vec![]);
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("Edited person: Alex Updated"))
        );
        assert!(text.iter().any(|(label, _)| label == "Applied"));
        click(
            &ctx,
            &mut app,
            text.iter().find(|(label, _)| label == "Details").unwrap().1,
        );
        let text = frame(&ctx, &mut app, vec![]);
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("Name: Alex → Alex Updated"))
        );
        click(
            &ctx,
            &mut app,
            text.iter()
                .find(|(label, _)| label == "Undo 2 edits")
                .unwrap()
                .1,
        );
        assert!(app.people.is_empty());
        assert_eq!(app.view, MainView::RecentEdits);
        let text = frame(&ctx, &mut app, vec![]);
        assert!(text.iter().any(|(label, _)| label == "Undone"));
        click(
            &ctx,
            &mut app,
            text.iter()
                .find(|(label, _)| label == "Redo 2 edits")
                .unwrap()
                .1,
        );
        assert_eq!(app.people[0].name, "Alex Updated");
    }

    #[test]
    fn gui_undo_redo_group_person_creation_and_refresh_cached_models() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Ada".into();
        app.new_sex = "Female".into();
        app.save_person();
        app.query = "Ada".into();
        app.refresh_search();
        app.replay_history(false);
        assert!(app.people.is_empty());
        assert!(app.search_cache.is_none());
        assert!(app.store.as_ref().unwrap().undo_label().is_none());
        assert!(EchelonApp::open(&path).people.is_empty());
        let mut reopened = EchelonApp::open(&path);
        reopened.replay_history(true);
        assert_eq!(reopened.people[0].name, "Ada");
        assert_eq!(reopened.people[0].sex.as_deref(), Some("Female"));
        reopened.new_name = "Blair".into();
        reopened.save_person();
        let spouse = reopened.people[0].id.clone();
        let person = reopened.selected_id.clone().unwrap();
        reopened.link_spouse(&person, &spouse);
        reopened.replay_history(false);
        assert!(reopened.marriages.is_empty());
        reopened.replay_history(true);
        assert_eq!(reopened.marriages.len(), 1);
    }

    #[test]
    fn undo_shortcuts_replay_saved_changes_but_leave_focused_text_edits_alone() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("shortcuts.ech"));
        app.new_name = "Ada".into();
        app.save_person();
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>, app: &mut EchelonApp| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            )
        };
        let event = |modifiers| egui::Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let _ = frame(vec![], &mut app);
        let _ = frame(vec![event(egui::Modifiers::COMMAND)], &mut app);
        assert!(app.people.is_empty());
        let _ = frame(
            vec![event(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT)],
            &mut app,
        );
        assert_eq!(app.people.len(), 1);
        let text_id = egui::Id::new("focused_text_test");
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.add(egui::TextEdit::singleline(&mut app.new_name).id(text_id))
                .request_focus();
        });
        let _ = frame(vec![event(egui::Modifiers::COMMAND)], &mut app);
        assert_eq!(
            app.people.len(),
            1,
            "text focus must prevent database-level undo"
        );
    }

    #[test]
    fn people_search_shortcut_and_enter_open_a_research_match() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("quick-search.ech"));
        app.new_name = "Ada Researcher".into();
        app.save_person();
        let id = app.selected_id.clone().unwrap();
        app.store
            .as_mut()
            .unwrap()
            .add_research_item(&id, "Find the census record")
            .unwrap();
        app.people = app.store.as_ref().unwrap().load_people().unwrap();
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let frame = |events: Vec<egui::Event>, app: &mut EchelonApp| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            )
        };
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let _ = frame(vec![], &mut app);
        let _ = frame(vec![key(egui::Key::K, egui::Modifiers::COMMAND)], &mut app);
        let _ = frame(vec![egui::Event::Text("census".into())], &mut app);
        let _ = frame(vec![key(egui::Key::Enter, egui::Modifiers::NONE)], &mut app);
        assert_eq!(app.selected_id.as_deref(), Some(id.as_str()));
        assert_eq!(app.profile_tab, ProfileTab::Research);
    }

    #[test]
    fn timeline_date_sort_handles_gedcom_and_iso_dates_and_unknown_dates() {
        let event = |id: &str, date: Option<&str>| echelon::Event {
            id: id.into(),
            kind: "Event".into(),
            person: "I1".into(),
            partner: None,
            date: date.map(str::to_owned),
            place: None,
            source: None,
            partnership_type: None,
        };
        let mut events = vec![
            event("E1", Some("15 MAR 1875")),
            event("E2", Some("1876-02-01")),
            event("E3", None),
            event("E4", Some("1876")),
        ];
        events.sort_by_key(timeline_date_key);
        assert_eq!(
            events
                .iter()
                .map(|event| event.id.as_str())
                .collect::<Vec<_>>(),
            ["E1", "E4", "E2", "E3"]
        );
    }

    #[test]
    fn window_edges_and_corners_request_native_resize_and_show_cursors() {
        use egui::{CursorIcon as C, ResizeDirection as D};
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        for (x, y, direction, cursor) in [
            (2.0, 2.0, D::NorthWest, C::ResizeNorthWest),
            (798.0, 2.0, D::NorthEast, C::ResizeNorthEast),
            (2.0, 598.0, D::SouthWest, C::ResizeSouthWest),
            (798.0, 598.0, D::SouthEast, C::ResizeSouthEast),
            (400.0, 2.0, D::North, C::ResizeNorth),
            (400.0, 598.0, D::South, C::ResizeSouth),
            (2.0, 300.0, D::West, C::ResizeWest),
            (798.0, 300.0, D::East, C::ResizeEast),
        ] {
            let ctx = egui::Context::default();
            let pos = egui::pos2(x, y);
            let frame = |events| {
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(rect),
                        events,
                        ..Default::default()
                    },
                    |ui| window_resize_handles(ui.ctx(), rect),
                )
            };
            let _ = frame(vec![]);
            let _ = frame(vec![egui::Event::PointerMoved(pos)]);
            let hovered = frame(vec![]);
            assert_eq!(hovered.platform_output.cursor_icon, cursor, "{direction:?}");
            let output = frame(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }]);
            assert!(
                output.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .contains(&egui::ViewportCommand::BeginResize(direction)),
                "{direction:?}"
            );
        }
        let ctx = egui::Context::default();
        let mut input = egui::RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .maximized = Some(true);
        input.events = vec![
            egui::Event::PointerMoved(egui::pos2(2.0, 2.0)),
            egui::Event::PointerButton {
                pos: egui::pos2(2.0, 2.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ];
        let output = ctx.run_ui(input, |ui| window_resize_handles(ui.ctx(), rect));
        assert!(
            !output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::BeginResize(_)))
        );
    }

    #[test]
    fn database_creation_adds_extension_without_overwriting_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("current.ech"));
        for (input, expected) in [
            ("family", "family.ech"),
            (" family tree ", "family tree.ech"),
            ("family.ech", "family.ech"),
            ("family.ECH", "family.ech"),
            ("family.", "family.ech"),
        ] {
            assert_eq!(new_database_filename(input).unwrap(), Path::new(expected));
        }
        for input in [
            "",
            " ",
            ".",
            "..",
            "../family",
            "folder/family",
            "folder\\family",
            "family.db",
        ] {
            assert!(new_database_filename(input).is_err(), "{input:?}");
        }
        let path = dir
            .path()
            .join(new_database_filename("new family").unwrap());
        app.picker_new_name = "new family".into();
        app.switch_database(&path, true).unwrap();
        assert!(app.picker_new_name.is_empty());
        assert!(path.is_file());
        app.new_name = "Saved Person".into();
        app.save_person();
        app.picker_new_name = "keep on failure".into();
        assert!(app.switch_database(&path, true).is_err());
        assert_eq!(app.picker_new_name, "keep on failure");
        assert_eq!(
            Store::open_existing(&path).unwrap().load_people().unwrap()[0].name,
            "Saved Person"
        );
    }

    #[test]
    fn recent_databases_keep_four_unique_successful_opens_and_persist_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("first.ech"));
        let settings = dir.path().join("last-database.txt");
        let history = dir.path().join("recent-databases.txt");
        app.settings_path = Some(settings.clone());
        app.remember_database();
        for i in 0..5 {
            app.switch_database(&dir.path().join(format!("tree {i}.ech")), true)
                .unwrap();
        }
        assert_eq!(app.recent_databases.len(), 4);
        assert_eq!(
            app.recent_databases[0],
            canon(&dir.path().join("tree 4.ech"))
        );
        assert_eq!(
            app.recent_databases[3],
            canon(&dir.path().join("tree 1.ech"))
        );
        let reopen = dir.path().join("tree 2.ech");
        let reopen_canon = canon(&reopen);
        app.switch_database(&reopen, false).unwrap();
        assert_eq!(app.recent_databases[0], reopen_canon);
        assert_eq!(app.recent_databases.len(), 4);
        assert_eq!(load_last_database(&settings).unwrap(), Some(reopen_canon));
        assert_eq!(
            load_recent_databases(&history).unwrap(),
            app.recent_databases
        );
        let before = app.recent_databases.clone();
        let missing = dir.path().join("missing.ech");
        assert!(app.switch_database(&missing, false).is_err());
        assert!(!missing.exists());
        assert_eq!(app.recent_databases, before);
        assert_eq!(load_recent_databases(&history).unwrap(), before);
        let equivalent = dir.path().join(".").join("tree 2.ech");
        app.switch_database(&equivalent, false).unwrap();
        assert_eq!(app.recent_databases, before);
    }

    #[test]
    fn database_navigation_keeps_sidebar_and_renders_files_in_central_panel() {
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> egui::FullOutput {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            )
        }
        fn collect(shape: &egui::epaint::Shape, labels: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => labels.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, labels);
                    }
                }
                _ => {}
            }
        }
        fn labels(output: &egui::FullOutput) -> Vec<(String, egui::Pos2)> {
            let mut labels = Vec::new();
            for shape in &output.shapes {
                collect(&shape.shape, &mut labels);
            }
            labels
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("family.ech"));
        app.new_name = "Alex One".into();
        app.save_person();
        let selected = app.selected_id.clone();
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let output = frame(&ctx, &mut app, vec![]);
        let initial = labels(&output);
        let database = initial
            .iter()
            .find(|(text, _)| text == "Database")
            .unwrap()
            .1;
        let profile = initial
            .iter()
            .find(|(text, _)| text == "Profile")
            .unwrap()
            .1;
        let tree = initial
            .iter()
            .find(|(text, _)| text == "Tree view")
            .unwrap()
            .1;
        assert!(database.x < profile.x && profile.x < tree.x);
        click(&ctx, &mut app, database);
        assert_eq!(app.view, MainView::Database);
        let output = frame(&ctx, &mut app, vec![]);
        let current = labels(&output);
        assert!(current.iter().any(|(text, _)| text == "People"));
        assert!(current.iter().any(|(text, _)| text.contains("Alex One")));
        assert!(current.iter().any(|(text, _)| text == "family.ech"));
        assert!(current.iter().any(|(text, _)| text == "·  1 person"));
        for title in [
            "Browse…",
            "Create database",
            "Import GEDCOM",
            "Export GEDCOM",
        ] {
            assert!(current.iter().any(|(text, _)| text == title));
        }
        assert!(
            !current
                .iter()
                .any(|(text, _)| text == "Back" || text == "Import / Export")
        );
        for hidden in ["Open database", "Locations", "Up"] {
            assert!(!current.iter().any(|(text, _)| text == hidden));
        }
        assert!(app.picker_task.is_none());
        assert_eq!(app.selected_id, selected);
        for task in [
            PickerTab::Open,
            PickerTab::New,
            PickerTab::Import,
            PickerTab::Export,
        ] {
            let output = frame(&ctx, &mut app, vec![]);
            let position = labels(&output)
                .iter()
                .find(|(text, _)| {
                    text == if task == PickerTab::Open {
                        "Browse…"
                    } else {
                        task.title()
                    }
                })
                .unwrap()
                .1;
            click(&ctx, &mut app, position);
            assert_eq!(app.picker_task, Some(task));
            let output = frame(&ctx, &mut app, vec![]);
            let task_labels = labels(&output);
            assert!(task_labels.iter().any(|(text, _)| text == "Locations"));
            assert!(task_labels.iter().any(|(text, _)| text == "Up"));
            if let Some(action) = match task {
                PickerTab::New => Some("Create"),
                PickerTab::Export => Some("Export"),
                _ => None,
            } {
                let position = task_labels
                    .iter()
                    .find(|(text, _)| text == action)
                    .unwrap()
                    .1;
                assert!(
                    position.x > database.x && position.y < 900.0,
                    "file action remains in the central viewport"
                );
            }
            // Changing tasks cancels the prior task's pending file operation.
            app.pending_switch = Some((dir.path().join("cancelled.ech"), true));
            app.pending_import = Some(dir.path().join("cancelled.ged"));
            let other = if task == PickerTab::Open {
                PickerTab::New
            } else {
                PickerTab::Open
            };
            let position = task_labels
                .iter()
                .find(|(text, _)| {
                    text == if other == PickerTab::Open {
                        "Browse…"
                    } else {
                        other.title()
                    }
                })
                .unwrap()
                .1;
            click(&ctx, &mut app, position);
            assert!(app.pending_switch.is_none() && app.pending_import.is_none());
        }
        app.pending_switch = Some((dir.path().join("other.ech"), true));
        app.pending_import = Some(dir.path().join("import.ged"));
        let tree_now = labels(&frame(&ctx, &mut app, vec![]))
            .iter()
            .find(|(text, _)| text == "Tree view")
            .unwrap()
            .1;
        click(&ctx, &mut app, tree_now);
        assert_eq!(app.view, MainView::Tree);
        assert!(app.pending_switch.is_none() && app.pending_import.is_none());
        let profile_now = labels(&frame(&ctx, &mut app, vec![]))
            .iter()
            .find(|(text, _)| text == "Profile")
            .unwrap()
            .1;
        click(&ctx, &mut app, profile_now);
        assert_eq!(app.view, MainView::Profile);
        assert_eq!(app.selected_id, selected);
        app.remember_database();
        let recent = dir.path().join("recent-example.ech");
        Store::open(&recent)
            .unwrap()
            .add_person("Recent Person", None)
            .unwrap();
        app.recent_databases.push(recent.clone());
        let database_now = labels(&frame(&ctx, &mut app, vec![]))
            .iter()
            .find(|(text, _)| text == "Database")
            .unwrap()
            .1;
        click(&ctx, &mut app, database_now);
        let output = frame(&ctx, &mut app, vec![]);
        let visible = labels(&output);
        let heading = visible
            .iter()
            .find(|(text, _)| text == "Recent databases")
            .unwrap()
            .1;
        let filename = visible
            .iter()
            .find(|(text, _)| text == "family.ech")
            .unwrap()
            .1;
        assert!(heading.y > filename.y);
        let recent_button = visible
            .iter()
            .find(|(text, _)| text == "recent-example.ech")
            .unwrap()
            .1;
        click(&ctx, &mut app, recent_button);
        assert_eq!(app.database_path, canon(&recent).display().to_string());
        assert_eq!(app.people[0].name, "Recent Person");
        assert_eq!(app.recent_databases[0], canon(&recent));
        assert!(app.pending_switch.is_none());
    }

    #[test]
    fn profile_tab_bar_switches_tabs_and_resets_to_overview_on_person_switch() {
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> egui::FullOutput {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            )
        }
        fn collect(shape: &egui::epaint::Shape, labels: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => labels.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, labels);
                    }
                }
                _ => {}
            }
        }
        fn labels(output: &egui::FullOutput) -> Vec<(String, egui::Pos2)> {
            let mut labels = Vec::new();
            for shape in &output.shapes {
                collect(&shape.shape, &mut labels);
            }
            labels
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("family.ech"));
        app.new_name = "Alex One".into();
        app.save_person();
        app.new_name = "Sam Two".into();
        app.save_person();
        let second = app.selected_id.clone().unwrap();
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        assert_eq!(app.profile_tab, ProfileTab::Overview);
        for (label, tab) in [
            ("Family", ProfileTab::Family),
            ("Timeline", ProfileTab::Timeline),
            ("Sources", ProfileTab::Sources),
            ("Notes", ProfileTab::Notes),
            ("Research", ProfileTab::Research),
            ("Facts", ProfileTab::Facts),
        ] {
            let output = frame(&ctx, &mut app, vec![]);
            let position = labels(&output)
                .iter()
                .find(|(text, _)| {
                    if tab == ProfileTab::Research {
                        text.starts_with("Research (")
                    } else {
                        text == label
                    }
                })
                .unwrap()
                .1;
            click(&ctx, &mut app, position);
            assert_eq!(app.profile_tab, tab);
        }
        // Selecting a different person lands back on Overview.
        let output = frame(&ctx, &mut app, vec![]);
        let alex_row = labels(&output)
            .iter()
            .find(|(text, _)| text.contains("Alex One"))
            .unwrap()
            .1;
        click(&ctx, &mut app, alex_row);
        assert_ne!(app.selected_id.as_deref(), Some(second.as_str()));
        assert_eq!(app.profile_tab, ProfileTab::Overview);
    }

    #[test]
    fn unsaved_note_and_research_drafts_follow_their_person() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("drafts.ech"));
        app.new_name = "Person One".into();
        app.save_person();
        let first = app.selected_id.clone().unwrap();
        app.new_name = "Person Two".into();
        app.save_person();
        let second = app.selected_id.clone().unwrap();
        app.note_drafts
            .insert(first.clone(), "Unfinished note".into());
        app.research_drafts
            .insert(first.clone(), "Find a record".into());

        app.select_person(second);
        app.select_person(first.clone());
        let person = app
            .people
            .iter()
            .find(|person| person.id == first)
            .unwrap()
            .clone();
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let _ = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                ..Default::default()
            },
            |ui| {
                app.draw_profile_notes(ui, Palette::default_theme(), &person);
                app.draw_profile_research(ui, Palette::default_theme(), &person);
            },
        );
        assert_eq!(app.note_text, "Unfinished note");
        assert_eq!(app.research_new, "Find a record");
    }

    #[test]
    fn facts_tab_adds_a_sourced_claim_and_displays_its_citation() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> egui::FullOutput {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            )
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("facts-ui.ech"));
        app.new_name = "Evidence Person".into();
        app.save_person();
        let person_id = app.selected_id.clone().unwrap();
        let source = app
            .store
            .as_mut()
            .unwrap()
            .add_source("Birth register", Some("County archive"))
            .unwrap();
        app.profile_tab = ProfileTab::Facts;
        app.fact_date = "12 MAR 1875".into();
        app.fact_place = "Phoenix".into();
        app.fact_source = Some(source.id.clone());
        app.fact_citation_detail = "Page 18".into();
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let output = frame(&ctx, &mut app, vec![]);
        let mut text = Vec::new();
        for shape in &output.shapes {
            labels(&shape.shape, &mut text);
        }
        let button = text
            .iter()
            .find(|(label, _)| label == "Add fact")
            .unwrap()
            .1;
        click(&ctx, &mut app, button);

        let facts = app.store.as_ref().unwrap().load_facts(&person_id).unwrap();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].kind, "Birth");
        assert_eq!(facts[0].date.as_deref(), Some("12 MAR 1875"));
        assert_eq!(facts[0].citations[0].source, source.id);
        let output = frame(&ctx, &mut app, vec![]);
        let mut text = Vec::new();
        for shape in &output.shapes {
            labels(&shape.shape, &mut text);
        }
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("Birth register"))
        );
        assert!(text.iter().any(|(label, _)| label.contains("Page 18")));
    }

    #[test]
    fn family_tab_links_a_parent_with_a_type_and_lets_the_type_be_edited() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2200.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("family-ui.ech"));
        app.new_name = "Birth Parent".into();
        app.save_person();
        let parent_id = app.selected_id.clone().unwrap();
        app.new_name = "Child Person".into();
        app.save_person();
        let child_id = app.selected_id.clone().unwrap();
        app.profile_tab = ProfileTab::Family;
        app.selected_parent = Some(parent_id.clone());
        app.new_parent_relationship_type = "Adoptive".into();

        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Link parent"));

        assert_eq!(
            app.store
                .as_ref()
                .unwrap()
                .relationship_type(&parent_id, &child_id)
                .unwrap(),
            "Adoptive"
        );
        let text = frame(&ctx, &mut app, vec![]);
        assert!(text.iter().any(|(label, _)| label == "(Adoptive)"));

        click(&ctx, &mut app, find(&text, "Edit relationship"));
        assert_eq!(
            app.editing_relationship,
            Some((parent_id.clone(), child_id.clone()))
        );
        app.editing_relationship_type = "Guardian".into();
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Save"));

        assert_eq!(
            app.store
                .as_ref()
                .unwrap()
                .relationship_type(&parent_id, &child_id)
                .unwrap(),
            "Guardian"
        );
        assert!(app.editing_relationship.is_none());
        let text = frame(&ctx, &mut app, vec![]);
        assert!(text.iter().any(|(label, _)| label == "(Guardian)"));
    }

    #[test]
    fn family_tab_records_relationship_details_and_a_citation() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2200.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("family-details-ui.ech"));
        app.new_name = "Birth Parent".into();
        app.save_person();
        let parent_id = app.selected_id.clone().unwrap();
        app.new_name = "Child Person".into();
        app.save_person();
        let child_id = app.selected_id.clone().unwrap();
        app.store
            .as_mut()
            .unwrap()
            .add_parent(&parent_id, &child_id)
            .unwrap();
        app.links.push((parent_id.clone(), child_id.clone()));
        let source = app
            .store
            .as_mut()
            .unwrap()
            .add_source("Adoption decree", Some("County court"))
            .unwrap();
        app.profile_tab = ProfileTab::Family;

        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Edit relationship"));
        app.editing_relationship_date = "5 JUN 1930".into();
        app.editing_relationship_place = "Topeka, Kansas".into();
        app.editing_relationship_note = "Finalized adoption".into();
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Save"));

        let relationship = app
            .store
            .as_ref()
            .unwrap()
            .relationship(&parent_id, &child_id)
            .unwrap();
        assert_eq!(relationship.date.as_deref(), Some("5 JUN 1930"));
        assert_eq!(relationship.place.as_deref(), Some("Topeka, Kansas"));
        assert_eq!(relationship.note.as_deref(), Some("Finalized adoption"));
        let text = frame(&ctx, &mut app, vec![]);
        assert!(
            text.iter()
                .any(|(label, _)| label == "5 JUN 1930 · Topeka, Kansas")
        );
        assert!(text.iter().any(|(label, _)| label == "Finalized adoption"));

        click(&ctx, &mut app, find(&text, "Add citation"));
        app.relationship_source = Some(source.id.clone());
        app.relationship_citation_detail = "Page 9".into();
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Cite source"));

        let relationship = app
            .store
            .as_ref()
            .unwrap()
            .relationship(&parent_id, &child_id)
            .unwrap();
        assert_eq!(relationship.citations.len(), 1);
        assert_eq!(relationship.citations[0].source, source.id);
        let text = frame(&ctx, &mut app, vec![]);
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("Adoption decree"))
        );
        assert!(text.iter().any(|(label, _)| label == "Page 9"));

        click(&ctx, &mut app, find(&text, "Remove citation"));
        assert!(
            app.store
                .as_ref()
                .unwrap()
                .relationship(&parent_id, &child_id)
                .unwrap()
                .citations
                .is_empty()
        );
    }

    #[test]
    fn spouses_card_links_a_partnership_with_a_type_and_lets_the_type_be_edited() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(
            ctx: &egui::Context,
            app: &mut EchelonApp,
            events: Vec<egui::Event>,
        ) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2200.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                frame(
                    ctx,
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("partnership-ui.ech"));
        app.new_name = "Alex".into();
        app.save_person();
        let a = app.selected_id.clone().unwrap();
        app.new_name = "Blair".into();
        app.save_person();
        let b = app.selected_id.clone().unwrap();
        app.selected_id = Some(a.clone());
        app.profile_tab = ProfileTab::Family;

        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let text = frame(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            find(&text, "Link a spouse / marriage details"),
        );
        app.selected_spouse = Some(b.clone());
        app.new_partnership_type = "Civil union".into();
        // Let the collapsing header's open animation settle before reading its contents.
        for _ in 0..10 {
            frame(&ctx, &mut app, vec![]);
        }
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Link spouse"));

        let marriages = app.store.as_ref().unwrap().load_marriages().unwrap();
        assert_eq!(marriages.len(), 1);
        assert_eq!(
            marriages[0].partnership_type.as_deref(),
            Some("Civil union")
        );
        let text = frame(&ctx, &mut app, vec![]);
        assert!(text.iter().any(|(label, _)| label == "Civil union"));

        click(&ctx, &mut app, find(&text, "Edit type"));
        assert_eq!(app.editing_partnership, Some(marriages[0].id.clone()));
        app.editing_partnership_type = "Religious union".into();
        let text = frame(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, find(&text, "Save"));

        let marriages = app.store.as_ref().unwrap().load_marriages().unwrap();
        assert_eq!(
            marriages[0].partnership_type.as_deref(),
            Some("Religious union")
        );
        assert!(app.editing_partnership.is_none());
        let text = frame(&ctx, &mut app, vec![]);
        assert!(text.iter().any(|(label, _)| label == "Religious union"));
    }

    #[test]
    fn family_tab_shows_full_half_and_step_siblings_without_overclaiming_biology() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(ctx: &egui::Context, app: &mut EchelonApp) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2200.0),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("siblings-ui.ech"));
        app.new_name = "Mom".into();
        app.save_person();
        let mom = app.selected_id.clone().unwrap();
        app.new_name = "Dad".into();
        app.save_person();
        let dad = app.selected_id.clone().unwrap();
        app.new_name = "Alex".into();
        app.save_person();
        let alex = app.selected_id.clone().unwrap();
        app.new_name = "Full Sib".into();
        app.save_person();
        let full_sib = app.selected_id.clone().unwrap();
        app.new_name = "Half Sib".into();
        app.save_person();
        let half_sib = app.selected_id.clone().unwrap();
        app.new_name = "Step Dad".into();
        app.save_person();
        let step_dad = app.selected_id.clone().unwrap();
        app.new_name = "Step Sib".into();
        app.save_person();
        let step_sib = app.selected_id.clone().unwrap();

        let store = app.store.as_mut().unwrap();
        store
            .add_parent_with_type(&mom, &alex, "Biological")
            .unwrap();
        store.add_parent_with_type(&dad, &alex, "Adoptive").unwrap();
        store
            .add_parent_with_type(&mom, &full_sib, "Biological")
            .unwrap();
        store
            .add_parent_with_type(&dad, &full_sib, "Biological")
            .unwrap();
        store
            .add_parent_with_type(&dad, &half_sib, "Biological")
            .unwrap();
        store.link_spouses(&mom, &step_dad, None, None).unwrap();
        store
            .add_parent_with_type(&step_dad, &step_sib, "Biological")
            .unwrap();
        app.links = store.all_links().unwrap();
        app.marriages = store.load_marriages().unwrap();

        app.selected_id = Some(alex.clone());
        app.profile_tab = ProfileTab::Family;
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let text = frame(&ctx, &mut app);

        assert!(text.iter().any(|(label, _)| label == "Full sibling"));
        assert!(text.iter().any(|(label, _)| label == "Half-sibling"));
        assert!(text.iter().any(|(label, _)| label == "Step-sibling"));
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("not Biological on both sides"))
        );
        assert!(text.iter().any(|(label, _)| label == "Full Sib"));
        assert!(text.iter().any(|(label, _)| label == "Half Sib"));
        assert!(text.iter().any(|(label, _)| label == "Step Sib"));
    }

    #[test]
    fn sources_tab_adds_a_repository_and_collection_and_links_a_source_to_both() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(ctx: &egui::Context, app: &mut EchelonApp) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2600.0),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0, 2600.0),
                        )),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ],
                        ..Default::default()
                    },
                    |ui| app.draw_app(ui),
                );
                let _ = output;
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            // Last match, not first: an "Add X" section heading and its
            // submit button share the same text, heading painted first.
            text.iter()
                .rev()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("sources-ui.ech"));
        app.new_name = "Alex".into();
        app.save_person();
        app.profile_tab = ProfileTab::Sources;
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());

        // Open the Repositories section and add one.
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Repositories"));
        // Let the collapsing header's open animation settle.
        for _ in 0..10 {
            frame(&ctx, &mut app);
        }
        app.repository_name = "Family History Library".into();
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Add repository"));
        let repositories = app.store.as_ref().unwrap().load_repositories().unwrap();
        assert_eq!(repositories.len(), 1);
        let repo_id = repositories[0].id.clone();

        // Open the Collections section, pick the repository, and add one.
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Collections"));
        for _ in 0..10 {
            frame(&ctx, &mut app);
        }
        app.collection_name = "1900 US Census".into();
        app.collection_repository_id = Some(repo_id.clone());
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Add collection"));
        let collections = app.store.as_ref().unwrap().load_collections().unwrap();
        assert_eq!(collections.len(), 1);
        let collection_id = collections[0].id.clone();
        assert_eq!(collections[0].repository.as_deref(), Some(repo_id.as_str()));

        // Add a source and link it to both via the pickers' backing fields.
        app.source_title = "Smith household, 1900 census".into();
        app.source_repository_id = Some(repo_id.clone());
        app.source_collection_id = Some(collection_id.clone());
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Add source"));

        let sources = app.store.as_ref().unwrap().load_sources().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].repository_id.as_deref(), Some(repo_id.as_str()));
        assert_eq!(
            sources[0].collection_id.as_deref(),
            Some(collection_id.as_str())
        );
        let text = frame(&ctx, &mut app);
        assert!(
            text.iter()
                .any(|(label, _)| label == "Family History Library")
        );
        assert!(text.iter().any(|(label, _)| label == "1900 US Census"));
    }

    #[test]
    fn media_tab_adds_a_file_links_a_person_and_warns_when_the_file_goes_missing() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(ctx: &egui::Context, app: &mut EchelonApp) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2600.0),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                let _ = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0, 2600.0),
                        )),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ],
                        ..Default::default()
                    },
                    |ui| app.draw_app(ui),
                );
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .rev()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let files_dir = dir.path().join("files");
        std::fs::create_dir(&files_dir).unwrap();
        std::fs::write(files_dir.join("report.pdf"), b"not a real pdf").unwrap();

        let mut app = EchelonApp::open(&dir.path().join("media.ech"));
        app.new_name = "Alex".into();
        app.save_person();
        app.profile_tab = ProfileTab::Media;
        app.media_picker_dir = files_dir.clone();
        app.media_picker_location = files_dir.display().to_string();
        app.media_picker_open = true;
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());

        // Pick the file from the browser; the kind is guessed from its extension.
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "report.pdf"));
        assert_eq!(app.media_new_kind, "Document");
        assert!(app.media_new_path.ends_with("report.pdf"));

        app.media_new_caption = "Will excerpt".into();
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Add Alex to this list"));
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Add media"));

        let media = app.store.as_ref().unwrap().load_media().unwrap();
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].caption.as_deref(), Some("Will excerpt"));
        assert_eq!(media[0].kind, "Document");
        assert_eq!(media[0].people, vec![app.selected_id.clone().unwrap()]);

        let text = frame(&ctx, &mut app);
        assert!(text.iter().any(|(label, _)| label == "Will excerpt"));

        // Moving the file away surfaces the missing-file warning on reload.
        std::fs::remove_file(files_dir.join("report.pdf")).unwrap();
        let text = frame(&ctx, &mut app);
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("File not found"))
        );

        // Relocating points the record at the file's new location.
        std::fs::write(files_dir.join("report-v2.pdf"), b"replacement file").unwrap();
        click(&ctx, &mut app, find(&text, "Locate file…"));
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "report-v2.pdf"));
        let media = app.store.as_ref().unwrap().load_media().unwrap();
        assert!(media[0].path.ends_with("report-v2.pdf"));
        let text = frame(&ctx, &mut app);
        assert!(
            !text
                .iter()
                .any(|(label, _)| label.contains("File not found"))
        );
    }

    #[test]
    fn research_queue_sorts_by_priority_and_edits_details_and_a_completion_note() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(ctx: &egui::Context, app: &mut EchelonApp) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 2600.0),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                let _ = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0, 2600.0),
                        )),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ],
                        ..Default::default()
                    },
                    |ui| app.draw_app(ui),
                );
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .rev()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }
        fn find_near(text: &[(String, egui::Pos2)], label: &str, near_y: f32) -> egui::Pos2 {
            text.iter()
                .filter(|(found, _)| found == label)
                .min_by(|a, b| (a.1.y - near_y).abs().total_cmp(&(b.1.y - near_y).abs()))
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("queue.ech"));
        app.new_name = "Alex".into();
        app.save_person();
        let alex = app.selected_id.clone().unwrap();
        let store = app.store.as_mut().unwrap();
        let low = store
            .add_research_item(&alex, "Find Alex's birth record")
            .unwrap();
        let high = store
            .add_research_item(&alex, "Confirm Alex's parents")
            .unwrap();
        store
            .set_research_item_details(&low.id, Some("Low"), None, None, None, None)
            .unwrap();
        store
            .set_research_item_details(&high.id, Some("High"), None, None, None, None)
            .unwrap();

        app.view = MainView::ResearchQueue;
        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());

        // High priority is listed before Low.
        let text = frame(&ctx, &mut app);
        let high_pos = find(&text, "Confirm Alex's parents");
        let low_pos = find(&text, "Find Alex's birth record");
        assert!(high_pos.y < low_pos.y);

        // Edit the high-priority item's due date and place.
        click(&ctx, &mut app, find_near(&text, "Edit details", high_pos.y));
        assert_eq!(
            app.editing_research_details.as_deref(),
            Some(high.id.as_str())
        );
        app.research_detail_due_date = "2027-02-01".into();
        app.research_detail_place = "County archive".into();
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Save"));
        assert_eq!(app.editing_research_details, None);
        let reloaded = app
            .store
            .as_ref()
            .unwrap()
            .load_research_items(&alex)
            .unwrap();
        let updated = reloaded.iter().find(|item| item.id == high.id).unwrap();
        assert_eq!(updated.due_date.as_deref(), Some("2027-02-01"));
        assert_eq!(updated.place.as_deref(), Some("County archive"));

        // Completing the item, then recording a completion note from the queue.
        app.store
            .as_mut()
            .unwrap()
            .set_research_item_done(&high.id, true)
            .unwrap();
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Show 1 completed item"));
        for _ in 0..10 {
            frame(&ctx, &mut app);
        }
        let text = frame(&ctx, &mut app);
        let completed_pos = find(&text, "Confirm Alex's parents");
        click(
            &ctx,
            &mut app,
            find_near(&text, "Edit details", completed_pos.y),
        );
        app.research_detail_completion_note = "Found the record at the county archive.".into();
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Save"));
        let reloaded = app
            .store
            .as_ref()
            .unwrap()
            .load_research_items(&alex)
            .unwrap();
        let updated = reloaded.iter().find(|item| item.id == high.id).unwrap();
        assert_eq!(
            updated.completion_note.as_deref(),
            Some("Found the record at the county archive.")
        );
    }

    #[test]
    fn relationship_review_flags_a_cycle_from_import_and_links_back_to_the_profile() {
        fn labels(shape: &egui::epaint::Shape, output: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => output.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        labels(shape, output);
                    }
                }
                _ => {}
            }
        }
        fn frame(ctx: &egui::Context, app: &mut EchelonApp) -> Vec<(String, egui::Pos2)> {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_app(ui),
            );
            let mut text = Vec::new();
            for shape in &output.shapes {
                labels(&shape.shape, &mut text);
            }
            text
        }
        fn click(ctx: &egui::Context, app: &mut EchelonApp, pos: egui::Pos2) {
            for pressed in [true, false] {
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0, 900.0),
                        )),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ],
                        ..Default::default()
                    },
                    |ui| app.draw_app(ui),
                );
                let _ = output;
            }
        }
        fn find(text: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
            text.iter()
                .find(|(found, _)| found == label)
                .unwrap_or_else(|| panic!("label {label:?} not found in {text:?}"))
                .1
        }

        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("review-ui.ech"));
        app.new_name = "Solo".into();
        app.save_person();

        let ctx = egui::Context::default();
        apply_theme(&ctx, Palette::default_theme());
        let text = frame(&ctx, &mut app);
        click(&ctx, &mut app, find(&text, "Relationship review"));
        assert_eq!(app.view, MainView::Review);
        let text = frame(&ctx, &mut app);
        assert!(text.iter().any(|(label, _)| label == "No issues found."));

        // A GEDCOM import bypasses the normal cycle guard (it inserts links
        // directly), so this is the realistic way a cycle enters a database.
        let tree = echelon::gedcom::GedcomTree {
            people: vec![
                echelon::gedcom::GedcomPerson {
                    xref: "@I1@".into(),
                    name: "Alex".into(),
                    ..Default::default()
                },
                echelon::gedcom::GedcomPerson {
                    xref: "@I2@".into(),
                    name: "Blair".into(),
                    ..Default::default()
                },
            ],
            links: vec![
                ("@I1@".into(), "@I2@".into()),
                ("@I2@".into(), "@I1@".into()),
            ],
            ..Default::default()
        };
        app.store.as_mut().unwrap().import_gedcom(&tree).unwrap();
        app.people = app.store.as_ref().unwrap().load_people().unwrap();
        app.links = app.store.as_ref().unwrap().all_links().unwrap();

        let text = frame(&ctx, &mut app);
        assert!(text.iter().any(|(label, _)| label == "Cycle"));
        assert!(
            text.iter()
                .any(|(label, _)| label.contains("parent/child cycle"))
        );
        click(&ctx, &mut app, find(&text, "Alex"));
        assert_eq!(app.view, MainView::Profile);
        let alex = app
            .people
            .iter()
            .find(|p| p.name == "Alex")
            .unwrap()
            .id
            .clone();
        assert_eq!(app.selected_id, Some(alex));
    }

    #[test]
    fn person_picker_stays_open_for_filter_clicks_and_typing_then_selects_result() {
        fn frame(
            ctx: &egui::Context,
            people: &[Person],
            selected: &mut Option<String>,
            query: &mut PersonPickerState,
            events: Vec<egui::Event>,
        ) -> (egui::Response, egui::FullOutput) {
            let mut response = None;
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    events,
                    ..Default::default()
                },
                |root| {
                    egui::CentralPanel::default().show_inside(root, |ui| {
                        response = Some(person_picker(
                            ui,
                            "test_picker",
                            people,
                            &Default::default(),
                            selected,
                            query,
                        ));
                    });
                },
            );
            (response.unwrap(), output)
        }
        fn button(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        }
        fn texts(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::epaint::Shape::Text(text) => out.push((
                    text.galley.text().to_owned(),
                    text.pos + text.galley.size() / 2.0,
                )),
                egui::epaint::Shape::Vec(shapes) => {
                    for shape in shapes {
                        texts(shape, out);
                    }
                }
                _ => {}
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("picker.ech"));
        for name in ["José Piña", "Blair Smith", "Casey Brown"] {
            app.new_name = name.into();
            app.save_person();
        }
        let ctx = egui::Context::default();
        let mut selected = None;
        let mut query = PersonPickerState::default();
        let (response, _) = frame(&ctx, &app.people, &mut selected, &mut query, vec![]);
        let pos = response.rect.center();
        frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(pos, true),
        );
        let (response, _) = frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(pos, false),
        );
        assert!(egui::ComboBox::is_open(&ctx, response.id));
        frame(&ctx, &app.people, &mut selected, &mut query, vec![]);
        assert!(
            egui::ComboBox::is_open(&ctx, response.id),
            "still open after idle frame"
        );
        let field = ctx
            .read_response(response.id.with("filter"))
            .unwrap()
            .rect
            .center();
        frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(field, true),
        );
        frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(field, false),
        );
        assert!(
            egui::ComboBox::is_open(&ctx, response.id),
            "clicking the filter must not close the popup"
        );
        let (_, output) = frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            vec![egui::Event::Text("jose".into())],
        );
        assert_eq!(query.query, "jose");
        assert!(egui::ComboBox::is_open(&ctx, response.id));
        let mut labels = Vec::new();
        for shape in &output.shapes {
            texts(&shape.shape, &mut labels);
        }
        assert!(labels.iter().any(|(text, _)| text == "1 matching people"));
        assert!(!labels.iter().any(|(text, _)| text.contains("Blair Smith")));
        let result = labels
            .iter()
            .find(|(text, _)| text.starts_with("José Piña ·"))
            .unwrap()
            .1;
        frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(result, true),
        );
        frame(
            &ctx,
            &app.people,
            &mut selected,
            &mut query,
            button(result, false),
        );
        assert_eq!(selected.as_deref(), Some(app.people[0].id.as_str()));
        assert!(!egui::ComboBox::is_open(&ctx, response.id));
    }

    #[test]
    fn spouse_suggestions_preselect_only_one_coparent_and_refresh_after_changes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("suggestions.ech"));
        let mut ids = Vec::new();
        for name in [
            "Alex",
            "Blair",
            "Casey",
            "Child One",
            "Child Two",
            "Unrelated",
        ] {
            app.new_name = name.into();
            app.save_person();
            ids.push(app.selected_id.clone().unwrap());
        }
        let (a, b, c, kid1, kid2) = (&ids[0], &ids[1], &ids[2], &ids[3], &ids[4]);
        for kid in [kid1, kid2] {
            app.selected_id = Some(kid.clone());
            app.link_parent(a);
            app.link_parent(b);
        }
        app.prepare_spouse_form(a);
        assert_eq!(app.spouse_suggestions, vec![(b.clone(), 2)]);
        assert_eq!(app.selected_spouse.as_ref(), Some(b));
        // Preparing a suggestion never writes a marriage.
        assert!(
            app.store
                .as_ref()
                .unwrap()
                .load_marriages()
                .unwrap()
                .is_empty()
        );
        app.prepare_spouse_form(b);
        assert_eq!(app.selected_spouse.as_ref(), Some(a));
        app.prepare_spouse_form(kid1);
        assert!(app.spouse_suggestions.is_empty());
        assert!(app.selected_spouse.is_none());
        app.prepare_spouse_form(a);
        app.selected_id = Some(kid2.clone());
        app.link_parent(c);
        app.prepare_spouse_form(a);
        assert_eq!(app.spouse_suggestions, vec![(b.clone(), 2), (c.clone(), 1)]);
        assert!(app.selected_spouse.is_none());
        // A user's choice survives subsequent repaints.
        app.selected_spouse = Some(c.clone());
        app.prepare_spouse_form(a);
        assert_eq!(app.selected_spouse.as_ref(), Some(c));
        app.link_spouse(b, a); // Reverse orientation is also excluded.
        app.prepare_spouse_form(a);
        assert_eq!(app.spouse_suggestions, vec![(c.clone(), 1)]);
        assert_eq!(app.selected_spouse.as_ref(), Some(c));
        app.pending_unlink = Some((c.clone(), kid2.clone()));
        app.confirm_unlink();
        app.prepare_spouse_form(a);
        assert!(app.spouse_suggestions.is_empty());
        assert!(app.selected_spouse.is_none());
        // Reloaded family data produces the same suggestions without extra writes.
        let mut reopened = EchelonApp::open(&dir.path().join("suggestions.ech"));
        reopened.prepare_spouse_form(a);
        assert!(reopened.spouse_suggestions.is_empty());
        assert_eq!(reopened.marriages.len(), 1);
    }

    #[test]
    fn gedcom_export_and_import_round_trip_a_non_biological_relationship_type() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("adoption.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Parent".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Child".into();
        app.save_person();
        let child = app.selected_id.clone().unwrap();
        app.store
            .as_mut()
            .unwrap()
            .add_parent_with_type(&parent, &child, "Adoptive")
            .unwrap();
        app.links.push((parent.clone(), child.clone()));
        let target = dir.path().join("adoption.ged");
        app.export_gedcom_file(&target).unwrap();
        assert!(target.exists());
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(text.contains("2 PEDI adopted"), "{text}");

        let tree = echelon::gedcom::parse(&text).unwrap();
        let reimported = dir.path().join("adoption-reimport.ech");
        let mut app2 = EchelonApp::open(&reimported);
        app2.store.as_mut().unwrap().import_gedcom(&tree).unwrap();
        let people = app2.store.as_ref().unwrap().load_people().unwrap();
        let reimported_parent = people.iter().find(|p| p.name == "Parent").unwrap();
        let reimported_child = people.iter().find(|p| p.name == "Child").unwrap();
        assert_eq!(
            app2.store
                .as_ref()
                .unwrap()
                .relationship_type(&reimported_parent.id, &reimported_child.id)
                .unwrap(),
            "Adoptive"
        );

        // A plain biological link still exports with no PEDI tag.
        app.store
            .as_mut()
            .unwrap()
            .set_relationship_type(&parent, &child, "Biological")
            .unwrap();
        app.export_gedcom_file(&target).unwrap();
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(!text.contains("PEDI"), "{text}");
    }

    #[test]
    fn gedcom_export_stops_when_a_childs_two_parents_disagree_on_relationship_type() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mixed.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Mom".into();
        app.save_person();
        let mom = app.selected_id.clone().unwrap();
        app.new_name = "Stepdad".into();
        app.save_person();
        let stepdad = app.selected_id.clone().unwrap();
        app.new_name = "Kid".into();
        app.save_person();
        let kid = app.selected_id.clone().unwrap();
        let store = app.store.as_mut().unwrap();
        store
            .add_parent_with_type(&mom, &kid, "Biological")
            .unwrap();
        store.add_parent_with_type(&stepdad, &kid, "Step").unwrap();
        app.links.push((mom.clone(), kid.clone()));
        app.links.push((stepdad.clone(), kid.clone()));
        let target = dir.path().join("mixed.ged");
        let error = app.export_gedcom_file(&target).unwrap_err();
        assert!(
            error.contains("different recorded relationship type"),
            "{error}"
        );
        assert!(!target.exists());
    }

    #[test]
    fn gedcom_export_and_import_round_trip_a_fact_with_citations_and_structured_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fact.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Carpenter".into();
        app.save_person();
        let person = app.selected_id.clone().unwrap();
        let store = app.store.as_mut().unwrap();
        let source = store.add_source("1920 Census", None).unwrap();
        let fact = store
            .add_fact_with_place_details(
                &person,
                "Occupation",
                Some("Carpenter"),
                Some("1920"),
                "Exact",
                Some("Leeds, England"),
                Some(&echelon::StructuredPlace {
                    locality: Some("Leeds".into()),
                    region: Some("Yorkshire".into()),
                    country: Some("England".into()),
                    latitude: Some(53.8),
                    longitude: Some(-1.55),
                }),
                Some("From the census"),
                "Supported",
                Some(&source.id),
                Some("page 12"),
            )
            .unwrap();
        store
            .add_source("Parish register", None)
            .map(|second| store.add_fact_citation(&fact.id, &second.id, Some("entry 4")))
            .unwrap()
            .unwrap();
        let target = dir.path().join("fact.ged");
        app.export_gedcom_file(&target).unwrap();
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(text.contains("1 FACT Carpenter"), "{text}");
        assert!(text.contains("3 _LOCALITY Leeds"), "{text}");

        let tree = echelon::gedcom::parse(&text).unwrap();
        let reimported = dir.path().join("fact-reimport.ech");
        let mut app2 = EchelonApp::open(&reimported);
        app2.store.as_mut().unwrap().import_gedcom(&tree).unwrap();
        let people = app2.store.as_ref().unwrap().load_people().unwrap();
        let reimported_person = people.iter().find(|p| p.name == "Carpenter").unwrap();
        let facts = app2
            .store
            .as_ref()
            .unwrap()
            .load_facts(&reimported_person.id)
            .unwrap();
        assert_eq!(facts.len(), 1);
        let fact = &facts[0];
        assert_eq!(fact.kind, "Occupation");
        assert_eq!(fact.value.as_deref(), Some("Carpenter"));
        assert_eq!(fact.place.as_deref(), Some("Leeds, England"));
        assert_eq!(fact.status, "Supported");
        let place = fact.structured_place.as_ref().unwrap();
        assert_eq!(place.locality.as_deref(), Some("Leeds"));
        assert_eq!(place.latitude, Some(53.8));
        assert_eq!(fact.citations.len(), 2);
    }

    #[test]
    fn gedcom_export_and_import_round_trip_a_persons_notes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.ech");
        let mut app = EchelonApp::open(&path);
        app.export_exclude_undated_deaths = false;
        app.export_include_private_notes = true;
        app.new_name = "Pat".into();
        app.save_person();
        let person_id = app.selected_id.clone().unwrap();
        app.store
            .as_mut()
            .unwrap()
            .update_notes(&person_id, Some("Grew up on the family farm."))
            .unwrap();
        app.people = app.store.as_ref().unwrap().load_people().unwrap();
        let target = dir.path().join("notes.ged");
        app.export_gedcom_file(&target).unwrap();
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(
            text.contains("1 NOTE Grew up on the family farm."),
            "{text}"
        );

        let tree = echelon::gedcom::parse(&text).unwrap();
        let reimported = dir.path().join("notes-reimport.ech");
        let mut app2 = EchelonApp::open(&reimported);
        app2.store.as_mut().unwrap().import_gedcom(&tree).unwrap();
        let people = app2.store.as_ref().unwrap().load_people().unwrap();
        let reimported_person = people.iter().find(|p| p.name == "Pat").unwrap();
        assert_eq!(
            reimported_person.notes.as_deref(),
            Some("Grew up on the family farm.")
        );
    }

    #[test]
    fn gedcom_export_and_import_round_trip_a_non_marriage_partnership_type() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("civil-union.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Alex".into();
        app.save_person();
        let a = app.selected_id.clone().unwrap();
        app.new_name = "Blair".into();
        app.save_person();
        let b = app.selected_id.clone().unwrap();
        let marriage = app
            .store
            .as_mut()
            .unwrap()
            .link_spouses_with_type(&a, &b, None, None, "Civil union")
            .unwrap();
        app.marriages.push(marriage.clone());
        let target = dir.path().join("civil-union.ged");
        app.export_gedcom_file(&target).unwrap();
        assert!(target.exists());
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(text.contains("2 TYPE Civil union"), "{text}");

        let tree = echelon::gedcom::parse(&text).unwrap();
        let reimported = dir.path().join("civil-union-reimport.ech");
        let mut app2 = EchelonApp::open(&reimported);
        app2.store.as_mut().unwrap().import_gedcom(&tree).unwrap();
        let marriages = app2.store.as_ref().unwrap().load_marriages().unwrap();
        assert_eq!(marriages.len(), 1);
        assert_eq!(
            marriages[0].partnership_type.as_deref(),
            Some("Civil union")
        );

        // A plain marriage still exports and round-trips normally.
        app.store
            .as_mut()
            .unwrap()
            .set_partnership_type(&marriage.id, "Marriage")
            .unwrap();
        app.marriages[0].partnership_type = Some("Marriage".into());
        app.export_gedcom_file(&target).unwrap();
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(!text.contains("TYPE"), "{text}");
    }

    #[test]
    fn gedcom_export_preserves_source_repository_links() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repo-link.ech");
        let mut app = EchelonApp::open(&path);
        let store = app.store.as_mut().unwrap();
        store.add_person("Repository test person", None).unwrap();
        let source = store.add_source("Parish register", None).unwrap();
        let repo = store
            .add_repository("County Archive", None, None, None, None)
            .unwrap();
        store
            .set_source_repository(&source.id, Some(&repo.id))
            .unwrap();
        app.people = store.load_people().unwrap();
        let target = dir.path().join("repo-link.ged");
        app.export_gedcom_file(&target).unwrap();
        let text = std::fs::read_to_string(&target).unwrap();
        let parsed = echelon::gedcom::parse(&text).unwrap();
        assert_eq!(parsed.repositories.len(), 1);
        assert_eq!(parsed.repositories[0].name, "County Archive");
        assert_eq!(
            parsed.sources[0].repository_xref.as_deref(),
            Some(repo.id.as_str())
        );
    }

    #[test]
    fn gedcom_export_preserves_media_references() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("media-export.ech");
        let mut app = EchelonApp::open(&path);
        let store = app.store.as_mut().unwrap();
        store.add_person("Media subject", None).unwrap();
        let media = store
            .add_media(
                "/tmp/photo.jpg",
                "Image",
                Some("Family photo"),
                None,
                None,
                None,
                None,
                &[],
            )
            .unwrap();
        app.people = app.store.as_ref().unwrap().load_people().unwrap();
        let target = dir.path().join("media-export.ged");
        app.export_gedcom_file(&target).unwrap();
        let parsed = echelon::gedcom::parse(&std::fs::read_to_string(&target).unwrap()).unwrap();
        assert_eq!(parsed.media.len(), 1);
        assert_eq!(parsed.media[0].xref, media.id);
        assert_eq!(parsed.media[0].caption.as_deref(), Some("Family photo"));

        app.store.as_mut().unwrap().delete_media(&media.id).unwrap();
        app.export_gedcom_file(&target).unwrap();
        assert!(target.exists());
    }

    #[test]
    fn gui_spouses_survive_reopen_export_and_only_unlink_after_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("couple.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Alex One".into();
        app.save_person();
        let a = app.selected_id.clone().unwrap();
        app.new_name = "Blair Two".into();
        app.save_person();
        let b = app.selected_id.clone().unwrap();
        app.marriage_date = "2000".into();
        app.marriage_place = "Phoenix".into();
        app.link_spouse(&a, &b);
        assert_eq!(app.marriages.len(), 1);
        assert!(app.links.is_empty());
        app.link_spouse(&b, &a);
        assert_eq!(app.marriages.len(), 1);
        let mut reopened = EchelonApp::open(&path);
        assert_eq!(reopened.marriages[0].person, a);
        assert_eq!(reopened.marriages[0].partner.as_deref(), Some(b.as_str()));
        assert_eq!(reopened.marriages[0].date.as_deref(), Some("2000"));
        let exported = dir.path().join("couple.ged");
        reopened.export_gedcom_file(&exported).unwrap();
        let parsed = echelon::gedcom::parse(&std::fs::read_to_string(&exported).unwrap()).unwrap();
        assert_eq!(parsed.marriages.len(), 1);
        reopened.confirm_marriage_unlink();
        assert_eq!(reopened.marriages.len(), 1);
        reopened.pending_marriage_unlink = Some(reopened.marriages[0].id.clone());
        reopened.confirm_marriage_unlink();
        assert!(reopened.marriages.is_empty());
        assert_eq!(reopened.people.len(), 2);
        assert!(EchelonApp::open(&path).marriages.is_empty());
        reopened.stage_gedcom_import(&exported);
        assert_eq!(
            reopened
                .pending_import_preview
                .as_ref()
                .unwrap()
                .duplicate_candidates
                .len(),
            2
        );
        let tree = reopened.pending_import_tree.take().unwrap();
        // Both people are flagged as duplicates of themselves and so are
        // deselected by default; select everyone, as "Select all" would, to
        // deliberately re-import them and recreate the marriage.
        for selected in reopened.import_selection.values_mut() {
            *selected = true;
        }
        reopened.import_gedcom_tree(&exported, &tree).unwrap();
        assert_eq!(reopened.marriages.len(), 1);
        reopened
            .switch_database(&dir.path().join("other.ech"), true)
            .unwrap();
        assert!(reopened.marriages.is_empty());
    }

    #[test]
    fn gui_import_defaults_to_skipping_duplicates_and_can_narrow_to_one_person() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("selective.ech"));
        app.new_name = "Existing Person".into();
        app.save_person();

        let ged_path = dir.path().join("incoming.ged");
        std::fs::write(
            &ged_path,
            "0 HEAD\n\
             0 @I1@ INDI\n1 NAME Existing /Person/\n\
             0 @I2@ INDI\n1 NAME New Solo Person\n\
             0 @I3@ INDI\n1 NAME Family Parent\n\
             0 @I4@ INDI\n1 NAME Family Child\n\
             0 @F1@ FAM\n1 HUSB @I3@\n1 CHIL @I4@\n\
             0 TRLR\n",
        )
        .unwrap();

        app.stage_gedcom_import(&ged_path);
        let preview = app.pending_import_preview.as_ref().unwrap();
        assert_eq!(preview.duplicate_candidates.len(), 1);
        // The duplicate defaults to unselected; everyone else defaults in.
        let tree = app.pending_import_tree.take().unwrap();
        let existing_xref = tree
            .people
            .iter()
            .find(|p| p.name == "Existing Person")
            .unwrap()
            .xref
            .clone();
        assert_eq!(app.import_selection.get(&existing_xref), Some(&false));
        let solo_xref = tree
            .people
            .iter()
            .find(|p| p.name == "New Solo Person")
            .unwrap()
            .xref
            .clone();
        assert_eq!(app.import_selection.get(&solo_xref), Some(&true));

        app.import_gedcom_tree(&ged_path, &tree).unwrap();
        assert_eq!(
            app.people
                .iter()
                .filter(|p| p.name == "Existing Person")
                .count(),
            1,
            "the duplicate should not have been re-imported"
        );
        assert!(app.people.iter().any(|p| p.name == "New Solo Person"));
        assert!(app.people.iter().any(|p| p.name == "Family Parent"));
        assert!(app.people.iter().any(|p| p.name == "Family Child"));

        // Narrowing to just one person (plus their family via the "+
        // family" shortcut's underlying helper) excludes everyone else.
        app.stage_gedcom_import(&ged_path);
        let tree = app.pending_import_tree.take().unwrap();
        for selected in app.import_selection.values_mut() {
            *selected = false;
        }
        let family_parent_xref = tree
            .people
            .iter()
            .find(|p| p.name == "Family Parent")
            .unwrap()
            .xref
            .clone();
        app.import_selection
            .insert(family_parent_xref.clone(), true);
        for xref in immediate_family_xrefs(&tree, &family_parent_xref) {
            app.import_selection.insert(xref, true);
        }
        let before = app.people.len();
        app.import_gedcom_tree(&ged_path, &tree).unwrap();
        // Family Parent and Family Child were already imported above, so
        // re-selecting just them adds two more (plain, duplicate-unaware)
        // rows; nobody else (the two untouched duplicates/solo person) is
        // added again.
        assert_eq!(app.people.len(), before + 2);
    }

    #[test]
    fn cached_search_refreshes_after_profile_family_alias_and_database_changes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("first.ech"));
        app.new_name = "Parent".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Child".into();
        app.save_person();
        let child = app.selected_id.clone().unwrap();
        app.query = "Parent".into();
        app.refresh_search();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 1);
        app.link_parent(&parent);
        assert!(app.search_cache.is_none());
        app.refresh_search();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 2);
        app.selected_id = Some(parent.clone());
        app.begin_edit();
        app.edit_name = "Renamed".into();
        app.save_edit();
        app.refresh_search();
        assert!(app.search_cache.as_ref().unwrap().1.is_empty());
        app.new_alias = "Parent".into();
        app.save_alias();
        app.refresh_search();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 2);
        app.remove_alias("Parent");
        app.refresh_search();
        assert!(app.search_cache.as_ref().unwrap().1.is_empty());
        app.query = "Renamed".into();
        app.refresh_search();
        app.pending_unlink = Some((parent.clone(), child));
        app.confirm_unlink();
        app.refresh_search();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 1);
        app.tree_cache = Some((
            parent.clone(),
            TreeDisplayMode::Hourglass,
            echelon::tree::layout(&app.links, &parent, 4, 4),
            std::collections::HashMap::new(),
        ));
        app.pending_delete = Some(parent);
        app.confirm_delete();
        assert!(app.tree_cache.is_none());
        app.refresh_search();
        assert!(app.search_cache.as_ref().unwrap().1.is_empty());
        app.query.clear();
        app.refresh_search();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 1);
        app.switch_database(&dir.path().join("second.ech"), true)
            .unwrap();
        app.refresh_search();
        assert!(app.search_cache.as_ref().unwrap().1.is_empty());
    }

    #[test]
    #[ignore = "manual release performance measurement"]
    fn benchmark_repeated_search_frames() {
        use std::{hint::black_box, time::Instant};
        let dir = tempfile::tempdir().unwrap();
        let mut app = EchelonApp::open(&dir.path().join("bench.ech"));
        app.people = (0..10_000)
            .map(|i| Person {
                id: format!("I{i}"),
                name: format!("Person {i} Benchmark"),
                aliases: vec![format!("Alias {i}")],
                sex: Some("Male".into()),
                birth_date: Some("1900".into()),
                birth_place: Some("Phoenix Arizona".into()),
                death_date: None,
                death_place: None,
                favorite: false,
                notes: None,
                research_items: Vec::new(),
                fact_texts: Vec::new(),
            })
            .collect();
        app.links = (1..10_000)
            .map(|i| (format!("I{}", (i - 1) / 2), format!("I{i}")))
            .collect();
        app.query = "Benchmark 1900".into();
        let start = Instant::now();
        for _ in 0..100 {
            black_box(search_with_family(
                black_box(&app.people),
                &app.links,
                &app.query,
            ));
        }
        let uncached = start.elapsed();
        let start = Instant::now();
        app.refresh_search();
        let first = start.elapsed();
        let start = Instant::now();
        for _ in 0..100 {
            app.refresh_search();
            black_box(&app.search_cache);
        }
        let cached = start.elapsed();
        assert_eq!(app.search_cache.as_ref().unwrap().1.len(), 10_000);
        eprintln!(
            "10,000 people / 9,999 links: 100 uncached searches {uncached:?}; first cached search {first:?}; 100 unchanged refreshes {cached:?}"
        );
    }

    #[test]
    fn theme_choice_survives_restart_setting() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("theme.txt");
        // Missing file falls back to the default theme.
        assert_eq!(load_theme(&path), Palette::default_theme().name);
        save_theme(&path, "Midnight").unwrap();
        assert_eq!(load_theme(&path), "Midnight");
        // An unknown/removed theme name falls back to the default.
        save_theme(&path, "Bogus").unwrap();
        assert_eq!(load_theme(&path), Palette::default_theme().name);
    }

    #[test]
    fn themes_are_varied_and_resolvable_by_name() {
        let themes = Palette::all();
        assert!(themes.len() >= 6);
        // Names are unique.
        for (i, a) in themes.iter().enumerate() {
            for b in &themes[i + 1..] {
                assert_ne!(a.name, b.name);
            }
        }
        // Both light and dark themes exist.
        assert!(themes.iter().any(|p| p.dark));
        assert!(themes.iter().any(|p| !p.dark));
        // by_name resolves a known theme and falls back for an unknown one.
        assert_eq!(Palette::by_name("Slate").name, "Slate");
        assert!(Palette::by_name("Slate").dark);
        assert_eq!(
            Palette::by_name("does-not-exist").name,
            Palette::default_theme().name
        );
    }

    #[test]
    fn gui_delete_person_removes_from_model_and_links() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Parent".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Child".into();
        app.save_person();
        let child = app.selected_id.clone().unwrap();
        app.link_parent(&parent);
        // Delete the child via the confirmed-delete path.
        app.pending_delete = Some(child.clone());
        app.confirm_delete();
        assert!(app.people.iter().all(|p| p.id != child));
        assert!(app.links.is_empty());
        assert_eq!(app.selected_id, None);
        // Survives reopen: only the parent remains, with no dangling links.
        let reopened = EchelonApp::open(&path);
        assert_eq!(reopened.people.len(), 1);
        assert_eq!(reopened.people[0].id, parent);
        assert!(reopened.links.is_empty());
    }

    #[test]
    fn gui_add_person_records_sex_at_creation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Ada".into();
        app.new_sex = "Female".into();
        app.save_person();
        assert_eq!(app.people[0].sex.as_deref(), Some("Female"));
        // The add form resets after saving.
        assert!(app.new_sex.is_empty());
        let reopened = EchelonApp::open(&path);
        assert_eq!(reopened.people[0].sex.as_deref(), Some("Female"));
    }

    #[test]
    fn gui_family_cache_tracks_links_without_db_queries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Parent".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Child".into();
        app.save_person();
        let child = app.selected_id.clone().unwrap();
        app.link_parent(&parent);
        // Family panel reads these cache helpers, not the database.
        assert_eq!(app.cached_children(&parent), vec![child.clone()]);
        assert_eq!(app.cached_parents(&child), vec![parent.clone()]);
        // Unlinking keeps the cache in sync.
        app.pending_unlink = Some((parent.clone(), child.clone()));
        app.confirm_unlink();
        assert!(app.cached_children(&parent).is_empty());
        assert!(app.cached_parents(&child).is_empty());
    }

    #[test]
    fn last_database_choice_survives_restart_setting() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("last-database.txt");
        let chosen = dir.path().join("family.db");
        save_last_database(&settings, &chosen).unwrap();
        assert_eq!(load_last_database(&settings).unwrap(), Some(chosen));
    }

    #[test]
    fn switch_database_keeps_trees_separate_and_failed_switch_keeps_current() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("first.db");
        let second = dir.path().join("second.db");
        let mut app = EchelonApp::open(&first);
        app.new_name = "Ada".into();
        app.save_person();
        assert!(
            app.switch_database(&dir.path().join("missing.db"), false)
                .is_err()
        );
        assert_eq!(app.people[0].name, "Ada");
        app.switch_database(&second, true).unwrap();
        assert!(app.people.is_empty());
        app.new_name = "Byron".into();
        app.save_person();
        app.switch_database(&first, false).unwrap();
        assert_eq!(app.people.len(), 1);
        assert_eq!(app.people[0].name, "Ada");
        assert_eq!(EchelonApp::open(&second).people[0].name, "Byron");
    }

    #[test]
    fn gui_search_uses_saved_family_links_after_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Robert".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Riley".into();
        app.save_person();
        app.link_parent(&parent);
        let reopened = EchelonApp::open(&path);
        let results = search_with_family(&reopened.people, &reopened.links, "riley robert");
        assert!(
            results
                .iter()
                .any(|r| r.person.name == "Riley" && r.reason.contains("parent"))
        );
    }

    #[test]
    fn gui_alias_is_searchable_after_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "José Muñoz".into();
        app.save_person();
        app.new_alias = "Pepe".into();
        app.save_alias();
        let reopened = EchelonApp::open(&path);
        assert_eq!(
            search_with_family(&reopened.people, &[], "pepe")[0].reason,
            "alias"
        );
        assert_eq!(reopened.people[0].aliases, vec!["Pepe"]);
    }

    #[test]
    fn gui_edit_updates_saved_profile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Ada".into();
        app.save_person();
        app.begin_edit();
        app.edit_name = "Ada Lovelace".into();
        app.edit_sex = "Female".into();
        app.edit_place = "London".into();
        app.edit_birth_date = "10 DEC 1815".into();
        app.edit_death_date = "27 NOV 1852".into();
        app.edit_death_place = "Marylebone".into();
        app.save_edit();
        let reopened = EchelonApp::open(&path);
        assert_eq!(reopened.people[0].name, "Ada Lovelace");
        assert_eq!(reopened.people[0].sex.as_deref(), Some("Female"));
        assert_eq!(reopened.people[0].birth_place.as_deref(), Some("London"));
        assert_eq!(
            reopened.people[0].birth_date.as_deref(),
            Some("10 DEC 1815")
        );
        assert_eq!(
            reopened.people[0].death_date.as_deref(),
            Some("27 NOV 1852")
        );
        assert_eq!(
            reopened.people[0].death_place.as_deref(),
            Some("Marylebone")
        );
    }

    #[test]
    fn gui_unlink_requires_explicit_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Parent".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Child".into();
        app.save_person();
        app.link_parent(&parent);
        app.pending_unlink = Some((parent.clone(), "I2".into()));
        assert_eq!(
            app.store.as_ref().unwrap().parents_of("I2").unwrap(),
            vec![parent]
        );
        app.confirm_unlink();
        assert!(
            EchelonApp::open(&path)
                .store
                .unwrap()
                .parents_of("I2")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn gui_parent_link_survives_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Ada".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Byron".into();
        app.save_person();
        app.link_parent(&parent);
        let reopened = EchelonApp::open(&path);
        assert_eq!(
            reopened.store.unwrap().parents_of("I2").unwrap(),
            vec![parent]
        );
    }

    #[test]
    fn gui_add_person_persists_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tree.ech");
        let mut app = EchelonApp::open(&path);
        app.new_name = "Ada Lovelace".into();
        app.save_person();
        assert_eq!(app.people.len(), 1);
        let reopened = EchelonApp::open(&path);
        assert_eq!(reopened.people[0].name, "Ada Lovelace");
    }

    #[test]
    fn rasterize_svg_to_png_writes_a_nonempty_png_with_rendered_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("chart.png");
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\" viewBox=\"0 0 200 100\"><rect width=\"100%\" height=\"100%\" fill=\"#204060\"/><text x=\"10\" y=\"50\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#ffffff\">Ada Lovelace</text></svg>";
        rasterize_svg_to_png(svg, 200.0, 100.0, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.is_empty());
        let pixmap = tiny_skia::Pixmap::decode_png(&bytes).expect("valid PNG");
        // Twice the logical size.
        assert_eq!(pixmap.width(), 400);
        assert_eq!(pixmap.height(), 200);
        // If text failed to render (missing font, parse error swallowed,
        // etc.) the whole image would be a uniform fill color. A light-ish
        // pixel proves the white text actually drew over the dark background.
        let has_light_pixel = pixmap
            .pixels()
            .iter()
            .any(|p| p.red() > 200 && p.green() > 200 && p.blue() > 200);
        assert!(has_light_pixel, "expected rendered text, got a blank fill");
    }
}
