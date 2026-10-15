use eframe::egui;
use genealogy_next::{
    Person, search_with_family,
    storage::{Store, default_database_path},
};
use std::path::Path;

struct OriginApp {
    store: Option<Store>,
    people: Vec<Person>,
    links: Vec<(String, String)>,
    query: String,
    new_name: String,
    new_place: String,
    new_sex: String,
    new_alias: String,
    selected_id: Option<String>,
    selected_parent: Option<String>,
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
}

impl OriginApp {
    fn open(path: &Path) -> Self {
        let (store, people, links, notice) = match Store::open(path).and_then(|store| {
            let people = store.load_people()?;
            let links = store.all_links()?;
            Ok((store, people, links))
        }) {
            Ok((store, people, links)) => (Some(store), people, links, String::new()),
            Err(error) => (
                None,
                Vec::new(),
                Vec::new(),
                format!("Database unavailable: {error}. Adding people is disabled."),
            ),
        };
        Self {
            store,
            people,
            links,
            notice,
            query: String::new(),
            new_name: String::new(),
            new_place: String::new(),
            new_sex: String::new(),
            new_alias: String::new(),
            selected_id: None,
            selected_parent: None,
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
        }
    }

    fn save_person(&mut self) {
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
                self.new_name.clear();
                self.new_place.clear();
                self.new_sex.clear();
                self.notice = note.into();
            }
            Err(error) => self.notice = format!("Not saved: {error}"),
        }
    }
    fn link_parent(&mut self, parent_id: &str) {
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
    fn draw_database_picker(&mut self, ctx: &egui::Context) {
        if !self.picker_open {
            return;
        }
        let mut open = true;
        let mut confirmed = false;
        egui::Window::new("Choose an Origin database")
            .open(&mut open)
            .default_size([620.0, 520.0])
            .show(ctx, |ui| {
                ui.label("Browse for an existing .db file, or create a new one in this folder.");
                ui.horizontal(|ui| {
                    if ui.button("Up").clicked() {
                        if let Some(parent) = self.picker_dir.parent() { self.picker_dir = parent.to_path_buf(); }
                    }
                    ui.monospace(self.picker_dir.display().to_string());
                });
                ui.separator();
                match std::fs::read_dir(&self.picker_dir) {
                    Ok(entries) => {
                        let mut items: Vec<_> = entries.filter_map(Result::ok)
                            .filter(|entry| entry.path().is_dir() || entry.path().extension().is_some_and(|ext| ext == "db" || ext == "sqlite"))
                            .take(250).collect();
                        items.sort_by_key(|entry| (!entry.path().is_dir(), entry.file_name()));
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for entry in items {
                                let path = entry.path();
                                let name = entry.file_name().to_string_lossy().into_owned();
                                let label = if path.is_dir() { format!("[Folder] {name}") } else { format!("[Database] {name}") };
                                if ui.button(label).clicked() {
                                    if path.is_dir() { self.picker_dir = path; }
                                    else { self.pending_switch = Some((path, false)); }
                                }
                            }
                        });
                    }
                    Err(error) => { ui.colored_label(egui::Color32::RED, format!("Cannot read folder: {error}")); }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("New database filename:");
                    ui.text_edit_singleline(&mut self.picker_new_name);
                    if ui.button("Create…").clicked() {
                        let name = Path::new(&self.picker_new_name);
                        if name.components().count() == 1 && name.file_name().is_some()
                            && name.extension().is_some_and(|ext| ext == "db" || ext == "sqlite") {
                            self.pending_switch = Some((self.picker_dir.join(name), true));
                        } else {
                            self.notice = "Use a filename ending in .db or .sqlite (no folder separators).".into();
                        }
                    }
                });
                if let Some((path, create)) = &self.pending_switch {
                    ui.separator();
                    ui.strong(if *create { "Create and switch to:" } else { "Switch to:" });
                    ui.monospace(path.display().to_string());
                    ui.label("Unsaved text in the current form will be discarded. Saved people stay in their current database.");
                    ui.horizontal(|ui| {
                        if ui.button("Confirm switch").clicked() { confirmed = true; }
                        if ui.button("Cancel switch").clicked() { self.pending_switch = None; }
                    });
                }
            });
        self.picker_open = open;
        if !open {
            self.pending_switch = None;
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

impl eframe::App for OriginApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let pal = Palette::by_name(&self.theme_name);
        let mut theme_changed = false;
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(pal.card)
                    .inner_margin(egui::Margin::symmetric(16, 14))
                    .stroke(egui::Stroke::new(1.0, pal.hairline)),
            )
            .show_inside(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Origin")
                            .size(30.0)
                            .strong()
                            .color(pal.accent_deep),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Your family history, without the clutter.")
                            .italics()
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
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("Current database")
                            .strong()
                            .color(pal.muted),
                    );
                    ui.monospace(&self.database_path);
                    if ui.button("Change database…").clicked() {
                        self.picker_open = true;
                        self.picker_dir = Path::new(&self.database_path)
                            .parent()
                            .unwrap_or_else(|| Path::new("."))
                            .to_path_buf();
                    }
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
            .default_size(300.0)
            .min_size(240.0)
            .show_inside(root, |ui| {
                ui.add_space(12.0);
                ui.heading("People");
                ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search people, relatives, dates, places…"),
                );
                ui.add_space(8.0);
                if self.people.is_empty() {
                    ui.label("No people yet. Add your first person on the right.");
                } else {
                    let rows: Vec<_> = if self.query.trim().is_empty() {
                        self.people.iter().map(|p| (p, None)).collect()
                    } else {
                        search_with_family(&self.people, &self.links, &self.query)
                            .into_iter()
                            .map(|r| (r.person, Some(r.reason)))
                            .collect()
                    };
                    if rows.is_empty() {
                        ui.label("No matches. Try a different spelling or place.");
                    }
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (person, reason) in rows {
                            let label = format!("{}  ·  {}", person.name, person.id);
                            if ui
                                .selectable_label(
                                    self.selected_id.as_deref() == Some(&person.id),
                                    label,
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
                            if let Some(reason) = reason {
                                ui.small(format!("Matched {reason}"));
                            }
                            ui.add_space(6.0);
                        }
                    });
                }
            });

        let mut link_request = None;
        let mut edit_action = None;
        let mut unlink_action = None;
        let mut delete_action = None;
        let mut save_alias_requested = false;
        let mut remove_alias_requested = None;
        egui::CentralPanel::default().show_inside(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(20.0);
            card_frame(pal).show(ui, |ui| {
                ui.heading("Start with a person");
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
            if let Some(person) = self
                .people
                .iter()
                .find(|p| Some(p.id.as_str()) == self.selected_id.as_deref())
            {
                let parent_ids = self.cached_parents(&person.id);
                let child_ids = self.cached_children(&person.id);
                ui.add_space(16.0);
                card_frame(pal).show(ui, |ui| {
                ui.heading(egui::RichText::new(&person.name).color(pal.accent_deep));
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
                    let selected_label = self
                        .selected_parent
                        .as_ref()
                        .and_then(|id| self.people.iter().find(|p| &p.id == id))
                        .map(|p| p.name.as_str())
                        .unwrap_or("Choose a person…");
                    egui::ComboBox::from_id_salt("parent_picker")
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            for candidate in self.people.iter().filter(|p| p.id != person.id) {
                                ui.selectable_value(
                                    &mut self.selected_parent,
                                    Some(candidate.id.clone()),
                                    &candidate.name,
                                );
                            }
                        });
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
        self.draw_database_picker(root.ctx());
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

/// Named color themes for Origin. A gallery of modern light and dark palettes,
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
    fn all() -> [Palette; 8] {
        const W: (u8, u8, u8) = (255, 255, 255);
        [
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
        .stroke(egui::Stroke::new(1.0, pal.hairline))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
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
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Origin — Genealogy",
        options,
        Box::new(move |cc| {
            apply_theme(&cc.egui_ctx, Palette::by_name(&theme_name));
            let mut app = OriginApp::open(&path);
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
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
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
        let reopened = OriginApp::open(&path);
        assert_eq!(reopened.people.len(), 1);
        assert_eq!(reopened.people[0].id, parent);
        assert!(reopened.links.is_empty());
    }

    #[test]
    fn gui_add_person_records_sex_at_creation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
        app.new_name = "Ada".into();
        app.new_sex = "Female".into();
        app.save_person();
        assert_eq!(app.people[0].sex.as_deref(), Some("Female"));
        // The add form resets after saving.
        assert!(app.new_sex.is_empty());
        let reopened = OriginApp::open(&path);
        assert_eq!(reopened.people[0].sex.as_deref(), Some("Female"));
    }

    #[test]
    fn gui_family_cache_tracks_links_without_db_queries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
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
        let mut app = OriginApp::open(&first);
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
        assert_eq!(OriginApp::open(&second).people[0].name, "Byron");
    }

    #[test]
    fn gui_search_uses_saved_family_links_after_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
        app.new_name = "Robert".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Rodney".into();
        app.save_person();
        app.link_parent(&parent);
        let reopened = OriginApp::open(&path);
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
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
        app.new_name = "José Muñoz".into();
        app.save_person();
        app.new_alias = "Pepe".into();
        app.save_alias();
        let reopened = OriginApp::open(&path);
        assert_eq!(
            search_with_family(&reopened.people, &[], "pepe")[0].reason,
            "alias"
        );
        assert_eq!(reopened.people[0].aliases, vec!["Pepe"]);
    }

    #[test]
    fn gui_edit_updates_saved_profile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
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
        let reopened = OriginApp::open(&path);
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
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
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
            OriginApp::open(&path)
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
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
        app.new_name = "Ada".into();
        app.save_person();
        let parent = app.selected_id.clone().unwrap();
        app.new_name = "Byron".into();
        app.save_person();
        app.link_parent(&parent);
        let reopened = OriginApp::open(&path);
        assert_eq!(
            reopened.store.unwrap().parents_of("I2").unwrap(),
            vec![parent]
        );
    }

    #[test]
    fn gui_add_person_persists_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("origin.db");
        let mut app = OriginApp::open(&path);
        app.new_name = "Ada Lovelace".into();
        app.save_person();
        assert_eq!(app.people.len(), 1);
        let reopened = OriginApp::open(&path);
        assert_eq!(reopened.people[0].name, "Ada Lovelace");
    }
}
