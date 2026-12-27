use eframe::egui;
use serde::Deserialize;
use std::sync::OnceLock;
#[path = "ammo_chart.rs"]
mod chart;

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
            let mut data: Snapshot =
                serde_json::from_str(include_str!("../data/reference/stats.json"))
                    .map_err(|error| error.to_string())?;
            data.ammo.sort_by(|a, b| {
                a.caliber
                    .cmp(&b.caliber)
                    .then_with(|| {
                        b.penetration
                            .unwrap_or(-1.0)
                            .total_cmp(&a.penetration.unwrap_or(-1.0))
                    })
                    .then_with(|| a.name.cmp(&b.name))
            });
            Ok(data)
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
    last_query: String,
    indexed: bool,
    matching: Vec<usize>,
    caliber_counts: std::collections::BTreeMap<String, usize>,
    browsing: bool,
    chart: chart::AmmoChart,
    caliber: String,
    page: usize,
}

impl ReferenceView {
    pub fn show(&mut self, ui: &mut egui::Ui, search: &str) {
        let data = match snapshot() {
            Ok(data) => data,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        if !self.indexed || self.last_query != search {
            self.indexed = true;
            self.last_query = search.into();
            self.page = 0;
            self.matching.clear();
            self.caliber_counts.clear();
            let query = search.to_lowercase();
            for (index, ammo) in data.ammo.iter().enumerate() {
                if ammo_matches(ammo, &query) {
                    self.matching.push(index);
                    *self.caliber_counts.entry(ammo.caliber.clone()).or_default() += 1;
                }
            }
        }
        ui.heading("Ammo & headsets");
        ui.small(format!(
            "Offline snapshot {} · EFT Ammo site {} · {} ammunition types",
            data.retrieved_at.split('T').next().unwrap_or(""),
            data.site_version,
            data.ammo.len()
        ));
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (Mode::AmmoTable, "Ammo / armor table"),
                (Mode::AmmoGraph, "Damage / penetration chart"),
                (Mode::Headsets, "Headset range / ambience"),
            ] {
                if ui
                    .add(egui::Button::new(label).selected(self.mode == mode))
                    .clicked()
                {
                    self.mode = mode;
                }
            }
        });
        ui.separator();
        if self.mode == Mode::Headsets {
            headsets(ui, data, search);
            return;
        }
        ui.hyperlink_to("Source: EFT Ammo / NoFoodAfterMidnight", &data.ammo_source);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Button::new("All calibers")
                        .selected(self.browsing && self.caliber.is_empty()),
                )
                .clicked()
            {
                self.browsing = true;
                self.caliber.clear();
                self.page = 0;
            }
            if self.browsing && ui.button("Caliber menu").clicked() {
                self.browsing = false;
                self.page = 0;
            }
            if self.browsing && !self.caliber.is_empty() {
                ui.strong(&self.caliber);
            }
        });
        if !self.browsing {
            self.caliber_menu(ui);
            return;
        }
        ui.small("Empty cells mean the source did not publish a value. Recoil and accuracy retain the source values. Armor scores are the source's 0–6 comparison ratings, not penetration probabilities or guaranteed shots to kill. Damage for multi-pellet rounds shows the pellet formula.");
        let rows: Vec<&Ammo> = self
            .matching
            .iter()
            .map(|i| &data.ammo[*i])
            .filter(|ammo| self.caliber.is_empty() || ammo.caliber == self.caliber)
            .collect();
        if self.mode == Mode::AmmoGraph {
            self.chart.show(ui, &rows);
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
impl ReferenceView {
    fn caliber_menu(&mut self, ui: &mut egui::Ui) {
        ui.label(format!(
            "Choose a caliber · {} matching groups",
            self.caliber_counts.len()
        ));
        let columns = (((ui.available_width() + 8.0) / 168.0).floor() as usize).clamp(1, 6);
        let width = (ui.available_width() - 8.0 * (columns - 1) as f32) / columns as f32;
        egui::ScrollArea::vertical()
            .id_salt("caliber_menu_scroll")
            .show(ui, |ui| {
                egui::Grid::new("caliber_cards")
                    .num_columns(columns)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        for (index, (caliber, count)) in self.caliber_counts.iter().enumerate() {
                            if ui
                                .add_sized(
                                    [width, 66.0],
                                    egui::Button::new(format!("{caliber}\n{count} rounds")).wrap(),
                                )
                                .clicked()
                            {
                                self.caliber = caliber.clone();
                                self.browsing = true;
                                self.page = 0;
                            }
                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
    }
}

fn ammo_matches(ammo: &Ammo, query: &str) -> bool {
    if query.is_empty()
        || ammo.name.to_lowercase().contains(query)
        || ammo.caliber.to_lowercase().contains(query)
        || (query == "subsonic" && ammo.subsonic)
    {
        return true;
    }
    let compact: String = query.chars().filter(|c| c.is_alphanumeric()).collect();
    !compact.is_empty()
        && [ammo.name.as_str(), ammo.caliber.as_str()]
            .iter()
            .any(|text| {
                text.to_lowercase()
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
                    .contains(&compact)
            })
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

fn headsets(ui: &mut egui::Ui, data: &Snapshot, search: &str) {
    let query = search.to_lowercase();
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
                    for headset in data
                        .headsets
                        .iter()
                        .filter(|h| h.name.to_lowercase().contains(&query))
                    {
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
            ctx.set_visuals(crate::theme::visuals(dark));
            ctx.style_mut(|style| {
                for font in style.text_styles.values_mut() {
                    font.size = 26.0;
                }
            });
            for mode in [Mode::AmmoTable, Mode::AmmoGraph, Mode::Headsets] {
                let mut view = ReferenceView {
                    mode,
                    browsing: true,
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
                        egui::CentralPanel::default().show(ctx, |ui| view.show(ui, ""));
                    },
                );
                assert!(!output.shapes.is_empty());
            }
        }
    }
    #[test]
    fn caliber_cards_open_on_card_text_and_search_handles_short_caliber_names() {
        let data = snapshot().unwrap();
        let ammo = data
            .ammo
            .iter()
            .find(|a| a.caliber.contains("5.45"))
            .unwrap();
        assert!(ammo_matches(ammo, "545"));
        assert!(ammo_matches(ammo, "5.45"));
        let ctx = egui::Context::default();
        let mut view = ReferenceView::default();
        let draw = |view: &mut ReferenceView, events: Vec<egui::Event>| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(760.0, 760.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| view.show(ui, ""));
                },
            )
        };
        let output = draw(&mut view, vec![]);
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text().contains("12 Gauge Shot") => {
                    Some(text.pos + egui::vec2(8.0, 8.0))
                }
                _ => None,
            })
            .expect("caliber card title");
        draw(
            &mut view,
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        draw(
            &mut view,
            vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
        assert!(view.browsing);
        assert_eq!(view.caliber, "12 Gauge Shot");
    }
}
