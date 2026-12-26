use crate::model::Entry;
use eframe::egui;
use std::{io::Cursor, sync::mpsc};

#[path = "map_assets.rs"]
mod assets;

pub struct MapAsset {
    pub name: &'static str,
    pub source: &'static str,
    pub bytes: &'static [u8],
}

type DecodeResult = Result<egui::ColorImage, String>;

pub struct MapViewer {
    visible: bool,
    title: String,
    objectives: Vec<String>,
    suggested: Vec<String>,
    selected: usize,
    loaded: Option<usize>,
    texture: Option<egui::TextureHandle>,
    pending: Option<mpsc::Receiver<DecodeResult>>,
    error: String,
    zoom: f32,
    fit: bool,
    pan: egui::Vec2,
}

impl Default for MapViewer {
    fn default() -> Self {
        Self {
            visible: false,
            title: String::new(),
            objectives: Vec::new(),
            suggested: Vec::new(),
            selected: 0,
            loaded: None,
            texture: None,
            pending: None,
            error: String::new(),
            zoom: 1.0,
            fit: true,
            pan: egui::Vec2::ZERO,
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
    let size = [image.width() as usize, image.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        image.as_raw(),
    ))
}

impl MapViewer {
    pub fn open_library(&mut self) {
        self.title = "Map library".into();
        self.objectives.clear();
        self.suggested.clear();
        self.visible = true;
    }

    pub fn open(&mut self, entry: &Entry) {
        self.title = entry.title.clone();
        self.objectives = entry.objectives.iter().map(|o| o.text.clone()).collect();
        self.suggested = entry.maps.clone();
        let selected = assets::MAPS
            .iter()
            .position(|map| entry.maps.iter().any(|name| name == map.name));
        if let Some(index) = selected {
            self.selected = index;
        }
        self.visible = true;
    }

    fn release(&mut self) {
        self.texture = None;
        self.pending = None;
        self.loaded = None;
        self.error.clear();
    }

    fn load(&mut self, ctx: &egui::Context) {
        // Single flight, one decoded image and one texture; never preload the catalog.
        self.texture = None;
        self.error.clear();
        self.loaded = Some(self.selected);
        self.fit = true;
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

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        settings: &mut crate::model::Settings,
        dirty: &mut bool,
    ) {
        if !self.visible {
            return;
        }
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.pending = None;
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
                    self.error =
                        "Map worker ended unexpectedly. Close and reopen the map to retry.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.loaded != Some(self.selected) && self.pending.is_none() {
            self.load(ctx);
        }
        let mut open = self.visible;
        egui::Window::new(format!("Mission map - {}",self.title))
            .id(egui::Id::new("embedded_map_window"))
            .open(&mut open).default_size([920.0,680.0]).min_size([400.0,300.0])
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(self.pending.is_none(),|ui| {
                        egui::ComboBox::from_id_salt("map_choice").selected_text(assets::MAPS[self.selected].name).show_ui(ui,|ui| {
                            for (index,map) in assets::MAPS.iter().enumerate() {
                                ui.selectable_value(&mut self.selected,index,map.name);
                            }
                        });
                    });
                    if ui.button("Fit map").clicked(){self.fit=true;}
                    *dirty |= ui.add(egui::Slider::new(&mut settings.wheel_sensitivity,0.2..=3.0).text("Wheel sensitivity")).changed();
                    if ui.add(egui::Slider::new(&mut self.zoom,0.02..=4.0).text("Zoom")).changed(){self.fit=false;}
                });
                if self.suggested.is_empty() {
                    ui.small("No fixed map identified for this mission. Choose a location if applicable.");
                } else {
                    ui.small(format!("Locations mentioned by objectives: {}",self.suggested.join(", ")));
                }
                egui::CollapsingHeader::new("Mission objectives / directions").show(ui,|ui| {
                    egui::ScrollArea::vertical().id_salt("map_objectives").max_height(120.0).show(ui,|ui| {
                        for objective in &self.objectives {ui.label(objective);}
                    });
                });
                ui.small("Offline reference map. Objective pins are not verified; use the mission directions and map labels. Wheel to zoom under the pointer; drag to pan.");
                ui.hyperlink_to("Map creator and source",assets::MAPS[self.selected].source);
                if let Some(texture) = &self.texture {
                    let size = texture.size_vec2();
                    let available = egui::vec2(ui.available_width().max(1.0), ui.available_height().max(180.0));
                    let (rect, response) = ui.allocate_exact_size(available,egui::Sense::drag());
                    if self.fit {
                        self.zoom=(rect.width()/size.x).min(rect.height()/size.y).min(1.0);
                        self.pan=egui::Vec2::ZERO;
                    }
                    if response.hovered() {
                        let wheel=ui.input_mut(|input| {
                            let delta=input.raw_scroll_delta.y;
                            input.raw_scroll_delta=egui::Vec2::ZERO;
                            input.smooth_scroll_delta=egui::Vec2::ZERO;
                            delta
                        });
                        if wheel != 0.0 {
                            let pointer=response.hover_pos().unwrap_or(rect.center())-rect.center();
                            let (zoom,pan)=wheel_zoom(self.zoom,self.pan,pointer,wheel,settings.wheel_sensitivity);
                            self.zoom=zoom;self.pan=pan;self.fit=false;
                        }
                    }
                    if response.dragged() {self.pan+=response.drag_delta();self.fit=false;}
                    let image_rect=egui::Rect::from_center_size(rect.center()+self.pan,size*self.zoom);
                    let painter=ui.painter().with_clip_rect(rect);
                    painter.rect_filled(rect,0.0,ui.visuals().extreme_bg_color);
                    painter.image(texture.id(),image_rect,egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),egui::Color32::WHITE);
                } else if self.pending.is_some() {ui.label("Loading offline map…");}
                if !self.error.is_empty(){ui.colored_label(ui.visuals().error_fg_color,&self.error);}
            });
        if self.selected != self.loaded.unwrap_or(self.selected) && self.pending.is_none() {
            ctx.request_repaint();
        }
        if !open {
            self.visible = false;
            self.release();
        }
    }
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
}
