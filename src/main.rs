use echelon::{
    Person, search_with_family,
    storage::{Store, default_database_path},
};
use eframe::egui;
use std::path::Path;

struct EchelonApp {
    store: Option<Store>,
    people: Vec<Person>,
    links: Vec<(String, String)>,
    marriages: Vec<echelon::Event>,
    spouse_form_for: Option<String>,
    spouse_suggestions: Vec<(String, usize)>,
    selected_spouse: Option<String>,
    spouse_query: PersonPickerState,
    marriage_date: String,
    marriage_place: String,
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
    theme_path: Option<std::path::PathBuf>,
    theme_name: String,
    picker_open: bool,
    picker_dir: std::path::PathBuf,
    picker_new_name: String,
    pending_switch: Option<(std::path::PathBuf, bool)>,
    pending_import: Option<std::path::PathBuf>,
    export_name: String,
    picker_tab: PickerTab,
    show_tree: bool,
    adding_person: bool,
    search_cache: Option<(String, Vec<(usize, Option<String>)>)>,
    tree_cache: Option<(String, echelon::tree::Layout)>,
    tree_labels: std::collections::HashMap<String, (String, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickerTab {
    Open,
    New,
    Import,
    Export,
}

impl PickerTab {
    const ALL: [(PickerTab, &'static str); 4] = [
        (PickerTab::Open, "Open"),
        (PickerTab::New, "New"),
        (PickerTab::Import, "Import GEDCOM"),
        (PickerTab::Export, "Export GEDCOM"),
    ];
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
            spouse_form_for: None,
            spouse_suggestions: Vec::new(),
            selected_spouse: None,
            spouse_query: PersonPickerState::default(),
            marriage_date: String::new(),
            marriage_place: String::new(),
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
            theme_path: None,
            theme_name: Palette::default_theme().name.to_string(),
            picker_open: false,
            picker_dir: path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf(),
            picker_new_name: String::new(),
            pending_switch: None,
            pending_import: None,
            export_name: "echelon-export.ged".to_owned(),
            picker_tab: PickerTab::Open,
            show_tree: false,
            adding_person: false,
            search_cache: None,
            tree_cache: None,
            tree_labels: std::collections::HashMap::new(),
        }
    }

    // Called on every data-changing path, including imports and database switches.
    fn invalidate_views(&mut self) {
        self.spouse_form_for = None;
        self.parent_query.matches = None;
        self.spouse_query.matches = None;
        self.search_cache = None;
        self.tree_cache = None;
        self.tree_labels.clear();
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
        match store.add_person(&self.new_name, Some(&self.new_place)) {
            Ok(mut person) => {
                let mut note = "Saved to disk.";
                if !self.new_sex.trim().is_empty() {
                    match store.update_profile(
                        &person.id,
                        &self.new_name,
                        Some(&self.new_sex),
                        Some(&self.new_place),
                        None,
                        None,
                        None,
                    ) {
                        Ok(updated) => person = updated,
                        Err(_) => note = "Saved, but sex could not be recorded.",
                    }
                }
                self.selected_id = Some(person.id.clone());
                self.new_alias.clear();
                self.people.push(person);
                self.adding_person = false;
                self.new_name.clear();
                self.new_place.clear();
                self.new_sex.clear();
                self.notice = note.into();
            }
            Err(error) => self.notice = format!("Not saved: {error}"),
        }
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
        match store.add_parent(parent_id, child_id) {
            Ok(()) => {
                self.links.push((parent_id.to_owned(), child_id.to_owned()));
                self.selected_parent = None;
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
        self.links = links;
        self.query.clear();
        self.selected_id = None;
        self.selected_parent = None;
        self.editing_id = None;
        self.pending_unlink = None;
        self.pending_delete = None;
        self.new_name.clear();
        self.new_place.clear();
        self.new_sex.clear();
        self.new_alias.clear();
        self.notice = format!("Opened database: {} people.", self.people.len());
        Ok(())
    }

    /// Read a GEDCOM file and import its people/links into the current database,
    /// then refresh the in-memory people and link cache. Additive: existing
    /// records are untouched.
    fn import_gedcom_file(&mut self, path: &Path) -> Result<(), String> {
        self.invalidate_views();
        let Some(store) = self.store.as_mut() else {
            return Err("No database is open to import into.".into());
        };
        let text =
            std::fs::read_to_string(path).map_err(|error| format!("Cannot read file: {error}"))?;
        let tree = echelon::gedcom::parse(&text)
            .map_err(|error| format!("Not a usable GEDCOM: {error}"))?;
        let count = store
            .import_gedcom(&tree)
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
        self.notice = format!(
            "Imported {count} people from {}. Database now holds {} people.",
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            self.people.len()
        );
        Ok(())
    }

    /// Write the current in-memory people and links out as a GEDCOM file.
    fn export_gedcom_file(&mut self, path: &Path) -> Result<(), String> {
        let text =
            echelon::gedcom::write_with_marriages(&self.people, &self.links, &self.marriages);
        std::fs::write(path, text).map_err(|error| format!("Cannot write file: {error}"))?;
        self.notice = format!(
            "Exported {} people to {}.",
            self.people.len(),
            path.display()
        );
        Ok(())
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
        if self.tree_cache.as_ref().is_none_or(|(id, _)| id != &focus) {
            self.tree_cache = Some((
                focus.clone(),
                echelon::tree::layout(&self.links, &focus, 4, 4),
            ));
        }
        if self.tree_labels.is_empty() {
            self.tree_labels = self
                .people
                .iter()
                .map(|p| (p.id.clone(), (p.name.clone(), short_years(p))))
                .collect();
        }
        let lay = &self.tree_cache.as_ref().unwrap().1;
        let info = &self.tree_labels;
        if lay.nodes.is_empty() {
            ui.label("Nothing to show.");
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
                        let stroke = egui::Stroke::new(1.5, pal.hairline);
                        painter.line_segment([from, egui::pos2(mid_x, from.y)], stroke);
                        painter.line_segment(
                            [egui::pos2(mid_x, from.y), egui::pos2(mid_x, to.y)],
                            stroke,
                        );
                        painter.line_segment([egui::pos2(mid_x, to.y), to], stroke);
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
                        egui::Stroke::new(1.0, pal.hairline),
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
        match store.link_spouses(
            person,
            spouse,
            Some(&self.marriage_date),
            Some(&self.marriage_place),
        ) {
            Ok(marriage) => {
                self.marriages.push(marriage);
                self.spouse_form_for = None;
                self.selected_spouse = None;
                self.marriage_date.clear();
                self.marriage_place.clear();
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
        match store.delete_event(&id) {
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
        self.pending_marriage_unlink = None;
    }

    fn draw_spouses(&mut self, ui: &mut egui::Ui, pal: Palette, person: &Person) {
        self.prepare_spouse_form(&person.id);
        let mut navigate = None;
        let mut link = None;
        let mut unlink = false;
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
                ui.horizontal_wrapped(|ui| {
                    if ui.link(egui::RichText::new(&spouse.name).size(18.0)).clicked() { navigate = Some(spouse.id.clone()); }
                    ui.label("Spouse");
                    if let Some(date) = &marriage.date { ui.label(date); }
                    if let Some(place) = &marriage.place { ui.label(place); }
                    if ui.small_button("Unlink…").clicked() { self.pending_marriage_unlink = Some(marriage.id.clone()); }
                });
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
        if let Some(id) = navigate {
            self.selected_id = Some(id);
            self.new_alias.clear();
            self.selected_parent = None;
            self.editing_id = None;
            self.pending_unlink = None;
            self.pending_delete = None;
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
        card_frame(pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("PERSON PROFILE")
                    .small()
                    .color(pal.accent_deep),
            );
            ui.add_space(12.0);
            ui.label(egui::RichText::new(&person.name).size(34.0).strong());
            ui.label(
                egui::RichText::new("Personal details and family relationships")
                    .size(18.0)
                    .color(pal.muted),
            );
            ui.add_space(12.0);
            ui.separator();
            ui.label(
                egui::RichText::new("Family")
                    .strong()
                    .color(pal.accent_deep),
            );
        });
        ui.add_space(14.0);
        self.draw_spouses(ui, pal, &person);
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
                        self.show_tree = true;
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
                let stroke = egui::Stroke::new(2.0, pal.hairline);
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
                egui::Stroke::new(2.0, pal.accent_deep),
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
        ui.columns(2, |columns| {
            card_frame(pal).show(&mut columns[0], |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(105.0);
                ui.heading("Life events");
                ui.add_space(10.0);
                for (label, date, place) in [
                    ("Birth", &person.birth_date, &person.birth_place),
                    ("Death", &person.death_date, &person.death_place),
                ] {
                    ui.label(format!(
                        "{label}: {}",
                        [date.as_deref(), place.as_deref()]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(" · ")
                    ));
                }
            });
            card_frame(pal).show(&mut columns[1], |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(105.0);
                ui.heading("Research");
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Sources and evidence").color(pal.muted));
                ui.small("Source editing is not yet available.");
            });
        });
        if let Some(id) = navigate {
            self.selected_id = Some(id);
            self.editing_id = None;
            self.new_alias.clear();
            self.selected_parent = None;
            self.pending_unlink = None;
            self.pending_delete = None;
        }
    }

    fn draw_database_picker(&mut self, root: &mut egui::Ui) {
        let mut confirmed = false;
        let mut import_confirmed = false;
        let mut export_requested = false;
        let pal = Palette::by_name(&self.theme_name);
        egui::CentralPanel::default().show_inside(root, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.horizontal(|ui| {
                    ui.heading("Choose an Echelon database");
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.button("Back").clicked() {
                                self.picker_open = false;
                            }
                        },
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    for (tab, label) in PickerTab::ALL {
                        if ui.selectable_label(self.picker_tab == tab, label).clicked() {
                            self.picker_tab = tab;
                        }
                    }
                });
                ui.separator();

                if let Some(path) = self.pending_import.clone() {
                    ui.strong("Import this GEDCOM into the current database:");
                    ui.label(
                        egui::RichText::new(path.display().to_string())
                            .monospace()
                            .color(pal.muted),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Confirm import").clicked() {
                            import_confirmed = true;
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_import = None;
                        }
                    });
                    ui.separator();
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
                        egui::RichText::new("Unsaved text in the current form will be discarded.")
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
                    ui.separator();
                }

                match self.picker_tab {
                    PickerTab::Open => {
                        ui.label(
                            egui::RichText::new("Pick a database to open, or a folder to browse.")
                                .color(pal.muted),
                        );
                        if let Some(path) = file_browser(
                            ui,
                            pal,
                            &mut self.picker_dir,
                            |p| {
                                p.extension().is_some_and(|x| {
                                    x == "ech" || x == "db" || x == "sqlite"
                                })
                            },
                            "No databases or folders here.",
                        ) {
                            self.pending_switch = Some((path, false));
                        }
                    }
                    PickerTab::New => {
                        ui.label(
                            egui::RichText::new("Browse to a folder, then name the new database.")
                                .color(pal.muted),
                        );
                        file_browser(ui, pal, &mut self.picker_dir, |_| false, "No subfolders here.");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.picker_new_name)
                                    .hint_text("family.ech")
                                    .desired_width(260.0),
                            );
                            if ui.button("Create").clicked() {
                                let name = Path::new(&self.picker_new_name);
                                if name.components().count() == 1
                                    && name.file_name().is_some()
                                    && name.extension().is_some_and(|ext| ext == "ech")
                                {
                                    self.pending_switch =
                                        Some((self.picker_dir.join(name), true));
                                } else {
                                    self.notice =
                                        "Use a filename ending in .ech (no folder separators)."
                                            .into();
                                }
                            }
                        });
                    }
                    PickerTab::Import => {
                        ui.label(egui::RichText::new(
                            "Add people from a GEDCOM file into the CURRENT database. Nothing existing is deleted.",
                        ).color(pal.muted));
                        if let Some(path) = file_browser(
                            ui,
                            pal,
                            &mut self.picker_dir,
                            |p| {
                                p.extension().is_some_and(|x| {
                                    let x = x.to_ascii_lowercase();
                                    x == "ged" || x == "gedcom"
                                })
                            },
                            "No GEDCOM files or folders here.",
                        ) {
                            self.pending_import = Some(path);
                        }
                    }
                    PickerTab::Export => {
                        ui.label(
                            egui::RichText::new(
                                "Browse to a folder, then name the GEDCOM file to write.",
                            )
                            .color(pal.muted),
                        );
                        file_browser(ui, pal, &mut self.picker_dir, |_| false, "No subfolders here.");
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
                }
            });
        if !self.picker_open {
            self.pending_switch = None;
            self.pending_import = None;
        }
        if import_confirmed && let Some(path) = self.pending_import.take() {
            match self.import_gedcom_file(&path) {
                Ok(()) => self.picker_open = false,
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
                    Ok(()) => self.picker_open = false,
                    Err(error) => self.notice = error,
                }
            }
        }
        if confirmed {
            if let Some((path, create)) = self.pending_switch.clone() {
                match self.switch_database(&path, create) {
                    Ok(()) => {
                        if let Some(settings) = &self.settings_path {
                            if let Err(error) =
                                save_last_database(settings, Path::new(&self.database_path))
                            {
                                self.notice = format!(
                                    "Database opened, but choice won't persist after restart: {error}"
                                );
                            }
                        }
                        self.pending_switch = None;
                        self.picker_open = false;
                    }
                    Err(error) => self.notice = error,
                }
            }
        }
    }
}

/// Themed in-app file browser: a quick-access shelf (Home/Desktop/Downloads/
/// Documents) plus a clickable breadcrumb and a folder-first list. Navigates
/// `dir` in place; returns a file the user picked (`accept` filters files).
fn file_browser(
    ui: &mut egui::Ui,
    pal: Palette,
    dir: &mut std::path::PathBuf,
    accept: impl Fn(&Path) -> bool,
    empty_msg: &str,
) -> Option<std::path::PathBuf> {
    let mut picked = None;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(130.0);
            // shortcut: hardcoded English XDG dir names; upgrade to
            // xdg-user-dirs parsing if localized folder names are needed.
            if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
                for (label, path) in [
                    ("Home", home.clone()),
                    ("Desktop", home.join("Desktop")),
                    ("Downloads", home.join("Downloads")),
                    ("Documents", home.join("Documents")),
                ] {
                    if path.is_dir() && ui.selectable_label(*dir == path, label).clicked() {
                        *dir = path;
                    }
                }
            }
        });
        ui.separator();
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                let mut acc = std::path::PathBuf::new();
                let crumbs: Vec<(String, std::path::PathBuf)> = dir
                    .components()
                    .map(|comp| {
                        acc.push(comp);
                        let label = match comp {
                            std::path::Component::RootDir => "/".to_string(),
                            other => other.as_os_str().to_string_lossy().into_owned(),
                        };
                        (label, acc.clone())
                    })
                    .collect();
                for (i, (label, target)) in crumbs.iter().enumerate() {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(label).color(pal.accent_deep))
                                .frame(false),
                        )
                        .clicked()
                    {
                        *dir = target.clone();
                    }
                    if i + 1 < crumbs.len() {
                        ui.label(egui::RichText::new("/").color(pal.muted));
                    }
                }
            });
            card_frame(pal).show(ui, |ui| {
                let height = ui.available_height().max(160.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| match std::fs::read_dir(&*dir) {
                        Ok(entries) => {
                            let mut items: Vec<_> = entries
                                .filter_map(Result::ok)
                                .filter(|e| e.path().is_dir() || accept(&e.path()))
                                .take(500)
                                .collect();
                            items.sort_by_key(|e| (!e.path().is_dir(), e.file_name()));
                            if items.is_empty() {
                                ui.label(egui::RichText::new(empty_msg).italics().color(pal.muted));
                            }
                            for entry in items {
                                let path = entry.path();
                                let name = entry.file_name().to_string_lossy().into_owned();
                                let is_dir = path.is_dir();
                                let text = if is_dir {
                                    egui::RichText::new(format!("{name}/")).color(pal.muted)
                                } else {
                                    egui::RichText::new(name).color(pal.ink)
                                };
                                if ui.selectable_label(false, text).clicked() {
                                    if is_dir {
                                        *dir = path;
                                    } else {
                                        picked = Some(path);
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            ui.colored_label(
                                pal.accent_deep,
                                format!("Cannot read folder: {error}"),
                            );
                        }
                    });
            });
        });
    });
    picked
}

impl eframe::App for EchelonApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(Palette::by_name(&self.theme_name).parchment).to_array()
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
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
        if self.picker_open {
            self.draw_database_picker(root);
            return;
        }
        let mut theme_changed = false;
        let db_label = Path::new(&self.database_path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.database_path.clone());
        let db_dir = Path::new(&self.database_path)
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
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
                    ui.label(egui::RichText::new("/ Family Tree / Person").color(pal.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(format!("Database: {db_label}"))
                            .on_hover_text(&self.database_path)
                            .clicked()
                        {
                            self.picker_open = true;
                            self.picker_dir = db_dir.clone();
                        }
                        ui.separator();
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
                            self.show_tree = false;
                        }
                    });
                });
                ui.add_space(12.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Find anyone…")
                        .desired_width(f32::INFINITY)
                        .min_size(egui::vec2(0.0, 40.0)),
                );
                ui.add_space(8.0);
                if self.people.is_empty() {
                    ui.label("No people yet. Add your first person on the right.");
                } else {
                    self.refresh_search();
                    let rows = &self.search_cache.as_ref().unwrap().1;
                    if rows.is_empty() {
                        ui.label("No matches. Try a different spelling or place.");
                    }
                    let row_height = 82.0;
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
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), 58.0],
                                            egui::Button::selectable(
                                                self.selected_id.as_deref() == Some(&person.id),
                                                text,
                                            )
                                            .right_text(""),
                                        )
                                        .clicked()
                                    {
                                        self.selected_id = Some(person.id.clone());
                                        self.new_alias.clear();
                                        self.selected_parent = None;
                                        self.editing_id = None;
                                        self.pending_unlink = None;
                                        self.pending_delete = None;
                                    }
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
                }
            });

        if !self.notice.is_empty() {
            egui::Panel::bottom("status")
                .frame(egui::Frame::new().fill(pal.parchment).inner_margin(10))
                .show_inside(root, |ui| {
                    ui.label(egui::RichText::new(&self.notice).color(pal.accent_deep));
                });
        }

        let mut link_request = None;
        let mut edit_action = None;
        let mut unlink_action = None;
        let mut delete_action = None;
        let mut save_alias_requested = false;
        let mut remove_alias_requested = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.parchment).inner_margin(egui::Margin::symmetric(14, 10)))
            .show_inside(root, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.show_tree, false, "Profile");
                ui.selectable_value(&mut self.show_tree, true, "Tree view");
            });
            ui.separator();
            if self.show_tree {
                self.draw_tree_view(ui, pal);
            } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
            if self.adding_person || self.people.is_empty() {
            card_frame(pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.heading("Add a person");
                ui.label(
                    egui::RichText::new("New people are saved to the current database.")
                        .color(pal.muted),
                );
                ui.add_space(16.0);
                ui.label("Name");
                ui.add_sized(
                    [360.0, 28.0],
                    egui::TextEdit::singleline(&mut self.new_name).hint_text("e.g. Ada Lovelace"),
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
                        ui.selectable_value(&mut self.new_sex, String::new(), "Not recorded");
                        ui.selectable_value(&mut self.new_sex, "Male".into(), "Male");
                        ui.selectable_value(&mut self.new_sex, "Female".into(), "Female");
                    });
                ui.add_space(12.0);
                if ui
                    .add_enabled(self.store.is_some(), egui::Button::new("Add person"))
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
            if let Some(person) = self
                .people
                .iter()
                .find(|p| Some(p.id.as_str()) == self.selected_id.as_deref())
            {
                let parent_ids = self.cached_parents(&person.id);
                let child_ids = self.cached_children(&person.id);
                ui.add_space(16.0);
                card_frame(pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.heading("Profile details & family tools");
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
                        if ui.button("Save changes").clicked() { edit_action = Some("save"); }
                        if ui.button("Cancel").clicked() { edit_action = Some("cancel"); }
                    });
                } else {
                    ui.label(format!("Sex: {}", person.sex.as_deref().unwrap_or("Not recorded")));
                    ui.label(format!("Birth: {} · {}", person.birth_date.as_deref().unwrap_or("Date not recorded"), person.birth_place.as_deref().unwrap_or("Place not recorded")));
                    ui.label(format!("Death: {} · {}", person.death_date.as_deref().unwrap_or("Date not recorded"), person.death_place.as_deref().unwrap_or("Place not recorded")));
                    ui.horizontal(|ui| {
                        if ui.button("Edit person").clicked() {
                            edit_action = Some("begin");
                        }
                        if ui.button("Delete person…").clicked() {
                            self.pending_delete = Some(person.id.clone());
                        }
                    });
                    if self.pending_delete.as_deref() == Some(person.id.as_str()) {
                        ui.add_space(6.0);
                        ui.colored_label(
                            pal.accent_deep,
                            format!(
                                "Delete {} and all their family links? This cannot be undone.",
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
                    ui.add(egui::TextEdit::singleline(&mut self.new_alias).hint_text("Nickname or alternate spelling"));
                    if ui.button("Add name").clicked() { save_alias_requested = true; }
                });
                if self.store.is_some() {
                    ui.add_space(16.0);
                    ui.heading("Family");
                    for (title, ids) in [("Parents", parent_ids), ("Children", child_ids)] {
                        ui.label(title);
                        if ids.is_empty() {
                            ui.small("None linked yet");
                        } else {
                            for id in ids {
                                if let Some(relative) = self.people.iter().find(|p| p.id == id) {
                                    ui.horizontal(|ui| {
                                        if ui.link(format!("{} · {}", relative.name, id)).clicked() {
                                            self.selected_id = Some(id.clone());
                                            self.new_alias.clear();
                                            self.selected_parent = None;
                                            self.editing_id = None;
                                            self.pending_unlink = None;
                                            self.pending_delete = None;
                                        }
                                        if ui.small_button("Unlink…").clicked() {
                                            self.pending_unlink = Some(if title == "Parents" {
                                                (id.clone(), person.id.clone())
                                            } else {
                                                (person.id.clone(), id.clone())
                                            });
                                        }
                                    });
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
                }
                });
            }
            });
            }
        });
        if save_alias_requested {
            self.save_alias();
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
        if let Some(confirm) = unlink_action {
            if confirm {
                self.confirm_unlink();
            } else {
                self.pending_unlink = None;
            }
        }
        if let Some(confirm) = delete_action {
            if confirm {
                self.confirm_delete();
            } else {
                self.pending_delete = None;
            }
        }
        if let Some(parent) = link_request {
            self.link_parent(&parent);
        }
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
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let kept: String = text.chars().take(max.saturating_sub(1)).collect();
        format!("{kept}…")
    }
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
    v.window_stroke = Stroke::new(1.0, pal.hairline);
    v.window_corner_radius = CornerRadius::same(10);
    v.selection.bg_fill = pal.accent_soft;
    v.selection.stroke = Stroke::new(1.0, pal.accent_deep);

    let r = CornerRadius::same(8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = pal.panel;
    w.noninteractive.weak_bg_fill = pal.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, pal.hairline);
    w.noninteractive.fg_stroke = Stroke::new(1.0, pal.ink);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = pal.accent_tint;
    w.inactive.weak_bg_fill = pal.accent_tint;
    w.inactive.bg_stroke = Stroke::new(1.0, pal.hairline);
    w.inactive.fg_stroke = Stroke::new(1.0, pal.ink);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = pal.accent_soft;
    w.hovered.weak_bg_fill = pal.accent_soft;
    w.hovered.bg_stroke = Stroke::new(1.2, pal.accent);
    w.hovered.fg_stroke = Stroke::new(1.5, pal.accent_deep);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 1.0;

    w.active.bg_fill = pal.accent;
    w.active.weak_bg_fill = pal.accent;
    w.active.bg_stroke = Stroke::new(1.0, pal.accent_deep);
    w.active.fg_stroke = Stroke::new(1.5, pal.on_accent);
    w.active.corner_radius = r;
    w.active.expansion = 1.0;

    w.open.bg_fill = pal.accent_tint;
    w.open.weak_bg_fill = pal.accent_tint;
    w.open.bg_stroke = Stroke::new(1.0, pal.accent);
    w.open.fg_stroke = Stroke::new(1.0, pal.ink);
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
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
}

fn person_id_num(id: &str) -> i64 {
    id.strip_prefix('I')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(i64::MAX)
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
            apply_theme(&cc.egui_ctx, Palette::by_name(&theme_name));
            let mut app = EchelonApp::open(&path);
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
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
        reopened.import_gedcom_file(&exported).unwrap();
        assert_eq!(reopened.marriages.len(), 1);
        reopened
            .switch_database(&dir.path().join("other.ech"), true)
            .unwrap();
        assert!(reopened.marriages.is_empty());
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
            echelon::tree::layout(&app.links, &parent, 4, 4),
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
                name: format!("Person {i} Huffaker"),
                aliases: vec![format!("Alias {i}")],
                sex: Some("Male".into()),
                birth_date: Some("1900".into()),
                birth_place: Some("Phoenix Arizona".into()),
                death_date: None,
                death_place: None,
            })
            .collect();
        app.links = (1..10_000)
            .map(|i| (format!("I{}", (i - 1) / 2), format!("I{i}")))
            .collect();
        app.query = "Huffaker 1900".into();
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
        app.new_name = "Rodney".into();
        app.save_person();
        app.link_parent(&parent);
        let reopened = EchelonApp::open(&path);
        let results = search_with_family(&reopened.people, &reopened.links, "rodney robert");
        assert!(
            results
                .iter()
                .any(|r| r.person.name == "Rodney" && r.reason.contains("parent"))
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
}
