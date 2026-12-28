use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::mpsc,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Deserialize, Serialize)]
struct Craft {
    station: String,
    product: String,
    level: u32,
    duration: f64,
    cost: f64,
    revenue: f64,
    count: f64,
    unlock: String,
}
impl Craft {
    fn batch(&self) -> f64 {
        self.revenue - self.cost
    }
    fn hourly(&self) -> f64 {
        self.batch() * 3600.0 / self.duration
    }
    fn valid(&self) -> bool {
        !self.station.is_empty()
            && self.station.len() < 160
            && !self.product.is_empty()
            && self.product.len() < 300
            && self.duration.is_finite()
            && self.duration > 0.0
            && self.cost.is_finite()
            && self.cost >= 0.0
            && self.revenue.is_finite()
            && self.revenue > 0.0
            && self.count.is_finite()
            && self.count > 0.0
            && self.hourly().is_finite()
    }
}
#[derive(Default, Deserialize, Serialize)]
struct Snapshot {
    fetched: u64,
    modes: BTreeMap<String, Vec<Craft>>,
}
impl Snapshot {
    fn valid(&self) -> bool {
        ["regular", "pve"].iter().all(|m| {
            self.modes.get(*m).is_some_and(|rows| {
                !rows.is_empty() && rows.len() <= 5000 && rows.iter().all(Craft::valid)
            })
        })
    }
}
pub struct Crafts {
    snapshot: Snapshot,
    pending: Option<mpsc::Receiver<Result<Snapshot, String>>>,
    started: bool,
    cache: PathBuf,
    status: String,
}
impl Crafts {
    pub fn new(cache: PathBuf) -> Self {
        let snapshot = std::fs::metadata(&cache)
            .ok()
            .filter(|m| m.len() < 4_000_000)
            .and_then(|_| std::fs::read(&cache).ok())
            .filter(|b| b.len() < 4_000_000)
            .and_then(|b| serde_json::from_slice::<Snapshot>(&b).ok())
            .filter(Snapshot::valid)
            .unwrap_or_default();
        Self {
            snapshot,
            pending: None,
            started: false,
            cache,
            status: String::new(),
        }
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.status = "Fetching PvP and PvE craft prices…".into();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = fetch();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if !self.started {
            self.started = true;
            self.refresh(ctx);
        }
        let result = self.pending.as_ref().and_then(|rx| match rx.try_recv() {
            Ok(v) => Some(v),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Craft worker disconnected".into())),
            Err(_) => None,
        });
        if let Some(result) = result {
            self.pending = None;
            match result {
                Ok(snapshot) => {
                    self.snapshot = snapshot;
                    self.status = "Updated. Estimates are not guaranteed sale prices.".into();
                    let saved = serde_json::to_vec(&self.snapshot)
                        .map_err(|e| e.to_string())
                        .and_then(|b| std::fs::write(&self.cache, b).map_err(|e| e.to_string()));
                    if let Err(e) = saved {
                        self.status =
                            format!("Updated for this session; cache could not be saved: {e}");
                    }
                }
                Err(e) => {
                    self.status = format!("Refresh failed; keeping any previous snapshot. {e}")
                }
            }
        }
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        pve: bool,
        settings: &mut crate::model::Settings,
        dirty: &mut bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Crafting guide");
            ui.label(if pve { "PvE" } else { "PvP" });
            if ui
                .add_enabled(
                    self.pending.is_none(),
                    egui::Button::new("Update best crafts"),
                )
                .clicked()
            {
                self.refresh(ui.ctx());
            }
            if ui
                .button(if settings.craft_per_batch {
                    "Ranking: per batch"
                } else {
                    "Ranking: per hour"
                })
                .on_hover_text("Switch craft ranking")
                .clicked()
            {
                settings.craft_per_batch = !settings.craft_per_batch;
                *dirty = true;
            }
        });
        ui.small(&self.status);
        if self.snapshot.fetched > 0 {
            let age = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|v| v.as_secs().saturating_sub(self.snapshot.fetched) / 60)
                .unwrap_or(0);
            ui.small(format!(
                "Snapshot updated {age} min ago. Estimates before fees and fuel."
            ));
        }
        egui::CollapsingHeader::new("Pricing assumptions & source").show(ui,|ui| {
            ui.label("Gross margin = flea output value minus consumed-material cost. Excludes flea fees, fuel, skills, unlock availability and initial reusable-tool purchases. All station levels are considered. Missing-price and quest-item recipes are excluded. Check availability and costs in game.");
            ui.hyperlink_to("Tarkov.dev recipes and prices","https://tarkov.dev/hideout-profit/");
        });
        let mode = if pve { "pve" } else { "regular" };
        let Some(rows) = self.snapshot.modes.get(mode) else {
            ui.label("No cached crafts. Connect to the internet and select Update best crafts.");
            return;
        };
        let mut stations: BTreeMap<&str, Vec<&Craft>> = BTreeMap::new();
        for row in rows {
            stations.entry(&row.station).or_default().push(row);
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (event, title) in [(false, "Standard stations"), (true, "Event stations")] {
                    let count = stations
                        .keys()
                        .filter(|name| event_station(name) == event)
                        .count();
                    ui.add_space(12.0);
                    ui.heading(format!("{title} / {count}"));
                    if count == 0 {
                        ui.small(if event {
                            "No event crafts in this price snapshot."
                        } else {
                            "No standard crafts in this price snapshot."
                        });
                    }
                    let mut names: Vec<String> = stations
                        .keys()
                        .filter(|name| event_station(name) == event)
                        .map(|n| n.to_string())
                        .collect();
                    names.sort_by_key(|n| {
                        settings
                            .craft_order
                            .iter()
                            .position(|v| v == n)
                            .unwrap_or(usize::MAX)
                    });
                    let all_names: Vec<String> = stations.keys().map(|s| s.to_string()).collect();
                    for (index, station) in names.iter().enumerate() {
                        let rows = &stations[station.as_str()];
                        let mut move_to = None;
                        let frame = ui
                            .push_id(station, |ui| {
                                egui::Frame::group(ui.style())
                                    .fill(crate::theme::mission_surface(ui.visuals().dark_mode))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            let expanded =
                                                !settings.craft_collapsed.contains(station);
                                            let arrow_clicked = crate::quick_bar::side_arrow(
                                                ui,
                                                expanded,
                                                "Expand/collapse station",
                                            )
                                            .clicked();
                                            let title_clicked =
                                                ui.button(station.to_uppercase()).clicked();
                                            if arrow_clicked || title_clicked {
                                                if !settings.craft_collapsed.remove(station) {
                                                    settings
                                                        .craft_collapsed
                                                        .insert(station.clone());
                                                }
                                                *dirty = true;
                                            }
                                            ui.dnd_drag_source(
                                                egui::Id::new(("station_drag", station)),
                                                station.clone(),
                                                |ui| {
                                                    ui.label("Drag to reorder");
                                                },
                                            );
                                            if ui
                                                .add_enabled(index > 0, egui::Button::new("Up"))
                                                .clicked()
                                            {
                                                move_to = names.get(index.wrapping_sub(1)).cloned();
                                            }
                                            if ui
                                                .add_enabled(
                                                    index + 1 < names.len(),
                                                    egui::Button::new("Down"),
                                                )
                                                .clicked()
                                            {
                                                move_to = names.get(index + 1).cloned();
                                            }
                                        });
                                        if !settings.craft_collapsed.contains(station) {
                                            station_content(ui, rows, !settings.craft_per_batch);
                                        }
                                    })
                            })
                            .inner;
                        if let Some(target) = move_to {
                            reorder(&mut settings.craft_order, &all_names, station, &target);
                            *dirty = true;
                        }
                        if let Some(source) = frame.response.dnd_release_payload::<String>() {
                            if event_station(&source) == event_station(station)
                                && source.as_str() != station
                            {
                                reorder(&mut settings.craft_order, &all_names, &source, station);
                                *dirty = true;
                            }
                        }
                        ui.add_space(10.0);
                    }
                }
            });
    }
}
fn event_station(name: &str) -> bool {
    let name = name.to_ascii_lowercase().replace('-', " ");
    name.contains("christmas") || name.contains("holiday") || name.contains("event")
}
fn reorder(order: &mut Vec<String>, names: &[String], source: &str, target: &str) {
    for name in names {
        if !order.contains(name) {
            order.push(name.clone());
        }
    }
    if let (Some(from), Some(to)) = (
        order.iter().position(|n| n == source),
        order.iter().position(|n| n == target),
    ) {
        let value = order.remove(from);
        order.insert(to, value);
    }
}
fn station_content(ui: &mut egui::Ui, rows: &[&Craft], hourly: bool) {
    let best = rows.iter().copied().max_by(|a, b| {
        let score = |c: &Craft| if hourly { c.hourly() } else { c.batch() };
        score(a).total_cmp(&score(b))
    });
    let Some(best) = best else {
        return;
    };
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("{} x{}", best.product, best.count));
        ui.small(format!("Level {}", best.level));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(if hourly {
                format!("{:.0} RUB / hour", best.hourly())
            } else {
                format!("{:.0} RUB / batch", best.batch())
            })
            .strong()
            .color(ui.visuals().hyperlink_color),
        );
        ui.small(format!("{:.0} min", best.duration / 60.0));
    });
    ui.collapsing("Recipe details", |ui| {
        ui.label(format!(
            "Inputs {:.0} RUB / Output {:.0} RUB",
            best.cost, best.revenue
        ));
        ui.label(format!(
            "{:.0} RUB/hour / {:.0} RUB/batch",
            best.hourly(),
            best.batch()
        ));
        if !best.unlock.is_empty() {
            ui.label(format!("Task unlock ID: {}", best.unlock));
        }
        ui.small("Base craft time; verify station level and task unlock in game.");
    });
    if best.batch() < 0.0 {
        ui.small("No profitable priced recipe for this ranking.");
    }
}
fn fetch() -> Result<Snapshot, String> {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:/Windows"));
    let mut cmd =
        std::process::Command::new(root.join("System32/WindowsPowerShell/v1.0/powershell.exe"));
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("../scripts/fetch-crafts.ps1"),
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr)
            .chars()
            .take(400)
            .collect());
    }
    if out.stdout.len() > 4_000_000 {
        return Err("Craft response too large".into());
    }
    let snapshot = Snapshot {
        fetched: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs(),
        modes: serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?,
    };
    if !snapshot.valid() {
        return Err("Invalid or empty craft data".into());
    }
    Ok(snapshot)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn craft_rank_toggle_and_station_collapse_update_saved_preferences() {
        let ctx = egui::Context::default();
        let mut settings = crate::model::Settings::default();
        let mut dirty = false;
        let mut view = Crafts::new(PathBuf::from("nonexistent-craft-ui-fixture"));
        view.snapshot.modes.insert(
            "regular".into(),
            vec![
                Craft {
                    station: "workbench".into(),
                    product: "Fast product".into(),
                    level: 1,
                    duration: 3600.0,
                    cost: 100.0,
                    revenue: 300.0,
                    count: 1.0,
                    unlock: String::new(),
                },
                Craft {
                    station: "workbench".into(),
                    product: "Slow product".into(),
                    level: 1,
                    duration: 7200.0,
                    cost: 100.0,
                    revenue: 400.0,
                    count: 1.0,
                    unlock: String::new(),
                },
            ],
        );
        let mut draw = |events, settings: &mut crate::model::Settings| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| view.show(ui, false, settings, &mut dirty));
                },
            )
        };
        let text_point = |output: &egui::FullOutput, label: &str| {
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + egui::vec2(3.0, 3.0))
                    }
                    _ => None,
                })
                .unwrap()
        };
        draw(vec![], &mut settings);
        let output = draw(vec![], &mut settings);
        text_point(&output, "Fast product x1");
        let point = text_point(&output, "Ranking: per hour");
        for pressed in [true, false] {
            draw(
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                &mut settings,
            );
        }
        assert!(settings.craft_per_batch);
        let output = draw(vec![], &mut settings);
        text_point(&output, "Slow product x1");
        let point = text_point(&output, "WORKBENCH");
        for pressed in [true, false] {
            draw(
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                &mut settings,
            );
        }
        assert!(settings.craft_collapsed.contains("workbench"));
        assert!(dirty);
    }
    #[test]
    fn station_reordering_keeps_unknown_preferences_and_places_target_correctly() {
        let mut order = vec!["offline station".into()];
        let names = vec![
            "lavatory".into(),
            "workbench".into(),
            "christmas tree".into(),
        ];
        reorder(&mut order, &names, "workbench", "lavatory");
        assert_eq!(
            order,
            vec!["offline station", "workbench", "lavatory", "christmas tree"]
        );
        reorder(&mut order, &names, "workbench", "lavatory");
        assert_eq!(
            order,
            vec!["offline station", "lavatory", "workbench", "christmas tree"]
        );
    }
    #[test]
    fn failure_keeps_snapshot_and_does_not_restart_on_redraw() {
        let ctx = egui::Context::default();
        let mut view = Crafts::new(PathBuf::from("nonexistent-craft-cache-fixture"));
        view.started = true;
        view.snapshot.fetched = 123;
        let (tx, rx) = mpsc::channel();
        view.pending = Some(rx);
        view.refresh(&ctx);
        view.refresh(&ctx); // in-flight refreshes must not replace the pending receiver
        tx.send(Err("offline".into())).unwrap();
        view.tick(&ctx);
        view.tick(&ctx);
        assert!(view.pending.is_none());
        assert_eq!(view.snapshot.fetched, 123);
        assert!(view.status.contains("offline"));
    }
    #[test]
    fn standard_and_event_stations_are_separated() {
        assert!(!event_station("lavatory"));
        assert!(!event_station("workbench"));
        assert!(event_station("christmas-tree"));
        assert!(event_station("Christmas tree"));
    }
    #[test]
    fn margins_and_validation() {
        let mut c = Craft {
            station: "Workbench".into(),
            product: "Ammo".into(),
            level: 1,
            duration: 1800.0,
            cost: 100.0,
            revenue: 400.0,
            count: 2.0,
            unlock: String::new(),
        };
        assert_eq!(c.batch(), 300.0);
        assert_eq!(c.hourly(), 600.0);
        assert!(c.valid());
        c.duration = 0.0;
        assert!(!c.valid());
        c.duration = f64::NAN;
        assert!(!c.valid());
    }
}
