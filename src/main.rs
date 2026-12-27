#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod catalog;
mod checklist_ui;
mod crafts;
mod map_viewer;
mod model;
mod quick_bar;
mod reference;
mod save_queue;
mod search;
mod storage;
mod theme;
mod traders;
mod updater;
use eframe::egui;
use model::{Kind, State};
use std::{fs::OpenOptions, path::PathBuf, time::Instant};
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Missions,
    Hideout,
    Reference,
    Crafts,
    Guide,
    Settings,
}
struct Tracker {
    mission_view: checklist_ui::MissionView,
    maps: map_viewer::MapViewer,
    reference: reference::ReferenceView,
    updater: updater::Updater,
    crafts: crafts::Crafts,
    state: State,
    path: PathBuf,
    _lock: std::fs::File,
    page: Page,
    custom_title: String,
    search: search::Search,
    transfer_path: String,
    confirm_restore: bool,
    blocked: bool,
    dirty: bool,
    message: String,
    saves: save_queue::SaveQueue,
    applied_style: Option<(bool, u32)>,
}
impl Tracker {
    fn new() -> Result<Self, String> {
        let path = storage::data_path()?;
        std::fs::create_dir_all(path.parent().ok_or("Invalid data folder")?)
            .map_err(|e| e.to_string())?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(|e| e.to_string())?;
        fs2::FileExt::try_lock_exclusive(&lock)
            .map_err(|_| "Another tracker instance already has this profile open.".to_string())?;
        let (mut state, blocked, message) = if path.exists() {
            match storage::load(&path){Ok(state)=>(state,false,String::new()),Err(error)=>(State::default(),true,format!("Save needs recovery: {error}. Restore a valid backup in Settings. Original files are preserved."))}
        } else if path.with_extension("json.bak").exists() {
            (
                State::default(),
                true,
                "Interrupted save detected. Restore profiles.json.bak in Settings.".into(),
            )
        } else {
            (State::default(), false, "Ready.".into())
        };
        state.apply_startup_profile();
        let added = if blocked {
            0
        } else {
            catalog::install(&mut state)?
        };
        Ok(Self {
            mission_view: Default::default(),
            maps: Default::default(),
            reference: Default::default(),
            updater: Default::default(),
            crafts: crafts::Crafts::new(path.with_file_name("craft-prices.json")),
            state,
            path,
            _lock: lock,
            page: Page::Missions,
            custom_title: String::new(),
            search: Default::default(),
            transfer_path: String::new(),
            confirm_restore: false,
            blocked,
            dirty: added > 0,
            message,
            saves: Default::default(),
            applied_style: None,
        })
    }
    fn navigate(&mut self, ctx: &egui::Context, page: Page) {
        if self.page != page {
            self.page = page;
            self.search.reset(ctx);
            ctx.request_repaint();
        }
    }
    fn apply_style(&mut self, ctx: &egui::Context) {
        let key = (
            self.state.settings.dark_mode,
            self.state.settings.text_size.to_bits(),
        );
        if self.applied_style == Some(key) {
            return;
        }
        ctx.set_visuals(theme::visuals(key.0));
        let size = self.state.settings.text_size;
        ctx.style_mut(|style| {
            style.spacing.button_padding = egui::vec2(12.0, 7.0);
            style.spacing.interact_size.y = 32.0;
            for (kind, font) in &mut style.text_styles {
                font.size = match kind {
                    egui::TextStyle::Heading => size * 1.4,
                    egui::TextStyle::Small => size * 0.8,
                    _ => size,
                };
            }
        });
        self.applied_style = Some(key);
    }
    fn header(&mut self, ctx: &egui::Context) {
        self.search
            .prepare(ctx, self.page == Page::Missions, !self.maps.is_visible());
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.heading("TARKOV / FIELD LOG");
            if !self.maps.is_visible() {
                self.search.show(ui);
            }
        });
    }
    fn navigation(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!self.blocked, |ui| {
                ui.menu_button(
                    format!(
                        "Profile: {}",
                        self.state.profiles[self.state.selected_profile].name
                    ),
                    |ui| {
                        for index in 0..self.state.profiles.len() {
                            if ui
                                .selectable_label(
                                    self.state.selected_profile == index,
                                    &self.state.profiles[index].name,
                                )
                                .clicked()
                            {
                                if self.state.selected_profile != index {
                                    self.state.selected_profile = index;
                                    self.dirty = true;
                                }
                                ui.close_menu();
                            }
                        }
                    },
                );
            });
            for (page, label) in [
                (Page::Missions, "Missions"),
                (Page::Hideout, "Hideout"),
                (Page::Reference, "Ammo & headsets"),
                (Page::Guide, "Guide"),
                (Page::Crafts, "Crafts"),
            ] {
                if ui
                    .add(egui::Button::new(label).selected(self.page == page))
                    .clicked()
                {
                    self.navigate(&ctx, page);
                }
            }
            if ui
                .add(egui::Button::new("Search").selected(self.search.visible))
                .clicked()
            {
                self.search.open();
            }
        });
    }
    fn transfer(&mut self, restore: bool) {
        let path = PathBuf::from(self.transfer_path.trim());
        if !path.is_absolute() {
            self.message=r"Enter an absolute backup path, for example C:\Users\you\Documents\tarkov-backup.json".into();
            return;
        }
        if !restore && (path.exists() || path.with_extension("json.tmp").exists()) {
            self.message = "Choose a new backup filename; existing files are preserved.".into();
            return;
        }
        let result = if restore {
            storage::load(&path).and_then(|mut state| {
                catalog::install(&mut state)?;
                storage::save(&self.path, &state)?;
                self.state = state;
                self.blocked = false;
                self.dirty = false;
                self.saves.saved();
                self.mission_view.invalidate();
                self.applied_style = None;
                Ok(())
            })
        } else {
            storage::save(&path, &self.state)
        };
        self.message = match result {
            Ok(()) => if restore {
                "Backup restored."
            } else {
                "Backup exported."
            }
            .into(),
            Err(error) => format!("Backup action failed: {error}"),
        };
        self.confirm_restore = false;
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        let query = self.search.query.to_lowercase();
        let matches = |terms: &str| query.is_empty() || terms.contains(&query);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Settings");
                if matches("update startup version release") {
                    ui.strong("Updates");
                    ui.label(format!("Installed {}", env!("CARGO_PKG_VERSION")));
                    self.updater.button(ui);
                    ui.separator();
                }
                ui.add_enabled_ui(!self.blocked, |ui| {
                    if matches("profile pvp pve default startup configuration") {
                        ui.horizontal(|ui| {
                            ui.label("Startup profile");
                            egui::ComboBox::from_id_salt("startup_profile")
                                .selected_text(&self.state.settings.startup_profile)
                                .show_ui(ui, |ui| {
                                    for profile in &self.state.profiles {
                                        self.dirty |= ui
                                            .selectable_value(
                                                &mut self.state.settings.startup_profile,
                                                profile.name.clone(),
                                                &profile.name,
                                            )
                                            .changed();
                                    }
                                });
                        });
                        ui.small("Applies next launch. Use Profile in the navbar to switch now.");
                    }
                    if matches("appearance light dark theme") {
                        ui.horizontal(|ui| {
                            ui.label("Appearance");
                            self.dirty |= ui
                                .selectable_value(
                                    &mut self.state.settings.dark_mode,
                                    false,
                                    "Light",
                                )
                                .changed();
                            self.dirty |= ui
                                .selectable_value(&mut self.state.settings.dark_mode, true, "Dark")
                                .changed();
                        });
                    }
                    if matches("text font size") {
                        self.dirty |= ui
                            .add(
                                egui::Slider::new(&mut self.state.settings.text_size, 12.0..=26.0)
                                    .text("Text size"),
                            )
                            .changed();
                    }
                    if matches("map wheel zoom sensitivity") {
                        self.dirty |= ui
                            .add(
                                egui::Slider::new(
                                    &mut self.state.settings.wheel_sensitivity,
                                    0.2..=3.0,
                                )
                                .text("Map wheel sensitivity"),
                            )
                            .changed();
                    }
                    if matches("toolbar bar hide show controls") {
                        self.dirty |= ui
                            .checkbox(
                                &mut self.state.settings.toolbar_hidden,
                                "Hide navigation bar",
                            )
                            .changed();
                    }
                });
                if matches("backup restore export saved locally location filepath storage") {
                    ui.separator();
                    ui.strong("Local saves and backups");
                    ui.label(&self.message);
                    ui.label(format!("Save location: {}", self.path.display()));
                    if self.saves.pending() && self.saves.error.is_none() {
                        ui.label("Saving changes…");
                    }
                    if let Some(error) = &self.saves.error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                        if ui.button("Retry saving").clicked() {
                            self.saves.retry();
                        }
                    }
                    ui.label("Backup file path");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.transfer_path)
                            .desired_width(ui.available_width()),
                    );
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(!self.blocked, egui::Button::new("Export backup"))
                            .clicked()
                        {
                            self.transfer(false);
                        }
                        if ui.button("Restore backup…").clicked() {
                            self.confirm_restore = true;
                        }
                    });
                    if self.confirm_restore {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Replace all profiles with this backup?");
                            if ui.button("Confirm restore").clicked() {
                                self.transfer(true);
                            }
                            if ui.button("Cancel").clicked() {
                                self.confirm_restore = false;
                            }
                        });
                    }
                }
            });
    }
    fn guide(&self, ui: &mut egui::Ui) {
        let query = self.search.query.to_lowercase();
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
            ui.heading("Field guide");
            for (title,text) in [
                ("Before a raid","Choose objectives on the same map. Check prerequisites, keys, equipment restrictions, and extraction options in game."),
                ("Objective progress","Use counters and checklists. Active pins a mission at the top; Complete moves it into Completed. Toggle either off to return to the default state. Found in raid labels identify those item requirements."),
                ("Hideout","Review each station recipe and check current in-game costs. Finished stations move into Completed; undo a level to reopen construction."),
                ("Maps and routes","Open the map from the bottom-right tools. Use Edit route to add or drag waypoints, then Save route to persist your plan. Unsaved drafts and map window sizing are session-only."),
                ("New PC","Export a backup in Settings, copy it to the new PC, and restore it there. Backups include profiles, routes, appearance, and toolbar visibility."),
                ("Reference data","Bundled mission and reference snapshots may differ from your game version. Daily/weekly tasks and separate story chapters are outside current catalog coverage. Headset ranges are approximate and ambience is a source rating, not dB."),
            ]{if query.is_empty()||format!("{title} {text}").to_lowercase().contains(&query){ui.add_space(10.0);ui.strong(title);ui.label(text);}}
            ui.separator();ui.hyperlink_to("Escape from Tarkov Wiki contributors","https://escapefromtarkov.fandom.com/wiki/Quests");ui.hyperlink_to("EFT Ammo reference source","https://www.eft-ammo.com/");
        });
    }
    fn content(&mut self, ui: &mut egui::Ui) {
        match self.page {
            Page::Settings => self.settings(ui),
            Page::Crafts => self.crafts.show(
                ui,
                self.state.profiles[self.state.selected_profile].name == "PvE",
            ),
            Page::Guide => self.guide(ui),
            Page::Reference => self.reference.show(ui, &self.search.query),
            Page::Missions | Page::Hideout => {
                let kind = if self.page == Page::Missions {
                    Kind::Mission
                } else {
                    Kind::Construction
                };
                self.mission_view.sort = self.state.settings.mission_sort;
                ui.add_enabled_ui(!self.blocked, |ui| {
                    let profile = &mut self.state.profiles[self.state.selected_profile];
                    if kind == Kind::Mission {
                        checklist_ui::checklist(
                            ui,
                            profile,
                            kind,
                            &self.search.query,
                            &mut self.dirty,
                            &mut self.mission_view,
                            &mut self.maps,
                        );
                    } else {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                checklist_ui::checklist(
                                    ui,
                                    profile,
                                    kind,
                                    &self.search.query,
                                    &mut self.dirty,
                                    &mut self.mission_view,
                                    &mut self.maps,
                                );
                                egui::CollapsingHeader::new("Custom construction entry").show(
                                    ui,
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            ui.text_edit_singleline(&mut self.custom_title);
                                            if ui.button("Add").clicked() {
                                                match profile.add_entry(kind, &self.custom_title) {
                                                    Ok(()) => {
                                                        self.custom_title.clear();
                                                        self.dirty = true;
                                                    }
                                                    Err(error) => self.message = error,
                                                }
                                            }
                                        });
                                    },
                                );
                            });
                    }
                });
                if self.state.settings.mission_sort != self.mission_view.sort {
                    self.state.settings.mission_sort = self.mission_view.sort;
                    self.dirty = true;
                }
            }
        }
    }
    fn persist(&mut self, ctx: &egui::Context) {
        if self.blocked {
            self.dirty = false;
            self.updater.install_if_ready(ctx, false);
            return;
        }
        let now = Instant::now();
        if std::mem::take(&mut self.dirty) {
            self.saves.changed(now);
            ctx.request_repaint();
        }
        let closing = ctx.input(|input| input.viewport().close_requested());
        if self
            .saves
            .due(now, closing || self.updater.waiting_to_restart())
        {
            match storage::save(&self.path, &self.state) {
                Ok(()) => {
                    self.saves.saved();
                    self.message = "Saved locally.".into();
                    ctx.request_repaint();
                }
                Err(error) => {
                    self.message = format!("Progress was not saved: {error}");
                    self.saves.failed(self.message.clone());
                    self.maps.minimize();
                    self.search.reset(ctx);
                    self.navigate(ctx, Page::Settings);
                    ctx.request_repaint();
                }
            }
        }
        if self.saves.pending() {
            if closing {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            if self.saves.error.is_none() {
                ctx.request_repaint_after(self.saves.remaining(now));
            }
        }
        if self.applied_style
            != Some((
                self.state.settings.dark_mode,
                self.state.settings.text_size.to_bits(),
            ))
        {
            ctx.request_repaint();
        }
        self.updater.install_if_ready(ctx, self.saves.pending());
    }
}
impl eframe::App for Tracker {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_style(ctx);
        self.updater.tick(ctx);
        self.crafts.tick(ctx);
        self.header(ctx);
        if self.blocked || self.saves.error.is_some() {
            egui::TopBottomPanel::bottom("save_problem").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        if self.blocked {
                            "Local data needs recovery."
                        } else {
                            "Progress is not saved."
                        },
                    );
                    if ui.button("Open Settings").clicked() {
                        self.search.reset(ctx);
                        self.navigate(ctx, Page::Settings);
                    }
                });
            });
        }
        egui::CentralPanel::default().show(ctx, |ui| self.content(ui));
        let actions = quick_bar::show_with_navigation(
            ctx,
            self.state.settings.toolbar_hidden,
            self.maps.is_visible(),
            |ui| self.navigation(ui),
        );
        self.maps.set_access_rect(actions.map_rect);
        if actions.map {
            self.maps.toggle();
        }
        if actions.home {
            self.maps.minimize();
            self.mission_view.home();
            self.search.reset(ctx);
            self.navigate(ctx, Page::Missions);
            ctx.request_repaint();
        }
        if actions.settings {
            self.maps.minimize();
            self.navigate(ctx, Page::Settings);
        }
        if actions.toggle_hidden {
            self.state.settings.toolbar_hidden = !self.state.settings.toolbar_hidden;
            if !self.blocked {
                self.dirty = true;
            }
            ctx.request_repaint();
        }
        self.maps.show(
            ctx,
            &mut self.state.settings,
            &mut self.state.profiles[self.state.selected_profile],
            &mut self.dirty,
            !self.blocked,
        );
        self.persist(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let app = Tracker::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 760.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Tarkov Field Log",
        options,
        Box::new(|_| {
            Ok(match app {
                Ok(app) => Box::new(app) as Box<dyn eframe::App>,
                Err(message) => Box::new(StartupError(message)),
            })
        }),
    )
}

struct StartupError(String);
impl eframe::App for StartupError {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Unable to open Tarkov Field Log");
            ui.label(&self.0);
            ui.label("Close any other instance and check access to your local application data folder, then restart.");
        });
    }
}
