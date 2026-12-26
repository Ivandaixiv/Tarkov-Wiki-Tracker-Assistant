use eframe::egui;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Snapshot {
    retrieved_at: String,
    site_version: String,
    ammo_source: String,
    headset_source: String,
    ammo: Vec<Ammo>,
    headsets: Vec<Headset>,
}
#[derive(Deserialize)]
struct Ammo {
    name: String,
    caliber: String,
    damage: String,
    damage_total: Option<f32>,
    penetration: Option<f32>,
    speed: Option<f32>,
    accuracy_percent: Option<f32>,
    effective_distance: Option<f32>,
    max_headshot_distance: Option<f32>,
    subsonic: bool,
    fragmentation_percent: Option<f32>,
    recoil: Option<f32>,
    armor: [Option<u8>; 6],
    wiki: String,
}
#[derive(Deserialize)]
struct Headset {
    name: String,
    range_m: f32,
    ambience_rating: u8,
}

static SNAPSHOT: OnceLock<Result<Snapshot, String>> = OnceLock::new();
fn snapshot() -> Result<&'static Snapshot, &'static str> {
    SNAPSHOT
        .get_or_init(|| {
            serde_json::from_str(include_str!("../data/reference/stats.json"))
                .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(String::as_str)
}
#[derive(Default, PartialEq)]
enum Mode {
    #[default]
    AmmoTable,
    AmmoGraph,
    Headsets,
}
#[derive(Default)]
pub struct ReferenceView {
    mode: Mode,
    search: String,
    caliber: String,
    page: usize,
}

impl ReferenceView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let data = match snapshot() {
            Ok(data) => data,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        ui.heading("Ammo & headsets");
        ui.small(format!(
            "Offline snapshot {} · EFT Ammo site {} · {} ammunition types",
            data.retrieved_at.split('T').next().unwrap_or(""),
            data.site_version,
            data.ammo.len()
        ));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.mode, Mode::AmmoTable, "Ammo / armor table");
            ui.selectable_value(
                &mut self.mode,
                Mode::AmmoGraph,
                "Damage / penetration chart",
            );
            ui.selectable_value(&mut self.mode, Mode::Headsets, "Headset range / ambience");
        });
        ui.separator();
        if self.mode == Mode::Headsets {
            headsets(ui, data);
            return;
        }
        ui.hyperlink_to("Source: EFT Ammo / NoFoodAfterMidnight", &data.ammo_source);
        ui.small("Empty cells mean the source did not publish a value. Recoil and accuracy retain the source values. Armor scores are the source's 0–6 comparison ratings, not penetration probabilities or guaranteed shots to kill. Damage for multi-pellet rounds shows the pellet formula.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Search");
            if ui.text_edit_singleline(&mut self.search).changed() {
                self.page = 0;
            }
            let mut calibers: Vec<&str> = data.ammo.iter().map(|a| a.caliber.as_str()).collect();
            calibers.sort_unstable();
            calibers.dedup();
            let before = self.caliber.clone();
            egui::ComboBox::from_id_salt("ammo_caliber")
                .selected_text(if self.caliber.is_empty() {
                    "All calibers"
                } else {
                    &self.caliber
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.caliber, String::new(), "All calibers");
                    for caliber in calibers {
                        ui.selectable_value(&mut self.caliber, caliber.to_owned(), caliber);
                    }
                });
            if before != self.caliber {
                self.page = 0;
            }
        });
        let query = self.search.to_lowercase();
        let mut rows: Vec<&Ammo> = data
            .ammo
            .iter()
            .filter(|a| {
                (self.caliber.is_empty() || a.caliber == self.caliber)
                    && (query.is_empty()
                        || (a.name.to_lowercase().contains(&query)
                            || (query == "subsonic" && a.subsonic))
                        || a.caliber.to_lowercase().contains(&query))
            })
            .collect();
        rows.sort_by(|a, b| {
            a.caliber
                .cmp(&b.caliber)
                .then_with(|| {
                    b.penetration
                        .unwrap_or(-1.0)
                        .total_cmp(&a.penetration.unwrap_or(-1.0))
                })
                .then_with(|| a.name.cmp(&b.name))
        });
        if self.mode == Mode::AmmoGraph {
            ammo_graph(ui, &rows);
            return;
        }
        let pages = rows.len().div_ceil(30).max(1);
        self.page = self.page.min(pages - 1);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.page > 0, egui::Button::new("Previous"))
                .clicked()
            {
                self.page -= 1;
            }
            ui.label(format!(
                "Page {} / {} · {} rounds",
                self.page + 1,
                pages,
                rows.len()
            ));
            if ui
                .add_enabled(self.page + 1 < pages, egui::Button::new("Next"))
                .clicked()
            {
                self.page += 1;
            }
            for rating in 0..=6 {
                score(ui, Some(rating));
            }
            ui.small("0 low → 6 high armor effectiveness");
        });
        egui::ScrollArea::both()
            .id_salt("ammo_table_scroll")
            .show(ui, |ui| {
                egui::Grid::new("ammo_stats")
                    .striped(true)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        for label in [
                            "Round",
                            "Caliber",
                            "Damage",
                            "Pen",
                            "m/s",
                            "Frag %",
                            "Recoil",
                            "Accuracy %",
                            "Eff. m",
                            "HS m",
                            "Class 1",
                            "2",
                            "3",
                            "4",
                            "5",
                            "6",
                        ] {
                            ui.strong(label);
                        }
                        ui.end_row();
                        for ammo in rows.iter().skip(self.page * 30).take(30) {
                            ui.add_sized([185.0, 24.0], egui::Label::new(&ammo.name).wrap())
                                .on_hover_text(&ammo.wiki);
                            ui.label(&ammo.caliber);
                            ui.label(&ammo.damage);
                            ui.label(value(ammo.penetration));
                            ui.label(value(ammo.speed));
                            ui.label(value(ammo.fragmentation_percent));
                            ui.label(value(ammo.recoil));
                            ui.label(value(ammo.accuracy_percent));
                            ui.label(value(ammo.effective_distance));
                            ui.label(value(ammo.max_headshot_distance));
                            for rating in ammo.armor {
                                score(ui, rating);
                            }
                            ui.end_row();
                        }
                    });
            });
    }
}
fn value(value: Option<f32>) -> String {
    value
        .map(|n| format!("{n:.0}"))
        .unwrap_or_else(|| "—".into())
}
fn score(ui: &mut egui::Ui, rating: Option<u8>) {
    let colors = [
        egui::Color32::from_rgb(191, 96, 102),
        egui::Color32::from_rgb(202, 126, 107),
        egui::Color32::from_rgb(211, 155, 99),
        egui::Color32::from_rgb(214, 187, 116),
        egui::Color32::from_rgb(171, 195, 121),
        egui::Color32::from_rgb(127, 192, 141),
        egui::Color32::from_rgb(108, 182, 171),
    ];
    if let Some(rating) = rating {
        ui.label(
            egui::RichText::new(format!(" {rating} "))
                .background_color(colors[rating.min(6) as usize])
                .color(egui::Color32::BLACK),
        );
    } else {
        ui.label("—");
    }
}

fn ammo_graph(ui: &mut egui::Ui, rows: &[&Ammo]) {
    ui.label("Damage →  /  Penetration ↑   ·   Hover a point for details");
    ui.small("X uses total damage across all pellets. Select a caliber for a more useful scale; armor material, durability and distance are not simulated.");
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(200.0), 300.0),
        egui::Sense::hover(),
    );
    let plot = rect.shrink2(egui::vec2(38.0, 28.0));
    let painter = ui.painter_at(rect);
    let max_damage = rows
        .iter()
        .filter_map(|a| a.damage_total)
        .fold(1.0_f32, f32::max)
        * 1.05;
    let max_pen = rows
        .iter()
        .filter_map(|a| a.penetration)
        .fold(1.0_f32, f32::max)
        * 1.05;
    let color = ui.visuals().text_color();
    for tick in 0..=5 {
        let fraction = tick as f32 / 5.0;
        let x = egui::lerp(plot.x_range(), fraction);
        let y = egui::lerp(plot.y_range(), 1.0 - fraction);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
        painter.text(
            egui::pos2(x, plot.bottom() + 8.0),
            egui::Align2::CENTER_TOP,
            format!("{:.0}", max_damage * fraction),
            egui::FontId::proportional(11.0),
            color,
        );
        painter.text(
            egui::pos2(plot.left() - 7.0, y),
            egui::Align2::RIGHT_CENTER,
            format!("{:.0}", max_pen * fraction),
            egui::FontId::proportional(11.0),
            color,
        );
    }
    let mut hovered = None;
    let mut nearest = 10.0;
    for ammo in rows {
        if let (Some(damage), Some(pen)) = (ammo.damage_total, ammo.penetration) {
            let pos = egui::pos2(
                plot.left() + damage / max_damage * plot.width(),
                plot.bottom() - pen / max_pen * plot.height(),
            );
            painter.circle_filled(pos, 3.5, ui.visuals().selection.bg_fill);
            if let Some(pointer) = response.hover_pos() {
                let distance = pointer.distance(pos);
                if distance < nearest {
                    nearest = distance;
                    hovered = Some(*ammo);
                }
            }
        }
    }
    if let Some(ammo) = hovered {
        response.on_hover_text(format!(
            "{} / {}\nDamage {} · Pen {} · Speed {} m/s",
            ammo.name,
            ammo.caliber,
            ammo.damage,
            value(ammo.penetration),
            value(ammo.speed)
        ));
    }
}

fn headsets(ui: &mut egui::Ui, data: &Snapshot) {
    ui.hyperlink_to(
        "Source: EFT Ammo headset graphic / SheefGG reference",
        &data.headset_source,
    );
    ui.small("Approximate range from the source graphic, not a universal detection distance. The graphic is undated and has no patch/test details. Ambience is its 1–5 rating, NOT dB or percent; higher means more suppression. Its separate walking/running test uses different figures and is not mixed here.");
    egui::ScrollArea::both()
        .id_salt("headset_table")
        .show(ui, |ui| {
            egui::Grid::new("headset_stats")
                .striped(true)
                .spacing([16.0, 10.0])
                .show(ui, |ui| {
                    for title in [
                        "Headset",
                        "Approx. range (m)",
                        "Range comparison",
                        "Ambience / 5",
                        "Ambience comparison",
                    ] {
                        ui.strong(title);
                    }
                    ui.end_row();
                    for headset in &data.headsets {
                        ui.add_sized([220.0, 25.0], egui::Label::new(&headset.name).wrap());
                        ui.label(format!("≈ {:.0}", headset.range_m));
                        ui.add(egui::ProgressBar::new(headset.range_m / 80.0).desired_width(160.0));
                        ui.label(format!("{} / 5", headset.ambience_rating));
                        ui.add(
                            egui::ProgressBar::new(headset.ambience_rating as f32 / 5.0)
                                .desired_width(130.0),
                        );
                        ui.end_row();
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_snapshot_has_valid_ammo_and_headset_values() {
        let data = snapshot().unwrap();
        assert_eq!(data.ammo.len(), 190);
        assert_eq!(data.headsets.len(), 13);
        let mut keys = std::collections::HashSet::new();
        for ammo in &data.ammo {
            assert!(keys.insert((&ammo.caliber, &ammo.name)));
            assert!(!ammo.name.is_empty());
            assert!(ammo.armor.iter().flatten().all(|n| *n <= 6));
            for n in [
                ammo.damage_total,
                ammo.penetration,
                ammo.speed,
                ammo.fragmentation_percent,
            ]
            .into_iter()
            .flatten()
            {
                assert!(n.is_finite() && n >= 0.0);
            }
        }
        assert!(data
            .headsets
            .iter()
            .all(|h| h.range_m > 0.0 && (1..=5).contains(&h.ambience_rating)));
    }
    #[test]
    fn all_reference_views_render_in_both_themes_and_large_text() {
        let ctx = egui::Context::default();
        for dark in [true, false] {
            ctx.set_visuals(if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            ctx.style_mut(|style| {
                for font in style.text_styles.values_mut() {
                    font.size = 26.0;
                }
            });
            for mode in [Mode::AmmoTable, Mode::AmmoGraph, Mode::Headsets] {
                let mut view = ReferenceView {
                    mode,
                    ..Default::default()
                };
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(760.0, 760.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| view.show(ui));
                    },
                );
                assert!(!output.shapes.is_empty());
            }
        }
    }
}
