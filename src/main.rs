#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod checklist_ui;
mod map_viewer;
mod model;
mod reference;
mod search;
mod storage;
mod theme;
mod traders;
mod updater;

use eframe::egui;
use model::{Kind, State, Status};
use std::{fs::OpenOptions, path::PathBuf};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Missions,
    Hideout,
    Guide,
    Settings,
    Reference,
}

struct Tracker {
    mission_view: checklist_ui::MissionView,
    maps: map_viewer::MapViewer,
    reference: reference::ReferenceView,
    updater: updater::Updater,
    state: State,
    path: PathBuf,
    _lock: std::fs::File,
    page: Page,
    title: String,
    search: String,
    transfer_path: String,
    confirm_restore: bool,
    blocked: bool,
    dirty: bool,
    message: String,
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
            match storage::load(&path) {
                Ok(state) => (state, false, String::new()),
                Err(error) => (State::default(), true, format!("Save needs recovery: {error}. Restore a valid backup below. Original files are preserved.")),
            }
        } else if path.with_extension("json.bak").exists() {
            (
                State::default(),
                true,
                "Interrupted save detected. Restore profiles.json.bak below.".into(),
            )
        } else {
            (
                State::default(),
                false,
                "Welcome. Your mission and Hideout checklists are ready.".into(),
            )
        };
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
            state,
            path,
            _lock: lock,
            page: Page::Missions,
            title: String::new(),
            search: String::new(),
            transfer_path: String::new(),
            confirm_restore: false,
            blocked,
            dirty: added > 0,
            message,
        })
    }

    fn transfer(&mut self, restore: bool) {
        let path = PathBuf::from(self.transfer_path.trim());
        if !path.is_absolute() {
            self.message = r"Enter an absolute backup file path, such as C:\Users\you\Documents\tarkov-backup.json".into();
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
                Ok(())
            })
        } else {
            storage::save(&path, &self.state)
        };
        self.message = match result {
            Ok(()) => if restore {
                "Backup restored."
            } else {
                "Backup exported. Copy it to your new PC."
            }
            .into(),
            Err(error) => format!("Backup action failed: {error}"),
        };
        self.confirm_restore = false;
    }
}

impl eframe::App for Tracker {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(theme::visuals(self.state.settings.dark_mode));
        ctx.style_mut(|style| {
            style.spacing.button_padding = egui::vec2(12.0, 7.0);
            style.spacing.interact_size.y = 32.0;
            let size = self.state.settings.text_size;
            for (kind, font) in &mut style.text_styles {
                font.size = match kind {
                    egui::TextStyle::Heading => size * 1.4,
                    egui::TextStyle::Small => size * 0.8,
                    _ => size,
                };
            }
        });
        self.updater.tick(ctx);
        let previous_page = self.page;
        let mut opened_maps = false;
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("TARKOV / FIELD LOG");
                ui.label(format!(
                    "Local profiles • v{} • Manual tracking",
                    env!("CARGO_PKG_VERSION")
                ));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Profile");
                ui.add_enabled_ui(!self.blocked, |ui| {
                    for index in 0..self.state.profiles.len() {
                        if ui
                            .selectable_label(
                                self.state.selected_profile == index,
                                &self.state.profiles[index].name,
                            )
                            .clicked()
                        {
                            self.state.selected_profile = index;
                            self.dirty = true;
                        }
                    }
                });
                ui.separator();
                if ui
                    .add(egui::Button::new("Missions").selected(self.page == Page::Missions))
                    .clicked()
                {
                    self.page = Page::Missions;
                }
                if ui
                    .add(
                        egui::Button::new("Hideout construction")
                            .selected(self.page == Page::Hideout),
                    )
                    .clicked()
                {
                    self.page = Page::Hideout;
                }
                if ui.button("Maps").clicked() {
                    self.maps.open_library();
                    opened_maps = true;
                }
                if ui
                    .add(
                        egui::Button::new("Ammo & headsets").selected(self.page == Page::Reference),
                    )
                    .clicked()
                {
                    self.page = Page::Reference;
                }
                if ui
                    .add(egui::Button::new("Field guide").selected(self.page == Page::Guide))
                    .clicked()
                {
                    self.page = Page::Guide;
                }
                if ui
                    .add(egui::Button::new("Settings").selected(self.page == Page::Settings))
                    .clicked()
                {
                    self.page = Page::Settings;
                }
            });
            if previous_page != self.page || opened_maps {
                search::reset(ctx, &mut self.search);
            }
            search::field(ui, &mut self.search, !self.maps.is_visible());
        });

        egui::TopBottomPanel::bottom("storage").show(ctx, |ui| {
            ui.label(&self.message);
            ui.small(format!("Save location: {}", self.path.display()));
            ui.horizontal_wrapped(|ui| {
                ui.label("Backup file path");
                ui.text_edit_singleline(&mut self.transfer_path);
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
            if self.dirty && ui.button("Retry saving").clicked() {
                self.message = "Retrying save…".into();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.page == Page::Reference {self.reference.show(ui,&self.search);return;}
            if self.page == Page::Settings {
                ui.heading("Settings");
                ui.add_enabled_ui(!self.blocked, |ui| {
                    let query=self.search.to_lowercase();
                    if "startup launch update version release".contains(&query) {ui.heading("Updates");ui.label(format!("Installed version {}",env!("CARGO_PKG_VERSION")));self.updater.button(ui);ui.separator();}
                    if "appearance light dark theme".contains(&query) {ui.horizontal(|ui| {
                        ui.label("Appearance");
                        self.dirty |= ui.selectable_value(&mut self.state.settings.dark_mode, false, "Light").changed();
                        self.dirty |= ui.selectable_value(&mut self.state.settings.dark_mode, true, "Dark").changed();
                    });}
                    if "text size font".contains(&query) {self.dirty |= ui.add(egui::Slider::new(&mut self.state.settings.text_size,12.0..=26.0).text("Text size")).changed();}
                    if "map wheel zoom sensitivity".contains(&query) {self.dirty |= ui.add(egui::Slider::new(&mut self.state.settings.wheel_sensitivity,0.2..=3.0).text("Map wheel zoom sensitivity")).changed();}
                    ui.label("Appearance, map wheel sensitivity, and mission sort are saved automatically and included in backups.");
                });
                return;
            }
            if self.page == Page::Guide {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Prepare. Track. Survive.");
                    ui.hyperlink_to("Escape from Tarkov Wiki contributors - CC BY-NC-SA", "https://escapefromtarkov.fandom.com/wiki/Quests");
                    ui.hyperlink_to("Catalog attribution and license", "https://www.fandom.com/licensing");
                    ui.label("Snapshot retrieved 2026-12-26. Wiki coverage can differ from your game version; dynamic daily/weekly tasks are not prepopulated.");
                    ui.label("Bundled wiki snapshot: 536 missions and 69 Hideout levels. Check objectives individually; mark the mission or upgrade Complete after finishing in game.");
                    for (title, body) in [
                        ("Before a raid", "Choose a small set of objectives on the same map. Check the in-game task text, prerequisites, keys, equipment restrictions, and extraction plan."),
                        ("Item requirements", "Use the supplied objective counters and recipe checklists. Found in raid labels identify requirements that need that status. Progress is manual; the app does not read your stash."),
                        ("Hideout planning", "Review the current station level and recipe prerequisites. Check current costs in game before spending items."),
                        ("After a raid", "Update item counters and objective checklists. Mark Complete only after the task is handed in or the station upgrade is finished. Item counters do not automatically complete tasks."),
                        ("New PC or wipe", "Export all profiles to a JSON backup, copy it to the new PC, and restore it there. Keep PvE and PvP progress separate. Profile data is not encrypted; keep backups somewhere you trust."),
                    ] {
                        if !self.search.is_empty() && !format!("{title} {body}").to_lowercase().contains(&self.search.to_lowercase()) {continue;}
                        ui.add_space(14.0); ui.strong(title); ui.label(body);
                    }
                    ui.add_space(14.0);
                    ui.small("Unofficial companion. No game process access, account login, or telemetry. One update check runs at launch; downloads and installation require confirmation.");
                });
                return;
            }
            ui.add_enabled_ui(!self.blocked, |ui| {
                let profile = &mut self.state.profiles[self.state.selected_profile];
                let kind = if self.page == Page::Missions { Kind::Mission } else { Kind::Construction };
                let completed = profile.entries.iter().filter(|e| e.kind == kind && e.status == Status::Complete).count();
                let total = profile.entries.iter().filter(|e| e.kind == kind).count();
                ui.heading(if kind == Kind::Mission { "Mission journal" } else { "Hideout construction" });
                ui.label(format!("{completed} / {total} complete • {}", profile.name));
                ui.horizontal(|ui| {
                    ui.label("New entry");
                    ui.text_edit_singleline(&mut self.title);
                    if ui.button("Add").clicked() {
                        match profile.add_entry(kind, &self.title) {
                            Ok(()) => { self.title.clear(); self.dirty = true; }
                            Err(error) => self.message = error,
                        }
                    }
                });

                self.mission_view.sort = self.state.settings.mission_sort;
                ui.separator();
                if total == 0 { ui.label("Add an in-game mission or station upgrade above. Enter its requirements and guide notes below."); }
                egui::ScrollArea::both().auto_shrink([false,false]).show(ui, |ui| {
                    checklist_ui::checklist(ui,profile,kind,&self.search,&mut self.dirty,&mut self.mission_view,&mut self.maps);
                });
                if self.state.settings.mission_sort != self.mission_view.sort {
                    self.state.settings.mission_sort = self.mission_view.sort; self.dirty = true;
                }
            });
        });
        self.maps.show(
            ctx,
            &mut self.state.settings,
            &mut self.state.profiles[self.state.selected_profile],
            &mut self.dirty,
            !self.blocked,
        );
        if self.dirty {
            match storage::save(&self.path, &self.state) {
                Ok(()) => {
                    self.dirty = false;
                    self.message = "Saved locally.".into();
                }
                Err(error) => {
                    self.message = format!("Progress is not saved: {error}. Correct the issue and retry before closing.");
                    if ctx.input(|input| input.viewport().close_requested()) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                }
            }
        }
        self.updater.install_if_ready(ctx, self.dirty);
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
