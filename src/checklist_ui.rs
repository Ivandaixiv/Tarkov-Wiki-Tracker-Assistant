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

fn choose_mission_status(entry: &mut Entry, status: Status) {
    if status == Status::Unmarked {
        entry.status = Status::Unmarked;
    } else {
        entry.toggle_status(status);
    }
}
fn details(
    ui: &mut egui::Ui,
    entry: &mut Entry,
    dirty: &mut bool,
    mut map_context: Option<(&mut crate::map_viewer::MapViewer, egui::Rect)>,
) {
    if entry.kind == Kind::Mission {
        ui.horizontal_wrapped(|ui| {
            if let Some((maps, bounds)) = &mut map_context {
                if ui.button("Map").clicked() {
                    maps.open_in(entry, *bounds);
                }
            }
            ui.label("Status");
            egui::ComboBox::from_id_salt(("mission_status", entry.id))
                .selected_text(match entry.status {
                    Status::Unmarked => "Available",
                    Status::Active => "Active",
                    Status::Complete => "Complete",
                })
                .show_ui(ui, |ui| {
                    for (status, label) in [
                        (Status::Unmarked, "Available"),
                        (Status::Active, "Active"),
                        (Status::Complete, "Complete"),
                    ] {
                        if ui.selectable_label(entry.status == status, label).clicked() {
                            choose_mission_status(entry, status);
                            *dirty = true;
                            ui.ctx().request_repaint();
                        }
                    }
                });
            if !entry.source.is_empty()
                && ui
                    .add(egui::Button::new(
                        egui::RichText::new("Wiki guide").color(ui.visuals().hyperlink_color),
                    ))
                    .on_hover_text("Open source guide")
                    .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&entry.source));
            }
        });
        if !entry.location.is_empty() {
            ui.small(format!("Location: {}", entry.location));
        }
        let done = entry.objectives.iter().filter(|o| o.complete).count();
        ui.add_space(8.0);
        ui.strong("OBJECTIVES");
        ui.add(
            egui::ProgressBar::new(done as f32 / entry.objectives.len().max(1) as f32)
                .text(format!("{done} / {} objectives", entry.objectives.len())),
        );
        ui.add_space(6.0);
    } else {
        if !entry.location.is_empty() {
            ui.label(format!("Location: {}", entry.location));
        }
        if !entry.source.is_empty() {
            ui.hyperlink_to("Wiki guide and source", &entry.source);
        }
    }
    objective_checklist(ui, entry, dirty);
    if !entry.archived_objectives.is_empty() {
        ui.add_space(8.0);
        ui.collapsing("Previous objective progress (source changed)",|ui| {
            ui.small("Updated objectives above may need review. Prior progress is retained here; mission status was not changed.");
            for objective in &entry.archived_objectives {
                ui.label(format!("{} - {}",if objective.complete {"Complete"}else{"Incomplete"},objective.text));
                if let Some(target)=objective.quantity {ui.small(format!("Saved count: {}/{target}",objective.collected));}
            }
        });
    }
}

pub fn objective_checklist(ui: &mut egui::Ui, entry: &mut Entry, dirty: &mut bool) {
    let pending = if entry.kind == Kind::Construction || entry.status == Status::Active {
        Status::Active
    } else {
        Status::Unmarked
    };
    for (index, objective) in entry.objectives.iter_mut().enumerate() {
        ui.push_id(("objective", index), |ui| {
            if entry.kind == Kind::Mission && index > 0 {
                ui.separator();
            }
            ui.add_space(3.0);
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
        if !ui.is_rect_visible(rect) {
            continue;
        }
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
                                details(ui, &mut profile.entries[index], dirty, None);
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
                                                Status::Unmarked
                                            };
                                            *dirty = true;
                                        }
                                        if current.is_none() {
                                            egui::CollapsingHeader::new("Recipe")
                                                .id_salt(entry.id)
                                                .show(ui, |ui| {
                                                    details(ui, entry, dirty, None);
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
struct MissionIndex {
    len: usize,
    texts: Vec<String>,
    traders: std::collections::BTreeMap<String, Vec<usize>>,
    all: Vec<usize>,
}
impl MissionIndex {
    fn build(profile: &Profile) -> Self {
        let mut result = Self {
            len: profile.entries.len(),
            texts: vec![String::new(); profile.entries.len()],
            ..Default::default()
        };
        for (index, entry) in profile
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == Kind::Mission)
        {
            let trader = if entry.trader.is_empty() {
                "Custom missions"
            } else {
                &entry.trader
            };
            let mut text = format!("{} {} {}", entry.title, trader, entry.location).to_lowercase();
            for objective in &entry.objectives {
                text.push(' ');
                text.push_str(&objective.text.to_lowercase());
            }
            result.texts[index] = text;
            result.all.push(index);
            result.traders.entry(trader.into()).or_default().push(index);
        }
        result
    }
}
#[derive(Default)]
pub struct MissionView {
    pub search_requested: bool,
    pub requested_profile: Option<String>,
    pub sort: model::MissionSort,
    portraits: crate::traders::TraderPortraits,
    all: bool,
    trader: Option<String>,
    focused: Option<u64>,
    profile_name: String,
    page: usize,
    active_page: usize,
    completed_page: usize,
    show_completed: bool,
    collapsed_tiers: std::collections::BTreeSet<TierKey>,
    collapse_scope: Option<(String, Option<String>)>,
    reset_menu_scroll: bool,
    query: String,
    index: Option<std::sync::Arc<MissionIndex>>,
    matches: std::sync::Arc<Vec<bool>>,
    ordered: std::sync::Arc<Vec<usize>>,
    order_key: Option<(bool, Option<String>, model::MissionSort)>,
}
impl MissionView {
    pub fn is_home(&self) -> bool {
        !self.all && self.trader.is_none()
    }
    pub fn home(&mut self) {
        self.all = false;
        self.trader = None;
        self.focused = None;
        self.page = 0;
        self.active_page = 0;
        self.completed_page = 0;
        self.show_completed = false;
        self.reset_menu_scroll = true;
    }
    pub fn invalidate(&mut self) {
        self.index = None;
        self.order_key = None;
        self.focused = None;
        self.page = 0;
        self.active_page = 0;
        self.completed_page = 0;
    }
    fn prepare(&mut self, profile: &Profile, query: &str) {
        if self.profile_name != profile.name
            || self
                .index
                .as_ref()
                .map_or(true, |index| index.len != profile.entries.len())
        {
            self.invalidate();
            self.profile_name = profile.name.clone();
            self.index = Some(std::sync::Arc::new(MissionIndex::build(profile)));
            self.matches = Default::default();
        }
        let index = self.index.as_ref().unwrap();
        if self
            .trader
            .as_ref()
            .is_some_and(|name| !index.traders.contains_key(name))
        {
            self.trader = None;
            self.focused = None;
            self.order_key = None;
        }
        let scope = (profile.name.clone(), self.trader.clone());
        if self.collapse_scope.as_ref() != Some(&scope) {
            self.collapsed_tiers.clear();
            self.collapse_scope = Some(scope);
        }
        if self.query != query || self.matches.len() != index.len {
            self.query = query.into();
            self.matches = std::sync::Arc::new(
                index
                    .texts
                    .iter()
                    .enumerate()
                    .map(|(i, text)| {
                        profile.entries[i].kind == Kind::Mission
                            && (query.is_empty() || text.contains(query))
                    })
                    .collect(),
            );
            self.order_key = None;
            self.page = 0;
            self.active_page = 0;
            self.completed_page = 0;
        }
    }
    fn order(&mut self, profile: &Profile) -> std::sync::Arc<Vec<usize>> {
        let key = (self.all, self.trader.clone(), self.sort);
        if self.order_key.as_ref() != Some(&key) {
            let index = self.index.as_ref().unwrap();
            let base = if self.all {
                &index.all
            } else {
                index
                    .traders
                    .get(self.trader.as_deref().unwrap_or(""))
                    .unwrap_or(&index.all)
            };
            let mut indices: Vec<usize> =
                base.iter().copied().filter(|i| self.matches[*i]).collect();
            model::sort_missions(
                profile,
                &mut indices,
                if self.all {
                    model::MissionSort::Alphabetical
                } else {
                    self.sort
                },
            );
            self.ordered = std::sync::Arc::new(indices);
            self.order_key = Some(key);
        }
        self.ordered.clone()
    }
}
struct Sections {
    active: Vec<usize>,
    pending: Vec<usize>,
    completed: Vec<usize>,
}
fn sections(profile: &Profile, indices: &[usize]) -> Sections {
    let mut result = Sections {
        active: Vec::new(),
        pending: Vec::new(),
        completed: Vec::new(),
    };
    for &index in indices {
        match profile.entries[index].status {
            Status::Active => result.active.push(index),
            Status::Complete => result.completed.push(index),
            Status::Unmarked => result.pending.push(index),
        }
    }
    result
}
fn pager(ui: &mut egui::Ui, page: &mut usize, total: usize, size: usize) -> std::ops::Range<usize> {
    if total <= size {
        *page = 0;
        return 0..total;
    }
    let pages = total.div_ceil(size);
    *page = (*page).min(pages - 1);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(*page > 0, egui::Button::new("Previous"))
            .clicked()
        {
            *page -= 1;
        }
        ui.label(format!("{} / {}", *page + 1, pages));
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
    view.prepare(profile, query);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(egui::Button::new("Traders").selected(!view.all && view.trader.is_none()))
            .clicked()
        {
            view.all = false;
            view.trader = None;
            view.focused = None;
        }
        if ui
            .add(egui::Button::new("All missions").selected(view.all))
            .clicked()
        {
            view.all = true;
            view.focused = None;
        }
        if !view.all && view.trader.is_none() {
            ui.menu_button(format!("Mode: {}", profile.name), |ui| {
                for name in ["PvP", "PvE"] {
                    if ui.selectable_label(profile.name == name, name).clicked() {
                        view.requested_profile = Some(name.into());
                        ui.close_menu();
                    }
                }
            });
        }
        if ui.button("Search").clicked() {
            view.search_requested = true;
        }
        if !view.all && view.trader.is_some() {
            ui.separator();
            ui.strong(view.trader.as_deref().unwrap_or(""));
            ui.label("Sort");
            ui.selectable_value(
                &mut view.sort,
                model::MissionSort::Unlock,
                "Tier / unlock order",
            );
            ui.selectable_value(
                &mut view.sort,
                model::MissionSort::Alphabetical,
                "Alphabetical",
            );
        }
    });
    if !view.all && view.trader.is_none() {
        trader_cards(ui, profile, view);
        return;
    }
    if !view.all {
        trader_strip(ui, view);
    }
    view.prepare(profile, query);
    let ordered = view.order(profile);
    let groups = sections(profile, &ordered);
    if view.all {
        egui::ScrollArea::vertical()
            .id_salt("all_missions")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if !groups.active.is_empty() {
                    ui.strong(format!("Active ({})", groups.active.len()));
                    let range = pager(ui, &mut view.active_page, groups.active.len(), 50);
                    inline_missions(ui, profile, &groups.active[range], dirty, maps);
                }
                ui.strong(format!("Missions ({})", groups.pending.len()));
                let range = pager(ui, &mut view.page, groups.pending.len(), 50);
                inline_missions(ui, profile, &groups.pending[range], dirty, maps);
                if ui
                    .button(format!(
                        "{} Completed ({})",
                        if view.show_completed { "▾" } else { "▸" },
                        groups.completed.len()
                    ))
                    .clicked()
                {
                    view.show_completed = !view.show_completed;
                    ui.ctx().request_repaint();
                }
                if view.show_completed {
                    let range = pager(ui, &mut view.completed_page, groups.completed.len(), 50);
                    inline_missions(ui, profile, &groups.completed[range], dirty, maps);
                }
            });
        return;
    }
    if !ordered
        .iter()
        .any(|i| Some(profile.entries[*i].id) == view.focused)
    {
        view.focused = groups
            .active
            .first()
            .or(groups.pending.first())
            .or(groups.completed.first())
            .map(|i| profile.entries[*i].id);
        if groups.active.is_empty() && groups.pending.is_empty() {
            view.show_completed = true;
        }
    }
    split_missions(ui, profile, &groups, dirty, view, maps);
}
fn trader_strip(ui: &mut egui::Ui, view: &mut MissionView) {
    let mut names: Vec<String> = view
        .index
        .as_ref()
        .unwrap()
        .traders
        .keys()
        .cloned()
        .collect();
    let order = [
        "Prapor",
        "Therapist",
        "Fence",
        "Skier",
        "Peacekeeper",
        "Mechanic",
        "Ragman",
        "Jaeger",
        "Ref",
    ];
    names.sort_by_key(|n| order.iter().position(|v| v == n).unwrap_or(100));
    egui::ScrollArea::horizontal()
        .id_salt("trader_portrait_strip")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for name in names {
                    let selected = view.trader.as_deref() == Some(name.as_str());
                    let button = if let Some(image) = view.portraits.image(ui.ctx(), &name) {
                        egui::Button::image_and_text(image.max_size(egui::vec2(40.0, 48.0)), &name)
                    } else {
                        egui::Button::new(&name)
                    };
                    if ui
                        .add_sized([130.0, 58.0], button.selected(selected))
                        .clicked()
                        && !selected
                    {
                        view.trader = Some(name);
                        view.focused = None;
                        view.show_completed = false;
                    }
                }
            });
        });
    ui.add_space(8.0);
}
fn is_regular_trader(name: &str) -> bool {
    matches!(
        name,
        "Prapor"
            | "Therapist"
            | "Fence"
            | "Skier"
            | "Peacekeeper"
            | "Mechanic"
            | "Ragman"
            | "Jaeger"
            | "Ref"
    )
}
fn trader_cards(ui: &mut egui::Ui, profile: &Profile, view: &mut MissionView) {
    let index = view.index.as_ref().unwrap().clone();
    let matches = view.matches.clone();
    let columns = if ui.available_width() >= 900.0 {
        3
    } else if ui.available_width() >= 580.0 {
        2
    } else {
        1
    };
    let width = (ui.available_width() - 16.0 * (columns - 1) as f32) / columns as f32;
    let mut scroll = egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("trader_menu_scroll");
    if std::mem::take(&mut view.reset_menu_scroll) {
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    scroll.show(ui, |ui| {
        for (regular, heading) in [(true, "Traders"), (false, "Others")] {
            let groups: Vec<_> = index
                .traders
                .iter()
                .filter(|(name, indices)| {
                    is_regular_trader(name) == regular && indices.iter().any(|i| matches[*i])
                })
                .collect();
            if groups.is_empty() {
                continue;
            }
            ui.heading(heading);
            egui::Grid::new(("contact_cards", regular))
                .num_columns(columns)
                .spacing([16.0, 16.0])
                .show(ui, |ui| {
                    for (count, (trader, indices)) in groups.iter().enumerate() {
                        let total = indices.iter().filter(|i| matches[**i]).count();
                        let done = indices
                            .iter()
                            .filter(|i| {
                                matches[**i] && profile.entries[**i].status == Status::Complete
                            })
                            .count();
                        let status = if indices
                            .iter()
                            .all(|i| profile.entries[*i].status == Status::Complete)
                        {
                            Status::Complete
                        } else if indices
                            .iter()
                            .any(|i| profile.entries[*i].status == Status::Active)
                        {
                            Status::Active
                        } else {
                            Status::Unmarked
                        };
                        let label = format!("{}\n{} / {} complete", trader, done, total);
                        let button = if let Some(image) = view.portraits.image(ui.ctx(), trader) {
                            egui::Button::image_and_text(image, label)
                        } else {
                            egui::Button::new(label)
                        };
                        let response = egui::Frame::none()
                            .shadow(crate::theme::card_shadow(ui.visuals().dark_mode))
                            .show(ui, |ui| {
                                ui.add_sized(
                                    [width, 110.0],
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
                            })
                            .inner;
                        if response
                            .on_hover_text(format!(
                                "Open missions · {}",
                                crate::traders::TraderPortraits::source(trader)
                                    .unwrap_or("Custom contact")
                            ))
                            .clicked()
                        {
                            view.trader = Some((*trader).clone());
                            view.focused = None;
                            ui.ctx().request_repaint();
                        }
                        if (count + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });
            ui.add_space(12.0);
        }
    });
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum TierSection {
    Pinned,
    Open,
    Completed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct TierKey {
    section: TierSection,
    tier: Option<u32>,
}
#[derive(Debug)]
enum MissionRow {
    Header(String),
    Tier(TierKey, String),
    Mission(usize),
    Completed(usize),
}
fn append_tiers(
    rows: &mut Vec<MissionRow>,
    profile: &Profile,
    indices: &[usize],
    section: TierSection,
    collapsed: &std::collections::BTreeSet<TierKey>,
    tiers: bool,
) {
    let mut previous = None;
    for &index in indices {
        let tier = profile.entries[index].tier;
        let key = TierKey { section, tier };
        if tiers && previous != Some(tier) {
            rows.push(MissionRow::Tier(
                key,
                tier.map(|tier| format!("Tier {tier}"))
                    .unwrap_or_else(|| "Tier unspecified".into()),
            ));
            previous = Some(tier);
        }
        if !tiers || !collapsed.contains(&key) {
            rows.push(MissionRow::Mission(index));
        }
    }
}
fn navigation_rows(
    profile: &Profile,
    groups: &Sections,
    sort: model::MissionSort,
    show_completed: bool,
    collapsed: &std::collections::BTreeSet<TierKey>,
) -> Vec<MissionRow> {
    let mut rows = Vec::new();
    let tiers = sort == model::MissionSort::Unlock;
    if !groups.active.is_empty() {
        rows.push(MissionRow::Header(format!(
            "Active ({})",
            groups.active.len()
        )));
        append_tiers(
            &mut rows,
            profile,
            &groups.active,
            TierSection::Pinned,
            collapsed,
            tiers,
        );
    }
    if !groups.pending.is_empty() {
        if !tiers {
            rows.push(MissionRow::Header("Missions".into()));
        }
        append_tiers(
            &mut rows,
            profile,
            &groups.pending,
            TierSection::Open,
            collapsed,
            tiers,
        );
    }
    rows.push(MissionRow::Completed(groups.completed.len()));
    if show_completed {
        append_tiers(
            &mut rows,
            profile,
            &groups.completed,
            TierSection::Completed,
            collapsed,
            tiers,
        );
    }
    rows
}
fn split_missions(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    groups: &Sections,
    dirty: &mut bool,
    view: &mut MissionView,
    maps: &mut crate::map_viewer::MapViewer,
) {
    let rows = navigation_rows(
        profile,
        groups,
        view.sort,
        view.show_completed,
        &view.collapsed_tiers,
    );
    let width = ui.available_width();
    let sidebar = (width * 0.36).clamp(220.0, 420.0);
    let height = ui
        .available_height()
        .min(ui.ctx().screen_rect().height())
        .max(180.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(sidebar, height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(sidebar);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                let row_height = (ui.text_style_height(&egui::TextStyle::Body)
                    + ui.spacing().button_padding.y * 2.0)
                    .max(ui.spacing().interact_size.y);
                egui::ScrollArea::vertical()
                    .id_salt(("trader_mission_list", &view.trader))
                    .auto_shrink([false, false])
                    .max_height(height)
                    .show_rows(ui, row_height, rows.len(), |ui, range| {
                        for row in &rows[range] {
                            match row {
                                MissionRow::Header(title) => {
                                    ui.add_sized(
                                        [ui.available_width(), row_height],
                                        egui::Label::new(egui::RichText::new(title).strong())
                                            .truncate(),
                                    );
                                }
                                MissionRow::Tier(key, title) => {
                                    if tier_header(
                                        ui,
                                        title,
                                        view.collapsed_tiers.contains(key),
                                        row_height,
                                    )
                                    .clicked()
                                    {
                                        if !view.collapsed_tiers.remove(key) {
                                            view.collapsed_tiers.insert(*key);
                                        }
                                        ui.ctx().request_repaint();
                                    }
                                }
                                MissionRow::Completed(count) => {
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), row_height],
                                            egui::Button::new(format!(
                                                "{} Completed ({count})",
                                                if view.show_completed { "▾" } else { "▸" }
                                            )),
                                        )
                                        .clicked()
                                    {
                                        view.show_completed = !view.show_completed;
                                    }
                                }
                                MissionRow::Mission(index) => {
                                    let entry = &profile.entries[*index];
                                    let text = match entry.status {
                                        Status::Active => format!("● {}", entry.title),
                                        Status::Complete => format!("✓ {}", entry.title),
                                        Status::Unmarked => entry.title.clone(),
                                    };
                                    let row_rect = egui::Rect::from_min_size(
                                        ui.available_rect_before_wrap().min,
                                        egui::vec2(ui.available_width(), row_height),
                                    );
                                    ui.painter().rect_filled(
                                        row_rect,
                                        4.0,
                                        crate::theme::mission_surface(ui.visuals().dark_mode),
                                    );
                                    let response = ui
                                        .push_id(entry.id, |ui| {
                                            ui.add_sized(
                                                [ui.available_width(), row_height],
                                                egui::SelectableLabel::new(
                                                    view.focused == Some(entry.id),
                                                    egui::RichText::new(text).color(
                                                        crate::theme::status_text(
                                                            entry.status,
                                                            ui.visuals().dark_mode,
                                                        ),
                                                    ),
                                                ),
                                            )
                                        })
                                        .inner;
                                    if response
                                        .on_hover_text(format!(
                                            "{}\n{}",
                                            entry.title,
                                            tier_label(entry)
                                        ))
                                        .clicked()
                                    {
                                        view.focused = Some(entry.id);
                                    }
                                }
                            }
                        }
                    });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(
                (width - sidebar - ui.spacing().item_spacing.x).max(120.0),
                height,
            ),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(ui.available_width());
                let detail_bounds = ui.max_rect();
                if let Some(index) = profile
                    .entries
                    .iter()
                    .position(|e| Some(e.id) == view.focused)
                {
                    let before = profile.entries[index].status;
                    let entry = &mut profile.entries[index];
                    egui::Frame::group(ui.style())
                        .rounding(8.0)
                        .shadow(crate::theme::card_shadow(ui.visuals().dark_mode))
                        .fill(crate::theme::mission_surface(ui.visuals().dark_mode))
                        .stroke(crate::theme::status_stroke(
                            entry.status,
                            ui.visuals().dark_mode,
                        ))
                        .show(ui, |ui| {
                            ui.set_width((ui.available_width() - 12.0).max(80.0));
                            ui.heading(&entry.title);
                            ui.small(tier_label(entry));
                            egui::ScrollArea::vertical()
                                .id_salt(("mission_objectives", entry.id))
                                .auto_shrink([false, false])
                                .max_height((height - 90.0).max(100.0))
                                .show(ui, |ui| {
                                    mission_details(ui, entry, dirty, maps, Some(detail_bounds))
                                });
                        });
                    if before != entry.status && entry.status == Status::Complete {
                        view.show_completed = true;
                    }
                } else {
                    ui.label("No missions match your search.");
                }
            },
        );
    });
}
fn inline_missions(
    ui: &mut egui::Ui,
    profile: &mut Profile,
    indices: &[usize],
    dirty: &mut bool,
    maps: &mut crate::map_viewer::MapViewer,
) {
    for &index in indices {
        let entry = &mut profile.entries[index];
        let label = if entry.trader.is_empty() {
            entry.title.clone()
        } else {
            format!("{} / {}", entry.trader, entry.title)
        };
        egui::CollapsingHeader::new(egui::RichText::new(label).color(crate::theme::status_text(
            entry.status,
            ui.visuals().dark_mode,
        )))
        .id_salt(entry.id)
        .show(ui, |ui| mission_details(ui, entry, dirty, maps, None));
    }
}
fn tier_header(ui: &mut egui::Ui, title: &str, collapsed: bool, height: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let visuals = ui.style().interact(&response);
    ui.painter()
        .rect(rect, 2.0, visuals.bg_fill, visuals.bg_stroke);
    let accent = ui.visuals().hyperlink_color;
    ui.painter().line_segment(
        [rect.left_top(), rect.left_bottom()],
        egui::Stroke::new(3.0_f32, accent),
    );
    let center = egui::pos2(rect.left() + 17.0, rect.center().y);
    let points = if collapsed {
        vec![
            center + egui::vec2(-3.0, -5.0),
            center + egui::vec2(3.0, 0.0),
            center + egui::vec2(-3.0, 5.0),
        ]
    } else {
        vec![
            center + egui::vec2(-5.0, -3.0),
            center + egui::vec2(0.0, 3.0),
            center + egui::vec2(5.0, -3.0),
        ]
    };
    ui.painter().add(egui::Shape::line(
        points,
        egui::Stroke::new(2.0_f32, accent),
    ));
    ui.painter()
        .with_clip_rect(rect.shrink2(egui::vec2(30.0, 0.0)))
        .text(
            egui::pos2(rect.left() + 34.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            egui::TextStyle::Button.resolve(ui.style()),
            visuals.text_color(),
        );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if collapsed {
            "Expand tier missions"
        } else {
            "Collapse tier missions"
        })
}
fn tier_label(entry: &Entry) -> String {
    entry
        .tier
        .map(|tier| {
            entry
                .unlock_order
                .map(|n| format!("Tier {tier} · requires {n} completed quests at this tier"))
                .unwrap_or_else(|| format!("Tier {tier}"))
        })
        .unwrap_or_else(|| "Tier unspecified".into())
}
fn mission_details(
    ui: &mut egui::Ui,
    entry: &mut Entry,
    dirty: &mut bool,
    maps: &mut crate::map_viewer::MapViewer,
    bounds: Option<egui::Rect>,
) {
    let bounds = bounds.unwrap_or_else(|| {
        egui::Rect::from_min_size(
            ui.cursor().min,
            egui::vec2(
                ui.available_width(),
                (ui.ctx().screen_rect().height() * 0.7).max(300.0),
            ),
        )
    });
    details(ui, entry, dirty, Some((maps, bounds)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_strip_switches_contacts_without_returning_home() {
        let ctx = egui::Context::default();
        let mut state = crate::model::State::default();
        for (name, trader) in [("First quest", "Prapor"), ("Second quest", "Therapist")] {
            state.profiles[0].add_entry(Kind::Mission, name).unwrap();
            state.profiles[0].entries.last_mut().unwrap().trader = trader.into();
        }
        let mut view = MissionView {
            trader: Some("Prapor".into()),
            ..Default::default()
        };
        let mut maps = crate::map_viewer::MapViewer::default();
        let mut dirty = false;
        let mut draw = |events, view: &mut MissionView| {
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
                        missions(ui, &mut state.profiles[0], "", &mut dirty, view, &mut maps)
                    });
                },
            )
        };
        draw(vec![], &mut view);
        let output = draw(vec![], &mut view);
        let point = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Therapist" => {
                    Some(t.pos + egui::vec2(3.0, 3.0))
                }
                _ => None,
            })
            .expect("portrait strip contact");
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
                &mut view,
            );
        }
        assert_eq!(view.trader.as_deref(), Some("Therapist"));
        assert_eq!(view.focused, Some(2));
        assert!(!view.all);
    }
    #[test]
    fn status_dropdown_choices_default_and_toggle_back_to_available() {
        let mut state = crate::model::State::default();
        state.profiles[0]
            .add_entry(Kind::Mission, "Status fixture")
            .unwrap();
        let entry = &mut state.profiles[0].entries[0];
        assert_eq!(entry.status, Status::Unmarked);
        for status in [Status::Active, Status::Complete] {
            choose_mission_status(entry, status);
            assert_eq!(entry.status, status);
            choose_mission_status(entry, status);
            assert_eq!(entry.status, Status::Unmarked);
            choose_mission_status(entry, status);
            choose_mission_status(entry, Status::Unmarked);
            assert_eq!(entry.status, Status::Unmarked);
        }
    }
    #[test]
    fn mission_controls_limit_mode_to_home_and_search_emits_a_request() {
        let ctx = egui::Context::default();
        let mut state = crate::model::State::default();
        let mut view = MissionView::default();
        let mut maps = crate::map_viewer::MapViewer::default();
        let mut dirty = false;
        let mut draw = |events, view: &mut MissionView| {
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
                        missions(ui, &mut state.profiles[0], "", &mut dirty, view, &mut maps)
                    });
                },
            )
        };
        draw(vec![], &mut view);
        let home = draw(vec![], &mut view);
        assert!(home.shapes.iter().any(
            |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().starts_with("Mode: "))
        ));
        view.all = true;
        let all = draw(vec![], &mut view);
        assert!(!all.shapes.iter().any(
            |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().starts_with("Mode: "))
        ));
        let point = all
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Search" => {
                    Some(t.pos + egui::vec2(3.0, 3.0))
                }
                _ => None,
            })
            .unwrap();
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
                &mut view,
            );
        }
        assert!(view.search_requested);
    }
    #[test]
    fn trader_cards_mission_lists_and_all_list_render_at_supported_sizes() {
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
        profile.entries[index].status = Status::Unmarked;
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
    #[test]
    fn tier_navigation_pins_active_and_separates_completed_without_rebuilding_text_or_order() {
        let mut profile = crate::model::State::default().profiles.remove(0);
        for title in ["Zeta", "Alpha", "Beta"] {
            profile.add_entry(Kind::Mission, title).unwrap();
        }
        profile.entries[0].tier = Some(2);
        profile.entries[1].tier = Some(1);
        profile.entries[2].tier = Some(1);
        let mut view = MissionView {
            trader: Some("Custom missions".into()),
            ..Default::default()
        };
        view.prepare(&profile, "");
        let index = view.index.as_ref().unwrap().clone();
        let ordered = view.order(&profile);
        assert_eq!(&*ordered, &[1, 2, 0]);
        profile.entries[0].toggle_status(Status::Active);
        profile.entries[2].toggle_status(Status::Complete);
        view.prepare(&profile, "");
        let reused = view.order(&profile);
        assert!(std::sync::Arc::ptr_eq(&index, view.index.as_ref().unwrap()));
        assert!(std::sync::Arc::ptr_eq(&ordered, &reused));
        let groups = sections(&profile, &reused);
        assert_eq!(groups.active, vec![0]);
        assert_eq!(groups.completed, vec![2]);
        let rows = navigation_rows(
            &profile,
            &groups,
            model::MissionSort::Unlock,
            false,
            &Default::default(),
        );
        assert!(matches!(&rows[0],MissionRow::Header(text) if text.starts_with("Active")));
        assert!(rows
            .iter()
            .any(|row| matches!(row,MissionRow::Tier(_,text) if text=="Tier 1")));
        assert!(!rows.iter().any(|row| matches!(row, MissionRow::Mission(2))));
        let alphabetical = navigation_rows(
            &profile,
            &groups,
            model::MissionSort::Alphabetical,
            true,
            &Default::default(),
        );
        assert!(!alphabetical
            .iter()
            .any(|row| matches!(row,MissionRow::Tier(_,text) if text.starts_with("Tier "))));
        assert!(alphabetical
            .iter()
            .any(|row| matches!(row, MissionRow::Mission(2))));
        view.invalidate();
        view.prepare(&profile, "");
        assert!(!std::sync::Arc::ptr_eq(
            &index,
            view.index.as_ref().unwrap()
        ));
    }
    #[test]
    fn fully_completed_trader_opens_completed_section_and_keeps_focus() {
        let mut profile = crate::model::State::default().profiles.remove(0);
        for name in ["First", "Second"] {
            profile.add_entry(Kind::Mission, name).unwrap();
        }
        for entry in &mut profile.entries {
            entry.status = Status::Complete;
        }
        let mut view = MissionView {
            trader: Some("Custom missions".into()),
            ..Default::default()
        };
        let mut maps = crate::map_viewer::MapViewer::default();
        let mut dirty = false;
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                missions(ui, &mut profile, "", &mut dirty, &mut view, &mut maps)
            });
        });
        assert!(view.show_completed);
        assert!(view.focused.is_some());
        assert!(!dirty);
    }
    #[test]
    fn selecting_a_mission_keeps_neighbors_in_list_and_updates_focused_objectives() {
        let mut profile = crate::model::State::default().profiles.remove(0);
        for (title, objective) in [
            ("Initial mission", "Initial objective"),
            ("Other mission", "Other objective"),
        ] {
            profile.add_entry(Kind::Mission, title).unwrap();
            let entry = profile.entries.last_mut().unwrap();
            entry.tier = Some(1);
            entry
                .objectives
                .push(crate::model::Objective::new(objective.into(), true));
        }
        let mut view = MissionView {
            trader: Some("Custom missions".into()),
            ..Default::default()
        };
        let mut maps = crate::map_viewer::MapViewer::default();
        let mut dirty = false;
        let ctx = egui::Context::default();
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
                        missions(ui, &mut profile, "", &mut dirty, view, &mut maps)
                    });
                },
            )
        };
        draw(vec![], &mut view);
        let output = draw(vec![], &mut view);
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == "Other mission" => {
                    Some(text.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .unwrap();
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
        let output = draw(
            vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            &mut view,
        );
        assert_eq!(view.focused, Some(2));
        let visible = |value: &str| {
            output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text) if text.galley.text()==value))
        };
        assert!(visible("Initial mission"));
        assert!(visible("Other mission"));
        assert!(visible("Other objective"));
        assert!(!dirty);
    }
    #[test]
    fn tier_collapse_hides_only_that_group_and_alphabetical_still_shows_every_mission() {
        let mut profile = crate::model::State::default().profiles.remove(0);
        for (name, tier) in [("One", 1), ("Two", 2)] {
            profile.add_entry(Kind::Mission, name).unwrap();
            profile.entries.last_mut().unwrap().tier = Some(tier);
        }
        let groups = sections(&profile, &[0, 1]);
        let mut collapsed = std::collections::BTreeSet::new();
        collapsed.insert(TierKey {
            section: TierSection::Open,
            tier: Some(1),
        });
        let rows = navigation_rows(
            &profile,
            &groups,
            model::MissionSort::Unlock,
            false,
            &collapsed,
        );
        assert!(rows
            .iter()
            .any(|row| matches!(row,MissionRow::Tier(key,_) if key.tier==Some(1))));
        assert!(!rows.iter().any(|row| matches!(row, MissionRow::Mission(0))));
        assert!(rows.iter().any(|row| matches!(row, MissionRow::Mission(1))));
        let alphabetical = navigation_rows(
            &profile,
            &groups,
            model::MissionSort::Alphabetical,
            false,
            &collapsed,
        );
        assert_eq!(
            alphabetical
                .iter()
                .filter(|row| matches!(row, MissionRow::Mission(_)))
                .count(),
            2
        );
        assert!(is_regular_trader("Prapor"));
        assert!(is_regular_trader("Ref"));
        assert!(!is_regular_trader("BTR Driver"));
        assert!(!is_regular_trader("Lightkeeper"));
    }
    #[test]
    fn home_resets_to_contact_menu_without_discarding_the_metadata_cache() {
        let profile = crate::model::State::default().profiles.remove(0);
        let mut view = MissionView::default();
        view.prepare(&profile, "");
        let index = view.index.as_ref().unwrap().clone();
        view.all = true;
        view.trader = Some("Ragman".into());
        view.focused = Some(2);
        view.home();
        assert!(
            !view.all && view.trader.is_none() && view.focused.is_none() && view.reset_menu_scroll
        );
        assert!(std::sync::Arc::ptr_eq(&index, view.index.as_ref().unwrap()));
    }
    #[test]
    fn clicking_a_tier_header_collapses_its_mission_rows() {
        let mut profile = crate::model::State::default().profiles.remove(0);
        for (name, tier) in [("Tier one mission", 1), ("Tier two mission", 2)] {
            profile.add_entry(Kind::Mission, name).unwrap();
            profile.entries.last_mut().unwrap().tier = Some(tier);
        }
        let ctx = egui::Context::default();
        let mut view = MissionView {
            trader: Some("Custom missions".into()),
            ..Default::default()
        };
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
                        missions(ui, &mut profile, "", &mut dirty, view, &mut maps)
                    });
                },
            )
        };
        draw(vec![], &mut view);
        let output = draw(vec![], &mut view);
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == "Tier 1" => {
                    Some(text.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .expect("tier header");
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
        assert!(view.collapsed_tiers.contains(&TierKey {
            section: TierSection::Open,
            tier: Some(1)
        }));
        assert!(view.focused.is_some());
        assert!(!dirty);
    }
}
