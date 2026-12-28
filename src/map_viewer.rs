use crate::model::{Entry, Profile, RoutePlan, Settings};
use eframe::egui;
use std::{collections::BTreeMap, io::Cursor, sync::mpsc};
#[path = "map_assets.rs"]
mod assets;
pub struct MapAsset {
    pub name: &'static str,
    pub source: &'static str,
    pub bytes: &'static [u8],
}
type DecodeResult = Result<egui::ColorImage, String>;
#[derive(Clone, Copy, Default, PartialEq)]
enum Tool {
    #[default]
    Pan,
    Draw,
}
#[derive(Default)]
struct Draft {
    name: String,
    points: Vec<[f32; 2]>,
    history: Vec<Vec<[f32; 2]>>,
    delete_confirm: bool,
    notice: String,
}
impl Draft {
    fn remember(&mut self) {
        if self.history.len() >= 16 {
            self.history.remove(0);
        }
        self.history.push(self.points.clone());
        self.notice = "Draft changed — save to keep this route.".into();
    }
    fn undo(&mut self) {
        if let Some(points) = self.history.pop() {
            self.points = points;
            self.notice = "Draft changed — save to keep this route.".into();
        }
    }
}
pub struct MapViewer {
    visible: bool,
    just_opened: bool,
    title: String,
    quest_id: Option<u64>,
    quest_profile: Option<String>,
    objectives_expanded: bool,
    objectives: Vec<String>,
    suggested: Vec<String>,
    selected: usize,
    loaded: Option<usize>,
    view_map: Option<usize>,
    texture: Option<egui::TextureHandle>,
    pending: Option<mpsc::Receiver<DecodeResult>>,
    error: String,
    zoom: f32,
    fit: bool,
    pan: egui::Vec2,
    session_rect: Option<egui::Rect>,
    requested_rect: Option<egui::Rect>,
    bubble_rect: Option<egui::Rect>,
    popup_ids: Vec<egui::Id>,
    window_layer: Option<egui::LayerId>,
    tool: Tool,
    dragged_point: Option<usize>,
    drafts: BTreeMap<(String, String), Draft>,
}
impl Default for MapViewer {
    fn default() -> Self {
        Self {
            visible: false,
            just_opened: false,
            title: "Map library".into(),
            quest_id: None,
            quest_profile: None,
            objectives_expanded: true,
            objectives: Vec::new(),
            suggested: Vec::new(),
            selected: 0,
            loaded: None,
            view_map: None,
            texture: None,
            pending: None,
            error: String::new(),
            zoom: 1.0,
            fit: true,
            pan: egui::Vec2::ZERO,
            session_rect: None,
            requested_rect: None,
            bubble_rect: None,
            popup_ids: Vec::new(),
            window_layer: None,
            tool: Tool::Pan,
            dragged_point: None,
            drafts: BTreeMap::new(),
        }
    }
}
fn decode(bytes: &[u8]) -> DecodeResult {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}
impl MapViewer {
    pub fn is_visible(&self) -> bool {
        self.visible
    }
    pub fn open(&mut self, entry: &Entry) {
        self.title = entry.title.clone();
        self.quest_id = Some(entry.id);
        self.quest_profile = None;
        self.objectives_expanded = true;
        self.objectives = entry.objectives.iter().map(|o| o.text.clone()).collect();
        self.suggested = entry.maps.clone();
        if let Some(index) = assets::MAPS
            .iter()
            .position(|map| entry.maps.iter().any(|name| name == map.name))
        {
            self.selected = index;
        }
        self.visible = true;
        self.just_opened = true;
    }
    pub fn open_in(&mut self, entry: &Entry, bounds: egui::Rect) {
        self.open(entry);
        self.requested_rect = Some(egui::Rect::from_min_size(
            bounds.min,
            egui::vec2(
                (bounds.width() - 16.0).max(280.0),
                (bounds.height() - 42.0).max(240.0),
            ),
        ));
    }
    fn release(&mut self) {
        self.texture = None;
        self.error.clear();
        self.dragged_point = None;
        // Let a current decode finish instead of spawning overlapping workers on rapid restores.
        if self.pending.is_none() {
            self.loaded = None;
        }
    }
    pub fn minimize(&mut self) {
        self.visible = false;
        self.release();
    }
    fn load(&mut self, ctx: &egui::Context) {
        self.texture = None;
        self.error.clear();
        self.loaded = Some(self.selected);
        if self.view_map != Some(self.selected) {
            self.fit = true;
            self.pan = egui::Vec2::ZERO;
            self.view_map = Some(self.selected);
        }
        self.dragged_point = None;
        let bytes = assets::MAPS[self.selected].bytes;
        let (sender, receiver) = mpsc::sync_channel(1);
        self.pending = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = decode(bytes);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.pending else {
            return;
        };
        match receiver.try_recv() {
            Ok(result) => {
                self.pending = None;
                if !self.visible || self.loaded != Some(self.selected) {
                    self.loaded = None;
                    return;
                }
                match result {
                    Ok(image) => {
                        self.texture = Some(ctx.load_texture(
                            "active_mission_map",
                            image,
                            egui::TextureOptions::LINEAR,
                        ))
                    }
                    Err(error) => self.error = error,
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending = None;
                self.error = "Map worker ended unexpectedly. Reopen the map to retry.".into();
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        settings: &mut Settings,
        profile: &mut Profile,
        dirty: &mut bool,
        can_save: bool,
    ) {
        let just_opened = std::mem::take(&mut self.just_opened);
        let pressed = ctx.input(|i| {
            if i.pointer.any_pressed() {
                i.pointer.interact_pos()
            } else {
                None
            }
        });
        let pointer_layer = pressed.and_then(|pos| ctx.layer_id_at(pos));
        let own_popup = pointer_layer.is_some_and(|layer| self.popup_ids.contains(&layer.id));
        let app_focused = ctx.input(|input| input.focused);
        let other_window = app_focused
            && !just_opened
            && pressed.is_some()
            && self.window_layer.is_some()
            && pointer_layer.is_some()
            && pointer_layer != self.window_layer
            && !own_popup
            && !pressed
                .is_some_and(|point| self.bubble_rect.is_some_and(|rect| rect.contains(point)));
        if self.visible && other_window {
            self.minimize();
        }
        if self.visible
            && should_minimize(
                app_focused,
                pressed,
                self.session_rect,
                self.bubble_rect,
                own_popup,
                just_opened,
            )
        {
            self.minimize();
        }
        self.poll(ctx);
        if self.visible {
            if just_opened {
                if let Some(id) = ctx.memory(|m| m.focused()) {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
            }
            if self.loaded != Some(self.selected) && self.pending.is_none() {
                self.load(ctx);
            }
            if self.quest_id.is_some() && self.quest_profile.is_none() {
                self.quest_profile = Some(profile.name.clone());
            }
            let screen = ctx.screen_rect();
            let content = default_map_size(screen);
            let mut open = true;
            self.popup_ids.clear();
            let requested = self.requested_rect.take();
            let mut builder = egui::Window::new(format!("Map / {}", self.title))
                .id(egui::Id::new("embedded_map_workspace"))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .constrain_to(screen)
                .default_pos(screen.min + egui::vec2(12.0, 12.0))
                .default_size(self.session_rect.map(|rect| rect.size()).unwrap_or(content))
                .max_size(content)
                .min_size([280.0, 240.0]);
            if let Some(rect) = requested {
                builder = builder.fixed_rect(rect);
            }
            let window=builder.show(ctx,|ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal().id_salt("map_toolbar_scroll").auto_shrink([false,true]).show(ui,|ui| {
                        ui.horizontal(|ui| {
                            ui.add_enabled_ui(self.pending.is_none(),|ui| {
                                let result=egui::ComboBox::from_id_salt("map_choice").width(120.0).selected_text(assets::MAPS[self.selected].name).show_ui(ui,|ui| {
                                    self.popup_ids.push(ui.layer_id().id);
                                    for (index,map) in assets::MAPS.iter().enumerate(){ui.selectable_value(&mut self.selected,index,map.name);}
                                });self.popup_ids.push(result.response.id.with("popup"));
                            });
                            if ui.button("Fit").clicked(){self.fit=true;}
                            ui.selectable_value(&mut self.tool,Tool::Pan,"Pan");
                            ui.selectable_value(&mut self.tool,Tool::Draw,"Edit route");
                            let routes=ui.menu_button("Routes",|ui|{self.popup_ids.push(ui.layer_id().id);ui.set_width(320.0);self.route_controls(ui,profile,dirty,can_save);});
                            self.popup_ids.push(routes.response.id.with("popup"));
                            let options=ui.menu_button("View",|ui| {
                                self.popup_ids.push(ui.layer_id().id);
                                ui.add_enabled_ui(can_save,|ui|{*dirty |= ui.add(egui::Slider::new(&mut settings.wheel_sensitivity,0.2..=3.0).text("Wheel sensitivity")).changed();});
                                if ui.add(egui::Slider::new(&mut self.zoom,0.02..=4.0).text("Zoom")).changed(){self.fit=false;}
                                ui.collapsing("Mission objectives",|ui|{for objective in &self.objectives{ui.label(objective);}});
                                if ui.button("Map source / creator").clicked(){ui.ctx().open_url(egui::OpenUrl::new_tab(assets::MAPS[self.selected].source));}
                                ui.small("Drag to pan; wheel to zoom. In Edit route, click to add, drag to move, right-click to remove waypoints.");
                            });self.popup_ids.push(options.response.id.with("popup"));
                        });
                    });
                    self.workspace(ui,profile,settings.wheel_sensitivity,dirty,can_save);
                });
            if let Some(response) = window {
                self.session_rect = Some(response.response.rect);
                self.window_layer = Some(response.response.layer_id);
            }
            if !open {
                self.minimize();
            }
            if self.loaded != Some(self.selected) && self.pending.is_none() {
                ctx.request_repaint();
            }
        }

        if !self.visible {
            ctx.memory_mut(|memory| {
                if self.popup_ids.iter().any(|id| memory.is_popup_open(*id)) {
                    memory.close_popup();
                }
            });
        }
    }
    fn route_controls(
        &mut self,
        ui: &mut egui::Ui,
        profile: &mut Profile,
        dirty: &mut bool,
        can_save: bool,
    ) {
        let map = assets::MAPS[self.selected].name;
        let draft = self
            .drafts
            .entry((profile.name.clone(), map.into()))
            .or_default();
        ui.horizontal_wrapped(|ui| {
            let menu = egui::ComboBox::from_id_salt(("saved_routes", &profile.name, map))
                .selected_text("Saved routes")
                .show_ui(ui, |ui| {
                    for route in profile.routes.iter().filter(|route| route.map == map) {
                        if ui
                            .selectable_label(draft.name == route.name, &route.name)
                            .clicked()
                        {
                            draft.remember();
                            draft.name = route.name.clone();
                            draft.points = route.points.clone();
                            draft.notice = "Route loaded.".into();
                        }
                    }
                });
            self.popup_ids.push(menu.response.id.with("popup"));
            if ui.button("New route").clicked() {
                draft.remember();
                draft.name = format!(
                    "Route {}",
                    profile
                        .routes
                        .iter()
                        .filter(|route| route.map == map)
                        .count()
                        + 1
                );
                draft.points.clear();
                self.tool = Tool::Draw;
            }
            if self.tool == Tool::Draw || !draft.points.is_empty() {
                ui.add(
                    egui::TextEdit::singleline(&mut draft.name)
                        .id_salt(("route_name", &profile.name, map))
                        .hint_text("Route name")
                        .desired_width(160.0),
                );
                if ui
                    .add_enabled(
                        can_save && draft.points.len() >= 2 && !draft.name.trim().is_empty(),
                        egui::Button::new("Save route"),
                    )
                    .on_hover_text("Saving an existing map/name replaces that saved route.")
                    .clicked()
                {
                    match profile.save_route(RoutePlan {
                        name: draft.name.trim().into(),
                        map: map.into(),
                        points: draft.points.clone(),
                    }) {
                        Ok(()) => {
                            draft.name = draft.name.trim().into();
                            draft.notice = "Route saved locally.".into();
                            *dirty = true;
                            ui.close_menu();
                        }
                        Err(error) => draft.notice = error,
                    }
                }
                if ui
                    .add_enabled(!draft.history.is_empty(), egui::Button::new("Undo"))
                    .clicked()
                {
                    draft.undo();
                }
                if ui
                    .add_enabled(!draft.points.is_empty(), egui::Button::new("Clear draft"))
                    .clicked()
                {
                    draft.remember();
                    draft.points.clear();
                }
                if ui
                    .add_enabled(
                        can_save
                            && profile
                                .routes
                                .iter()
                                .any(|r| r.map == map && r.name == draft.name),
                        egui::Button::new("Delete saved"),
                    )
                    .clicked()
                {
                    draft.delete_confirm = true;
                }
                ui.small(format!("{} / 256 waypoints", draft.points.len()));
            }
        });
        if draft.delete_confirm {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Delete saved route '{}' ?", draft.name));
                if ui
                    .add_enabled(can_save, egui::Button::new("Delete route"))
                    .clicked()
                {
                    profile
                        .routes
                        .retain(|route| route.map != map || route.name != draft.name);
                    draft.delete_confirm = false;
                    draft.notice = "Saved route deleted; draft kept.".into();
                    *dirty = true;
                }
                if ui.button("Cancel").clicked() {
                    draft.delete_confirm = false;
                }
            });
        }
        if !draft.notice.is_empty() {
            ui.small(&draft.notice);
        }
    }
    fn workspace(
        &mut self,
        ui: &mut egui::Ui,
        profile: &mut Profile,
        sensitivity: f32,
        dirty: &mut bool,
        can_save: bool,
    ) {
        let Some(id) = self.quest_id else {
            self.canvas(ui, profile, sensitivity);
            return;
        };
        let height = ui.available_height().max(80.0);
        let panel_width = (ui.available_width() * 0.4).clamp(130.0, 260.0);
        ui.horizontal_top(|ui| {
            if self.objectives_expanded {
                ui.allocate_ui_with_layout(
                    egui::vec2(panel_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(panel_width);
                        ui.strong("QUEST OBJECTIVES");
                        egui::ScrollArea::vertical()
                            .id_salt(("live_map_objectives", id))
                            .auto_shrink([false, false])
                            .max_height((height - 32.0).max(50.0))
                            .show(ui, |ui| {
                                if self.quest_profile.as_deref() == Some(profile.name.as_str()) {
                                    if let Some(entry) =
                                        profile.entries.iter_mut().find(|e| e.id == id)
                                    {
                                        ui.label(&entry.title);
                                        ui.add_enabled_ui(can_save, |ui| {
                                            crate::checklist_ui::objective_checklist(
                                                ui, entry, dirty,
                                            )
                                        });
                                    } else {
                                        ui.label("This quest is no longer in the profile.");
                                    }
                                } else {
                                    ui.label("Return to the original profile to edit this quest.");
                                }
                            });
                    },
                );
            }
            if crate::quick_bar::side_arrow(
                ui,
                self.objectives_expanded,
                if self.objectives_expanded {
                    "Hide quest objectives"
                } else {
                    "Show quest objectives"
                },
            )
            .clicked()
            {
                self.objectives_expanded = !self.objectives_expanded;
            }
            self.canvas(ui, profile, sensitivity);
        });
    }
    fn canvas(&mut self, ui: &mut egui::Ui, profile: &Profile, sensitivity: f32) {
        let area = egui::vec2(
            ui.available_width().max(1.0),
            ui.available_height().max(80.0),
        );
        let Some(texture) = self
            .texture
            .as_ref()
            .filter(|_| self.loaded == Some(self.selected))
        else {
            let (rect, _) = ui.allocate_exact_size(area, egui::Sense::hover());
            let text = if self.error.is_empty() {
                "Loading local map…"
            } else {
                &self.error
            };
            let galley = ui.fonts(|fonts| {
                fonts.layout(
                    text.into(),
                    egui::TextStyle::Body.resolve(ui.style()),
                    ui.visuals().text_color(),
                    (rect.width() - 24.0).max(20.0),
                )
            });
            ui.painter()
                .rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
            ui.painter().galley(
                rect.center() - galley.size() / 2.0,
                galley,
                ui.visuals().text_color(),
            );
            return;
        };
        let size = texture.size_vec2();
        let (rect, response) = ui.allocate_exact_size(area, egui::Sense::click_and_drag());
        if self.fit {
            self.zoom = (rect.width() / size.x).min(rect.height() / size.y);
            self.pan = egui::Vec2::ZERO;
        }
        if response.hovered() {
            let wheel = ui.input_mut(|i| {
                let delta = i.raw_scroll_delta.y;
                i.raw_scroll_delta = egui::Vec2::ZERO;
                i.smooth_scroll_delta = egui::Vec2::ZERO;
                delta
            });
            if wheel != 0.0 {
                let pointer = response.hover_pos().unwrap_or(rect.center()) - rect.center();
                (self.zoom, self.pan) =
                    wheel_zoom(self.zoom, self.pan, pointer, wheel, sensitivity);
                self.fit = false;
            }
        }
        let mut image_rect =
            egui::Rect::from_center_size(rect.center() + self.pan, size * self.zoom);
        let draft = self
            .drafts
            .entry((
                profile.name.clone(),
                assets::MAPS[self.selected].name.into(),
            ))
            .or_default();
        if response.drag_started() {
            self.dragged_point = if self.tool == Tool::Draw {
                ui.input(|input| input.pointer.press_origin())
                    .or(response.interact_pointer_pos())
                    .and_then(|point| nearest_waypoint(&draft.points, image_rect, point))
            } else {
                None
            };
            if self.dragged_point.is_some() {
                draft.remember();
            }
        }
        if response.dragged() {
            if let (Some(index), Some(point)) =
                (self.dragged_point, response.interact_pointer_pos())
            {
                draft.points[index] = normalized_point(image_rect, point, true).unwrap();
            } else {
                self.pan += response.drag_delta();
                self.fit = false;
                image_rect =
                    egui::Rect::from_center_size(rect.center() + self.pan, size * self.zoom);
            }
        }
        if response.drag_stopped() {
            self.dragged_point = None;
        }
        if self.tool == Tool::Draw && response.clicked() {
            if let Some(point) = response.interact_pointer_pos() {
                if nearest_waypoint(&draft.points, image_rect, point).is_none() {
                    if let Some(normalized) = normalized_point(image_rect, point, false) {
                        if draft.points.len() < 256 {
                            draft.remember();
                            draft.points.push(normalized);
                            draft.notice = "Draft changed — save to keep this route.".into();
                        }
                    }
                }
            }
        }
        if self.tool == Tool::Draw && response.secondary_clicked() {
            if let Some(index) = response
                .interact_pointer_pos()
                .and_then(|point| nearest_waypoint(&draft.points, image_rect, point))
            {
                draft.remember();
                draft.points.remove(index);
            }
        }
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
        painter.image(
            texture.id(),
            image_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        let points: Vec<egui::Pos2> = draft
            .points
            .iter()
            .map(|point| map_point(image_rect, *point))
            .collect();
        if points.len() > 1 {
            painter.add(egui::Shape::line(
                points.clone(),
                egui::Stroke::new(5.0_f32, egui::Color32::BLACK),
            ));
            painter.add(egui::Shape::line(
                points.clone(),
                egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(255, 190, 70)),
            ));
        }
        for (index, point) in points.iter().enumerate() {
            painter.circle_filled(*point, 7.0, egui::Color32::BLACK);
            painter.circle_filled(*point, 5.0, egui::Color32::from_rgb(255, 190, 70));
            painter.text(
                *point + egui::vec2(9.0, -9.0),
                egui::Align2::LEFT_BOTTOM,
                format!("{}", index + 1),
                egui::FontId::proportional(13.0),
                egui::Color32::WHITE,
            );
        }
    }
    pub fn toggle(&mut self) {
        if self.visible {
            self.minimize();
        } else {
            self.visible = true;
            self.just_opened = true;
        }
    }
    pub fn set_access_rect(&mut self, rect: Option<egui::Rect>) {
        self.bubble_rect = rect;
    }
}
fn default_map_size(screen: egui::Rect) -> egui::Vec2 {
    egui::vec2(
        (screen.width() - 32.0).max(420.0),
        (screen.height() - 64.0).max(300.0),
    )
}
fn should_minimize(
    focused: bool,
    press: Option<egui::Pos2>,
    window: Option<egui::Rect>,
    bubble: Option<egui::Rect>,
    owned_popup: bool,
    just_opened: bool,
) -> bool {
    if !focused {
        return false;
    }
    !just_opened
        && !owned_popup
        && press.is_some_and(|point| {
            window.is_some_and(|rect| !rect.contains(point))
                && !bubble.is_some_and(|rect| rect.contains(point))
        })
}
fn map_point(rect: egui::Rect, point: [f32; 2]) -> egui::Pos2 {
    egui::pos2(
        rect.left() + point[0] * rect.width(),
        rect.top() + point[1] * rect.height(),
    )
}
fn normalized_point(rect: egui::Rect, point: egui::Pos2, clamp: bool) -> Option<[f32; 2]> {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    if !clamp && !rect.contains(point) {
        return None;
    }
    Some([
        ((point.x - rect.left()) / rect.width()).clamp(0.0, 1.0),
        ((point.y - rect.top()) / rect.height()).clamp(0.0, 1.0),
    ])
}
fn nearest_waypoint(points: &[[f32; 2]], rect: egui::Rect, pointer: egui::Pos2) -> Option<usize> {
    points
        .iter()
        .position(|point| map_point(rect, *point).distance(pointer) < 12.0)
}
fn wheel_zoom(
    zoom: f32,
    pan: egui::Vec2,
    pointer: egui::Vec2,
    delta: f32,
    sensitivity: f32,
) -> (f32, egui::Vec2) {
    let next = (zoom * (delta * 0.002 * sensitivity).clamp(-2.0, 2.0).exp()).clamp(0.02, 4.0);
    (next, pointer + (pan - pointer) * (next / zoom.max(0.001)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_objective_counter_updates_the_original_profile_and_blocks_other_profiles() {
        let ctx = egui::Context::default();
        let mut state = crate::model::State::default();
        for profile in &mut state.profiles {
            profile
                .add_entry(crate::model::Kind::Mission, "Quest fixture")
                .unwrap();
            profile.entries[0]
                .objectives
                .push(crate::model::Objective::new(
                    "Find 4 Salewa first aid kits".into(),
                    true,
                ));
        }
        let mut viewer = MapViewer::default();
        viewer.open(&state.profiles[0].entries[0]);
        viewer.loaded = Some(0);
        viewer.texture = Some(ctx.load_texture(
            "quest_counter_map",
            egui::ColorImage::new([4, 4], egui::Color32::GRAY),
            Default::default(),
        ));
        let mut settings = Settings::default();
        let mut dirty = false;
        let mut draw = |events, profile: &mut Profile| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| viewer.show(ctx, &mut settings, profile, &mut dirty, true),
            )
        };
        draw(vec![], &mut state.profiles[0]);
        let output = draw(vec![], &mut state.profiles[0]);
        let point = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "+" => {
                    Some(t.pos + egui::vec2(3.0, 3.0))
                }
                _ => None,
            })
            .expect("live objective increment");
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
                &mut state.profiles[0],
            );
        }
        assert_eq!(state.profiles[0].entries[0].objectives[0].collected, 1);
        let other = draw(vec![], &mut state.profiles[1]);
        assert!(other.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("original profile"))));
        assert_eq!(state.profiles[1].entries[0].objectives[0].collected, 0);
        assert!(viewer.visible);
        assert!(dirty);
    }
    #[test]
    fn quest_open_uses_detail_bounds_even_after_a_full_window_map() {
        let ctx = egui::Context::default();
        let mut state = crate::model::State::default();
        state.profiles[0]
            .add_entry(crate::model::Kind::Mission, "Quest map")
            .unwrap();
        let mut viewer = MapViewer::default();
        let pane = egui::Rect::from_min_size(egui::pos2(410.0, 160.0), egui::vec2(620.0, 540.0));
        viewer.session_rect = Some(egui::Rect::from_min_size(
            egui::pos2(12.0, 12.0),
            egui::vec2(1000.0, 680.0),
        ));
        viewer.open_in(&state.profiles[0].entries[0], pane);
        viewer.loaded = Some(viewer.selected);
        viewer.texture = Some(ctx.load_texture(
            "test_map",
            egui::ColorImage::new([4, 4], egui::Color32::GRAY),
            Default::default(),
        ));
        let mut settings = Settings::default();
        let mut dirty = false;
        for _ in 0..3 {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| viewer.show(ctx, &mut settings, &mut state.profiles[0], &mut dirty, true),
            );
        }
        let rect = viewer.session_rect.unwrap();
        assert!((rect.left() - pane.left()).abs() < 20.0, "{rect:?}");
        assert!(rect.width() <= pane.width() + 20.0, "{rect:?}");
        assert!(rect.height() <= pane.height() + 20.0, "{rect:?}");
        assert!(viewer.visible);
    }
    #[test]
    fn wheel_zoom_is_bounded_adjustable_and_preserves_cursor_anchor() {
        let pointer = egui::vec2(70.0, 40.0);
        let pan = egui::vec2(10.0, -20.0);
        let (zoom, next_pan) = wheel_zoom(1.0, pan, pointer, 100.0, 1.0);
        assert!(zoom > 1.0);
        assert!(((pointer - pan) - (pointer - next_pan) / zoom).length() < 0.001);
        assert!(wheel_zoom(1.0, pan, pointer, 100.0, 2.0).0 > zoom);
        assert_eq!(wheel_zoom(4.0, pan, pointer, 10000.0, 3.0).0, 4.0);
        assert_eq!(wheel_zoom(0.02, pan, pointer, -10000.0, 3.0).0, 0.02);
    }
    #[test]
    fn all_bundled_maps_decode_within_memory_budget_and_cover_catalog_locations() {
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        for entry in &state.profiles[0].entries {
            for name in &entry.maps {
                assert!(assets::MAPS.iter().any(|map| map.name == name));
            }
        }
        for map in assets::MAPS {
            let image = decode(map.bytes).unwrap();
            assert!(image.size[0] <= 2048 && image.size[1] <= 2048);
            assert!(image.pixels.len() * 4 <= 16 * 1024 * 1024);
        }
    }
    #[test]
    fn viewer_is_lazy_and_releases_images_on_close() {
        let mut viewer = MapViewer::default();
        assert!(viewer.texture.is_none() && viewer.pending.is_none());
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        viewer.open(&state.profiles[0].entries[0]);
        assert!(viewer.visible && viewer.pending.is_none());
        viewer.release();
        assert!(viewer.texture.is_none() && viewer.loaded.is_none());
    }
    #[test]
    fn in_app_outside_click_minimizes_but_app_blur_and_external_clicks_do_not() {
        let window = Some(egui::Rect::from_min_size(
            egui::pos2(10.0, 10.0),
            egui::vec2(600.0, 400.0),
        ));
        let bubble = Some(egui::Rect::from_min_size(
            egui::pos2(700.0, 500.0),
            egui::vec2(52.0, 52.0),
        ));
        assert!(!should_minimize(false, None, window, bubble, false, false));
        assert!(!should_minimize(
            false,
            Some(egui::pos2(650.0, 450.0)),
            window,
            bubble,
            false,
            false
        ));
        assert!(should_minimize(
            true,
            Some(egui::pos2(650.0, 450.0)),
            window,
            bubble,
            false,
            false
        ));
        assert!(!should_minimize(
            true,
            Some(egui::pos2(100.0, 100.0)),
            window,
            bubble,
            false,
            false
        ));
        assert!(!should_minimize(
            true,
            Some(egui::pos2(720.0, 520.0)),
            window,
            bubble,
            false,
            false
        ));
        assert!(!should_minimize(
            true,
            Some(egui::pos2(650.0, 450.0)),
            window,
            bubble,
            true,
            false
        ));
        assert!(!should_minimize(
            true,
            Some(egui::pos2(650.0, 450.0)),
            window,
            bubble,
            false,
            true
        ));
    }
    #[test]
    fn routes_follow_zoom_pan_and_session_size_resets_for_a_new_viewer() {
        let image = egui::Rect::from_min_size(egui::pos2(-200.0, 80.0), egui::vec2(1800.0, 900.0));
        let point = [0.25, 0.75];
        let canvas = map_point(image, point);
        assert_eq!(normalized_point(image, canvas, false), Some(point));
        assert_eq!(
            normalized_point(image, egui::pos2(-1000.0, -1000.0), true),
            Some([0.0, 0.0])
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1080.0, 760.0));
        let mut viewer = MapViewer {
            visible: true,
            session_rect: Some(egui::Rect::from_min_size(
                egui::pos2(20.0, 20.0),
                egui::vec2(700.0, 500.0),
            )),
            ..Default::default()
        };
        viewer.minimize();
        assert_eq!(
            viewer.session_rect.unwrap().size(),
            egui::vec2(700.0, 500.0)
        );
        assert!(MapViewer::default().session_rect.is_none());
        assert!(default_map_size(screen).x > 1000.0);
        let mut draft = Draft::default();
        draft.points.push([0.1, 0.1]);
        draft.remember();
        draft.points.push([0.5, 0.5]);
        draft.undo();
        assert_eq!(draft.points, vec![[0.1, 0.1]]);
    }
    #[test]
    fn near_full_map_allows_drawing_saving_and_minimizing_without_losing_draft_or_size() {
        let ctx = egui::Context::default();
        let texture = ctx.load_texture(
            "route_test_image",
            egui::ColorImage::new([16, 16], egui::Color32::GRAY),
            egui::TextureOptions::LINEAR,
        );
        let texture_id = texture.id();
        let mut viewer = MapViewer {
            visible: true,
            just_opened: true,
            loaded: Some(0),
            texture: Some(texture),
            tool: Tool::Draw,
            ..Default::default()
        };
        let mut profile = crate::model::State::default().profiles.remove(0);
        let mut settings = Settings::default();
        let mut dirty = false;
        let key = (profile.name.clone(), assets::MAPS[0].name.into());
        viewer.drafts.insert(
            key.clone(),
            Draft {
                name: "Test path".into(),
                ..Default::default()
            },
        );
        let mut draw = |viewer: &mut MapViewer, events: Vec<egui::Event>, focused: bool| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 760.0),
                    )),
                    events,
                    focused,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.label("Application content");
                    });
                    let actions = crate::quick_bar::show(ctx, false, viewer.is_visible());
                    viewer.set_access_rect(actions.map_rect);
                    if actions.map {
                        viewer.toggle();
                    }
                    viewer.show(ctx, &mut settings, &mut profile, &mut dirty, true);
                },
            )
        };
        draw(&mut viewer, vec![], true);
        let mut output = draw(&mut viewer, vec![], true);
        assert!(viewer.session_rect.unwrap().width() > 900.0);
        assert!(viewer.session_rect.unwrap().height() > 550.0);
        for normalized in [[0.25, 0.25], [0.75, 0.75]] {
            let image = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::epaint::Shape::Mesh(mesh) if mesh.texture_id == texture_id => {
                        Some(mesh.calc_bounds())
                    }
                    _ => None,
                })
                .expect("rendered local map");
            let point = map_point(image, normalized);
            draw(
                &mut viewer,
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Default::default(),
                    },
                ],
                true,
            );
            draw(
                &mut viewer,
                vec![egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                }],
                true,
            );
            output = draw(&mut viewer, vec![], true);
        }
        assert_eq!(viewer.drafts[&key].points.len(), 2);
        let routes = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(t) if t.galley.text() == "Routes" => {
                    Some(t.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .expect("routes menu");
        for pressed in [true, false] {
            draw(
                &mut viewer,
                vec![
                    egui::Event::PointerMoved(routes),
                    egui::Event::PointerButton {
                        pos: routes,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                true,
            );
        }
        output = draw(&mut viewer, vec![], true);
        assert!(
            viewer.visible,
            "Opening map-owned Routes popup must not minimize the map"
        );

        let save = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == "Save route" => {
                    Some(text.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .expect("save route button");
        draw(
            &mut viewer,
            vec![
                egui::Event::PointerMoved(save),
                egui::Event::PointerButton {
                    pos: save,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            true,
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: save,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            true,
        );
        let output = draw(&mut viewer, vec![], true);
        let image = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Mesh(mesh) if mesh.texture_id == texture_id => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .unwrap();
        let origin = map_point(image, viewer.drafts[&key].points[0]);
        let destination = origin + egui::vec2(40.0, -20.0);
        draw(
            &mut viewer,
            vec![
                egui::Event::PointerMoved(origin),
                egui::Event::PointerButton {
                    pos: origin,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            true,
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerMoved(destination)],
            true,
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: destination,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            true,
        );
        assert!(
            viewer.drafts[&key].points[0][0] > 0.26,
            "A fast waypoint drag must move the point rather than pan the map"
        );
        let remembered = viewer.session_rect;
        draw(&mut viewer, vec![], false);
        assert!(viewer.visible);
        assert!(viewer.texture.is_some());
        let outside = egui::pos2(1079.0, 380.0);
        assert!(!viewer.session_rect.unwrap().contains(outside));
        draw(
            &mut viewer,
            vec![
                egui::Event::PointerMoved(outside),
                egui::Event::PointerButton {
                    pos: outside,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            false,
        );
        assert!(
            viewer.visible,
            "External application clicks must not dismiss the map"
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            true,
        );
        assert!(
            viewer.visible,
            "Returning by Alt-Tab/focus alone must keep the map open"
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
            true,
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            true,
        );
        assert!(!viewer.visible,"Map stayed open after in-app outside click: rect={:?}, focus={}, pointer={:?}, pressed={}",viewer.session_rect,ctx.input(|i|i.focused),ctx.input(|i|i.pointer.interact_pos()),ctx.input(|i|i.pointer.any_pressed()));
        assert!(viewer.texture.is_none());
        assert_eq!(viewer.session_rect, remembered);
        assert_eq!(viewer.drafts[&key].points.len(), 2);
        draw(&mut viewer, vec![], true);
        let bubble = viewer.bubble_rect.unwrap().center();
        draw(
            &mut viewer,
            vec![
                egui::Event::PointerMoved(bubble),
                egui::Event::PointerButton {
                    pos: bubble,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            true,
        );
        draw(
            &mut viewer,
            vec![egui::Event::PointerButton {
                pos: bubble,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            true,
        );
        assert!(viewer.visible);
        assert_eq!(viewer.session_rect, remembered);
        assert!(dirty);
        assert_eq!(profile.routes.len(), 1);
        assert_eq!(profile.routes[0].name, "Test path");
    }
}
