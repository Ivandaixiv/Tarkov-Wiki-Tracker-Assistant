use crate::model::{self, Entry, Kind, Profile, Status};
use eframe::egui;

struct CheckboxRow {
    changed: bool,
    #[cfg(test)]
    icon: egui::Rect,
    #[cfg(test)]
    label: egui::Rect,
}
fn wrapped_checkbox(
    ui: &mut egui::Ui,
    checked: &mut bool,
    text: &str,
    pending: Status,
) -> CheckboxRow {
    let width = ui.available_width().max(60.0);
    let pad = 5.0;
    let icon_size = ui.spacing().icon_width.max(16.0);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let galley = ui.fonts(|fonts| {
        fonts.layout(
            text.into(),
            font.clone(),
            egui::Color32::PLACEHOLDER,
            (width - icon_size - 3.0 * pad - 8.0).max(20.0),
        )
    });
    let height = (galley.size().y + 2.0 * pad).max(ui.spacing().interact_size.y + 2.0 * pad);
    let (rect, mut response) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *checked, text)
    });
    let icon = egui::Rect::from_min_size(
        rect.min + egui::vec2(pad, pad + (font.size - icon_size).max(0.0) / 2.0),
        egui::Vec2::splat(icon_size),
    );
    let label = egui::Rect::from_min_size(
        egui::pos2(icon.right() + 8.0, rect.top() + pad),
        galley.size(),
    );
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        if ui.clip_rect().contains_rect(icon.expand(1.0)) {
            ui.painter()
                .rect(icon, 3.0, visuals.bg_fill, visuals.bg_stroke);
            if *checked {
                ui.painter().add(egui::Shape::line(
                    vec![
                        egui::pos2(icon.left() + 3.0, icon.center().y),
                        egui::pos2(icon.center().x - 1.0, icon.bottom() - 3.0),
                        egui::pos2(icon.right() - 2.0, icon.top() + 3.0),
                    ],
                    egui::Stroke::new(
                        2.0_f32,
                        crate::theme::status_text(Status::Complete, ui.visuals().dark_mode),
                    ),
                ));
            }
        }
        ui.painter().galley(
            label.min,
            galley,
            crate::theme::status_text(
                if *checked { Status::Complete } else { pending },
                ui.visuals().dark_mode,
            ),
        );
    }
    CheckboxRow {
        changed: response.changed(),
        #[cfg(test)]
        icon,
        #[cfg(test)]
        label,
    }
}

fn details(ui: &mut egui::Ui, entry: &mut Entry, dirty: &mut bool) {
    if entry.kind == Kind::Mission {
        ui.horizontal_wrapped(|ui| {
            ui.label("Status");
            for status in [Status::Planned, Status::Active, Status::Complete] {
                *dirty |= ui
                    .selectable_value(
                        &mut entry.status,
                        status,
                        egui::RichText::new(format!("{status:?}"))
                            .color(crate::theme::status_text(status, ui.visuals().dark_mode)),
                    )
                    .changed();
            }
        });
    }
    if !entry.location.is_empty() {
        ui.label(format!("Location: {}", entry.location));
    }
    if !entry.source.is_empty() {
        ui.hyperlink_to("Wiki guide and source", &entry.source);
    }
    let pending = if entry.kind == Kind::Construction || entry.status == Status::Active {
        Status::Active
    } else {
        Status::Planned
    };
    for (index, objective) in entry.objectives.iter_mut().enumerate() {
        ui.push_id(("objective", index), |ui| {
            if let Some(quantity) = objective.quantity {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        crate::theme::status_text(
                            if objective.complete {
                                Status::Complete
                            } else {
                                pending
                            },
                            ui.visuals().dark_mode,
                        ),
                        egui::RichText::new(format!("{}/{}", objective.collected, quantity))
                            .strong(),
                    );
                    if ui
                        .add_enabled(objective.collected > 0, egui::Button::new("−"))
                        .on_hover_text("Subtract one")
                        .clicked()
                    {
                        objective.set_count(objective.collected.saturating_sub(1));
                        *dirty = true;
                    }
                    if ui
                        .add_enabled(objective.collected < quantity, egui::Button::new("+"))
                        .on_hover_text("Add one")
                        .clicked()
                    {
                        objective.set_count(objective.collected.saturating_add(1));
                        *dirty = true;
                    }
                    ui.label(&objective.text);
                });
            } else {
                *dirty |=
                    wrapped_checkbox(ui, &mut objective.complete, &objective.text, pending).changed;
            }
            if objective.found_in_raid {
                ui.label(
                    egui::RichText::new("Found in raid")
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            }
        });
    }
}

pub fn checklist(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    kind: Kind,
    search: &str,
    dirty: &mut bool,
    view: &mut MissionView,
    maps: &mut crate::map_viewer::MapViewer,
) {
    let query = search.to_lowercase();
    if kind == Kind::Mission {
        missions(ui, profile, &query, dirty, view, maps);
    } else {
        let (active, completed) = construction_sections(profile, &query);
        ui.heading(format!("Construction / {} stations", active.len()));
        construction_grid(ui, profile, &active, dirty, "active");
        ui.add_space(16.0);
        ui.heading(format!("Completed / {} stations", completed.len()));
        if completed.is_empty() {
            ui.small("Fully completed stations will appear here.");
        }
        construction_grid(ui, profile, &completed, dirty, "completed");
    }
}

type Station = (String, Vec<usize>);
const STATION_CARD_HEIGHT: f32 = 340.0;
fn construction_sections(profile: &Profile, query: &str) -> (Vec<Station>, Vec<Station>) {
    model::station_levels(profile)
        .into_iter()
        .filter(|(name, _)| name.to_lowercase().contains(query))
        .partition(|(_, indices)| {
            indices
                .iter()
                .any(|i| profile.entries[*i].status != Status::Complete)
        })
}
fn construction_grid(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    stations: &[Station],
    dirty: &mut bool,
    id: &str,
) -> Vec<egui::Rect> {
    let columns = if ui.available_width() >= 900.0 {
        3
    } else if ui.available_width() >= 580.0 {
        2
    } else {
        1
    };
    let width = (ui.available_width() - 16.0 * (columns - 1) as f32) / columns as f32;
    let mut bounds = Vec::new();
    if stations.is_empty() {
        return bounds;
    }
    let rows = stations.len().div_ceil(columns);
    let height = rows as f32 * STATION_CARD_HEIGHT + (rows - 1) as f32 * 16.0;
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    for (count, (name, indices)) in stations.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            area.min
                + egui::vec2(
                    (count % columns) as f32 * (width + 16.0),
                    (count / columns) as f32 * (STATION_CARD_HEIGHT + 16.0),
                ),
            egui::vec2(width, STATION_CARD_HEIGHT),
        );
        bounds.push(rect);
        let card_status = if indices
            .iter()
            .all(|i| profile.entries[*i].status == Status::Complete)
        {
            Status::Complete
        } else {
            Status::Active
        };
        ui.painter().rect(
            rect,
            5.0,
            crate::theme::status_fill(card_status, ui.visuals().dark_mode),
            crate::theme::status_stroke(card_status, ui.visuals().dark_mode),
        );
        let inner = rect.shrink(10.0);
        let mut card = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        card.set_clip_rect(inner.intersect(ui.clip_rect()));
        card.push_id(("station", id, name), |ui| {
            ui.heading(name);
            let current = indices
                .iter()
                .copied()
                .find(|i| profile.entries[*i].status != Status::Complete);
            if let Some(index) = current {
                ui.strong(&profile.entries[index].title);
                let mut complete = false;
                if wrapped_checkbox(ui, &mut complete, "Upgrade complete", Status::Active).changed {
                    profile.entries[index].status = Status::Complete;
                    *dirty = true;
                }
            } else {
                ui.strong("Max level");
            }
            egui::ScrollArea::vertical()
                .id_salt(("station_details", name))
                .max_height(ui.available_height().max(50.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                        .show(ui, |ui| {
                            ui.set_max_width(ui.available_width());
                            if let Some(index) = current {
                                details(ui, &mut profile.entries[index], dirty);
                            }
                            egui::CollapsingHeader::new("All levels / undo completion").show(
                                ui,
                                |ui| {
                                    for index in indices {
                                        let entry = &mut profile.entries[*index];
                                        let mut complete = entry.status == Status::Complete;
                                        if wrapped_checkbox(
                                            ui,
                                            &mut complete,
                                            &entry.title,
                                            Status::Active,
                                        )
                                        .changed
                                        {
                                            entry.status = if complete {
                                                Status::Complete
                                            } else {
                                                Status::Planned
                                            };
                                            *dirty = true;
                                        }
                                        if current.is_none() {
                                            egui::CollapsingHeader::new("Recipe")
                                                .id_salt(entry.id)
                                                .show(ui, |ui| {
                                                    details(ui, entry, dirty);
                                                });
                                        }
                                    }
                                },
                            );
                        });
                });
        });
    }
    bounds
}

#[derive(Default)]
pub struct MissionView {
    pub sort: model::MissionSort,
    portraits: crate::traders::TraderPortraits,
    focused: Option<u64>,
    closing: bool,
    profile_name: String,
    all: bool,
    trader: Option<String>,
    page: usize,
    query: String,
}

fn pager(ui: &mut egui::Ui, page: &mut usize, total: usize, size: usize) -> std::ops::Range<usize> {
    let pages = total.div_ceil(size).max(1);
    *page = (*page).min(pages - 1);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(*page > 0, egui::Button::new("Previous"))
            .clicked()
        {
            *page -= 1;
        }
        ui.label(format!(
            "Page {} / {} - {} missions",
            *page + 1,
            pages,
            total
        ));
        if ui
            .add_enabled(*page + 1 < pages, egui::Button::new("Next"))
            .clicked()
        {
            *page += 1;
        }
    });
    (*page * size)..((*page + 1) * size).min(total)
}

fn missions(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    query: &str,
    dirty: &mut bool,
    view: &mut MissionView,
    maps: &mut crate::map_viewer::MapViewer,
) {
    if view.profile_name != profile.name {
        view.profile_name = profile.name.clone();
        view.focused = None;
        view.page = 0;
    }
    if view.query != query {
        view.query = query.into();
        view.page = 0;
    }
    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(!view.all, "Traders / cards").clicked() {
            view.all = false;
            view.focused = None;
            view.trader = None;
            view.page = 0;
        }
        if ui
            .selectable_label(view.all, "All missions / list")
            .clicked()
        {
            view.focused = None;
            view.all = true;
            view.page = 0;
        }
        if view.trader.is_some() && !view.all && ui.button("Back to traders").clicked() {
            view.trader = None;
            view.page = 0;
        }
    });
    let mut groups = std::collections::BTreeMap::<String, Vec<usize>>::new();
    for (index, entry) in profile
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == Kind::Mission)
    {
        if !query.is_empty()
            && !entry.title.to_lowercase().contains(query)
            && !entry.trader.to_lowercase().contains(query)
            && !entry
                .objectives
                .iter()
                .any(|o| o.text.to_lowercase().contains(query))
        {
            continue;
        }
        groups
            .entry(if entry.trader.is_empty() {
                "Custom missions".into()
            } else {
                entry.trader.clone()
            })
            .or_default()
            .push(index);
    }
    let columns = if ui.available_width() >= 900.0 {
        3
    } else if ui.available_width() >= 580.0 {
        2
    } else {
        1
    };
    let width = (ui.available_width() - 16.0 * (columns - 1) as f32) / columns as f32;
    if !view.all && view.trader.is_none() {
        egui::Grid::new("trader_cards")
            .num_columns(columns)
            .spacing([16.0, 16.0])
            .show(ui, |ui| {
                for (count, (trader, indices)) in groups.iter().enumerate() {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(width);
                            let complete = indices
                                .iter()
                                .filter(|i| profile.entries[**i].status == Status::Complete)
                                .count();
                            let label =
                                format!("{}\n{} / {} complete", trader, complete, indices.len());
                            let status = if profile
                                .entries
                                .iter()
                                .filter(|entry| {
                                    entry.kind == Kind::Mission
                                        && (entry.trader == *trader
                                            || (entry.trader.is_empty()
                                                && trader == "Custom missions"))
                                })
                                .all(|entry| entry.status == Status::Complete)
                            {
                                Status::Complete
                            } else {
                                Status::Active
                            };
                            let button = if let Some(image) = view.portraits.image(ui.ctx(), trader)
                            {
                                egui::Button::image_and_text(image, label)
                            } else {
                                egui::Button::new(label)
                            };
                            if ui
                                .add_sized(
                                    egui::vec2(width, 110.0),
                                    button
                                        .fill(crate::theme::status_fill(
                                            status,
                                            ui.visuals().dark_mode,
                                        ))
                                        .stroke(crate::theme::status_stroke(
                                            status,
                                            ui.visuals().dark_mode,
                                        ))
                                        .wrap(),
                                )
                                .on_hover_text(format!(
                                    "Open this trader's missions. Portrait: {}",
                                    crate::traders::TraderPortraits::source(trader)
                                        .unwrap_or("custom trader")
                                ))
                                .clicked()
                            {
                                view.trader = Some(trader.clone());
                                view.focused = None;
                                view.page = 0;
                            }
                        },
                    );
                    if (count + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        return;
    }
    let mut indices: Vec<usize> = if view.all {
        groups.values().flatten().copied().collect()
    } else {
        groups
            .get(view.trader.as_deref().unwrap_or(""))
            .cloned()
            .unwrap_or_default()
    };
    if !view.all {
        ui.horizontal_wrapped(|ui| {
            ui.label("Sort missions");
            if ui
                .selectable_value(
                    &mut view.sort,
                    model::MissionSort::Unlock,
                    "Tier / unlock requirement",
                )
                .changed()
            {
                view.page = 0;
            }
            if ui
                .selectable_value(
                    &mut view.sort,
                    model::MissionSort::Alphabetical,
                    "Alphabetical",
                )
                .changed()
            {
                view.page = 0;
            }
        });
        ui.small("Tier = trader loyalty level. Unlock count = completed quests at that tier. Unspecified tiers follow known tiers; no requirement is inferred.");
    }
    model::sort_missions(
        profile,
        &mut indices,
        if view.all {
            model::MissionSort::Alphabetical
        } else {
            view.sort
        },
    );
    if !view.all {
        ui.heading(view.trader.as_deref().unwrap_or("Missions"));
    }
    let range = pager(
        ui,
        &mut view.page,
        indices.len(),
        if view.all { 50 } else { 18 },
    );
    if view.all {
        for &index in &indices[range] {
            let entry = &mut profile.entries[index];
            egui::CollapsingHeader::new(
                egui::RichText::new(format!(
                    "{} / {} - {:?}",
                    entry.trader, entry.title, entry.status
                ))
                .color(crate::theme::status_text(
                    entry.status,
                    ui.visuals().dark_mode,
                )),
            )
            .id_salt(entry.id)
            .show(ui, |ui| {
                mission_details(ui, entry, dirty, maps);
            });
        }
    } else {
        if let Some(id) = view.focused {
            if indices.iter().any(|i| profile.entries[*i].id == id) {
                focus_panel(ui, profile, &indices[range], dirty, view, maps);
                return;
            }
            view.focused = None;
        }
        ui.ctx()
            .animate_bool_with_time(egui::Id::new("mission_focus_fade"), false, 0.0);
        egui::Grid::new("mission_cards")
            .num_columns(columns)
            .spacing([16.0, 16.0])
            .show(ui, |ui| {
                for (count, &index) in indices[range].iter().enumerate() {
                    let entry = &profile.entries[index];
                    let label = format!(
                        "{}\n{}\n{:?} - {} / {} objectives\nOpen mission",
                        entry.title,
                        tier_label(entry),
                        entry.status,
                        entry.objectives.iter().filter(|o| o.complete).count(),
                        entry.objectives.len()
                    );
                    let response = ui
                        .push_id(entry.id, |ui| {
                            ui.add_sized(
                                egui::vec2(width, 160.0),
                                egui::Button::new(label)
                                    .fill(crate::theme::status_fill(
                                        entry.status,
                                        ui.visuals().dark_mode,
                                    ))
                                    .stroke(crate::theme::status_stroke(
                                        entry.status,
                                        ui.visuals().dark_mode,
                                    ))
                                    .wrap(),
                            )
                        })
                        .inner;
                    if response.clicked() {
                        view.focused = Some(entry.id);
                        view.closing = false;
                    }
                    if (count + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
    }
}

fn tier_label(entry: &Entry) -> String {
    match entry.tier {
        Some(tier) => format!(
            "Tier {} / {}",
            tier,
            entry
                .unlock_order
                .map(|n| format!("{n} LL quests completed"))
                .unwrap_or_else(|| "no LL quest count listed".into())
        ),
        None => "Tier unspecified".into(),
    }
}

fn focus_panel(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    indices: &[usize],
    dirty: &mut bool,
    view: &mut MissionView,
    maps: &mut crate::map_viewer::MapViewer,
) {
    let progress =
        ui.ctx()
            .animate_bool_with_time(egui::Id::new("mission_focus_fade"), !view.closing, 0.16);
    if view.closing && progress <= 0.001 {
        view.focused = None;
        view.closing = false;
        ui.ctx().request_repaint();
        return;
    }
    if ui.button("Back to mission cards").clicked() {
        view.closing = true;
    }
    let id = view.focused.unwrap_or(0);
    let Some(index) = profile.entries.iter().position(|entry| entry.id == id) else {
        view.focused = None;
        return;
    };
    let width = ui.available_width();
    let sidebar = (width * 0.3).clamp(180.0, 280.0);
    let height = (ui.ctx().screen_rect().height() * 0.6).max(260.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(sidebar, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(sidebar);
                ui.strong("Other missions");
                egui::ScrollArea::vertical()
                    .id_salt("focus_mission_list")
                    .max_height(height)
                    .show(ui, |ui| {
                        for &other in indices {
                            let entry = &profile.entries[other];
                            if ui
                                .add_sized(
                                    egui::vec2(sidebar - 12.0, 50.0),
                                    egui::Button::new(format!(
                                        "{}\n{:?}",
                                        entry.title, entry.status
                                    ))
                                    .fill(crate::theme::status_fill(
                                        entry.status,
                                        ui.visuals().dark_mode,
                                    ))
                                    .stroke(crate::theme::status_stroke(
                                        entry.status,
                                        ui.visuals().dark_mode,
                                    ))
                                    .selected(entry.id == id)
                                    .wrap(),
                                )
                                .clicked()
                                && view.focused != Some(entry.id)
                            {
                                view.focused = Some(entry.id);
                                view.closing = false;
                                ui.ctx().animate_bool_with_time(
                                    egui::Id::new("mission_focus_fade"),
                                    false,
                                    0.0,
                                );
                                ui.ctx().request_repaint();
                            }
                        }
                    });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2((width - sidebar - 16.0).max(150.0), height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_opacity(progress);
                ui.add_space(10.0 * (1.0 - progress));
                egui::Frame::group(ui.style())
                    .fill(crate::theme::status_fill(
                        profile.entries[index].status,
                        ui.visuals().dark_mode,
                    ))
                    .stroke(crate::theme::status_stroke(
                        profile.entries[index].status,
                        ui.visuals().dark_mode,
                    ))
                    .show(ui, |ui| {
                        ui.set_width((width - sidebar - 40.0).max(120.0));
                        let entry = &mut profile.entries[index];
                        ui.heading(&entry.title);
                        ui.label(tier_label(entry));
                        egui::ScrollArea::vertical()
                            .id_salt(("focused_mission", entry.id))
                            .max_height(height)
                            .show(ui, |ui| {
                                mission_details(ui, entry, dirty, maps);
                            });
                    });
            },
        );
    });
}

fn mission_details(
    ui: &mut egui::Ui,
    entry: &mut Entry,
    dirty: &mut bool,
    maps: &mut crate::map_viewer::MapViewer,
) {
    if ui.button("Open built-in map").clicked() {
        maps.open(entry);
    }
    details(ui, entry, dirty);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trader_cards_mission_cards_and_all_list_render_at_supported_sizes() {
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        let ctx = egui::Context::default();
        let mut maps = crate::map_viewer::MapViewer::default();
        for width in [760.0, 1080.0] {
            for text_size in [16.0, 26.0] {
                ctx.style_mut(|style| {
                    for font in style.text_styles.values_mut() {
                        font.size = text_size;
                    }
                });
                for (all, trader, focused) in [
                    (false, None, false),
                    (false, Some("Prapor".to_string()), false),
                    (false, Some("Prapor".to_string()), true),
                    (true, None, false),
                ] {
                    let mut view = MissionView {
                        all,
                        trader,
                        profile_name: state.profiles[0].name.clone(),
                        focused: if focused {
                            state.profiles[0]
                                .entries
                                .iter()
                                .find(|e| e.trader == "Prapor")
                                .map(|e| e.id)
                        } else {
                            None
                        },
                        ..Default::default()
                    };
                    let mut dirty = false;
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 760.0),
                            )),
                            ..Default::default()
                        },
                        |ctx| {
                            egui::CentralPanel::default().show(ctx, |ui| {
                                egui::ScrollArea::both().show(ui, |ui| {
                                    checklist(
                                        ui,
                                        &mut state.profiles[0],
                                        Kind::Mission,
                                        "",
                                        &mut dirty,
                                        &mut view,
                                        &mut maps,
                                    );
                                });
                            });
                        },
                    );
                    assert!(!output.shapes.is_empty());
                    assert!(!dirty, "Rendering must not modify user progress");
                }
            }
        }
    }
    #[test]
    fn clicking_trader_card_title_opens_its_missions() {
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        let ctx = egui::Context::default();
        let mut view = MissionView::default();
        let mut maps = crate::map_viewer::MapViewer::default();
        let mut dirty = false;
        let mut draw = |events: Vec<egui::Event>, view: &mut MissionView| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 760.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        checklist(
                            ui,
                            &mut state.profiles[0],
                            Kind::Mission,
                            "",
                            &mut dirty,
                            view,
                            &mut maps,
                        );
                    });
                },
            )
        };
        let output = draw(vec![], &mut view);
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text().contains("BTR Driver") => {
                    Some(text.pos + egui::vec2(8.0, 8.0))
                }
                _ => None,
            })
            .expect("trader card title");
        draw(
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            &mut view,
        );
        draw(
            vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            &mut view,
        );
        assert_eq!(view.trader.as_deref(), Some("BTR Driver"));
        assert!(!dirty);
    }
    #[test]
    fn construction_cards_have_fixed_nonoverlapping_bounds_and_completed_stations_move_sections() {
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        let profile = &mut state.profiles[0];
        for entry in profile
            .entries
            .iter_mut()
            .filter(|entry| entry.location == "Workbench")
        {
            entry.status = Status::Complete;
        }
        let (active, completed) = construction_sections(profile, "");
        assert!(!active.iter().any(|(name, _)| name == "Workbench"));
        assert!(completed.iter().any(|(name, _)| name == "Workbench"));
        let ctx = egui::Context::default();
        for width in [760.0, 1080.0] {
            ctx.style_mut(|style| {
                for font in style.text_styles.values_mut() {
                    font.size = 26.0;
                }
            });
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let mut dirty = false;
                        let rects =
                            construction_grid(ui, profile, &active, &mut dirty, "test_active");
                        assert_eq!(rects.len(), active.len());
                        for (index, rect) in rects.iter().enumerate() {
                            assert_eq!(rect.height(), STATION_CARD_HEIGHT);
                            assert!(!rects[..index].iter().any(|other| other.intersects(*rect)));
                        }
                        assert!(!dirty);
                    });
                },
            );
        }
        let index = completed
            .iter()
            .find(|(name, _)| name == "Workbench")
            .unwrap()
            .1[0];
        profile.entries[index].status = Status::Planned;
        assert!(construction_sections(profile, "")
            .0
            .iter()
            .any(|(name, _)| name == "Workbench"));
    }
    #[test]
    fn scrolling_checkbox_icons_and_wrapped_labels_stay_within_the_viewport_width() {
        let ctx = egui::Context::default();
        for width in [260.0, 320.0] {
            ctx.style_mut(|style| {
                for font in style.text_styles.values_mut() {
                    font.size = 26.0;
                }
                style.spacing.interact_size.y = 32.0;
                style.spacing.button_padding = egui::vec2(12.0, 7.0);
            });
            let _=ctx.run(egui::RawInput {screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(760.0,760.0))),..Default::default()},|ctx| {
                egui::CentralPanel::default().show(ctx,|ui| {
                    ui.set_width(width);
                    egui::ScrollArea::vertical().id_salt(("checkbox_bounds",width.to_bits())).max_height(160.0).auto_shrink([false,false]).show(ui,|ui| {
                        egui::Frame::none().inner_margin(egui::Margin::symmetric(6.0,4.0)).show(ui,|ui| {
                            let clip=ui.clip_rect();let mut value=false;
                            let row=wrapped_checkbox(ui,&mut value,"Find the required components and complete this long construction requirement before starting the next upgrade.",Status::Active);
                            assert!(clip.contains_rect(row.icon),"Checkbox icon clipped: {:?} / {:?}",row.icon,clip);
                            assert!(row.label.left()>=row.icon.right());
                            assert!(row.label.right()<=clip.right()+0.5,"Checkbox label exceeds viewport");
                            assert!(!row.changed);
                        });
                    });
                });
            });
        }
    }
    #[test]
    fn a_checkbox_at_a_scroll_boundary_is_not_painted_as_a_cut_off_square() {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| {
            for font in style.text_styles.values_mut() {
                font.size = 26.0;
            }
        });
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(760.0, 760.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.set_clip_rect(egui::Rect::from_min_max(
                        egui::pos2(0.0, 26.0),
                        egui::pos2(760.0, 180.0),
                    ));
                    let mut checked = true;
                    wrapped_checkbox(
                        ui,
                        &mut checked,
                        "A long construction requirement at a partial scroll boundary",
                        Status::Active,
                    );
                });
            },
        );
        assert!(!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Rect(rect) if (rect.rect.width()-16.0).abs()<0.1&&(rect.rect.height()-16.0).abs()<0.1)),"Partial checkbox icons must be omitted rather than cut in half");
    }
}
