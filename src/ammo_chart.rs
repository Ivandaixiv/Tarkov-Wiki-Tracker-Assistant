use super::Ammo;
use eframe::egui;
use std::{
    hash::{Hash, Hasher},
    sync::Arc,
};

#[derive(Default)]
pub struct AmmoChart {
    layout: Option<Layout>,
}
struct Label {
    point: egui::Pos2,
    rect: egui::Rect,
    text: Arc<egui::Galley>,
    row: usize,
}
struct Layout {
    key: u64,
    labels: Vec<Label>,
    max_damage: f32,
    max_pen: f32,
}

impl AmmoChart {
    pub fn show(&mut self, ui: &mut egui::Ui, rows: &[&Ammo]) {
        ui.label("Damage → / Penetration ↑ · Every point is labeled · Scroll to explore");
        ui.small("X uses total pellet damage. A single caliber gives a compact chart; All calibers uses a larger scrollable canvas to keep names readable.");
        let font = egui::TextStyle::Small.resolve(ui.style());
        let plotted = rows
            .iter()
            .filter(|a| a.damage_total.is_some() && a.penetration.is_some())
            .count();
        if plotted == 0 {
            ui.label("No ammunition matches this search.");
            return;
        }
        let size = egui::vec2(
            ui.available_width()
                .max(if plotted > 40 { 1400.0 } else { 700.0 }),
            (plotted as f32 * font.size * 0.9 + 100.0).max(400.0),
        );
        let color = ui.visuals().text_color();
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        size.x.to_bits().hash(&mut hash);
        size.y.to_bits().hash(&mut hash);
        font.size.to_bits().hash(&mut hash);
        color.to_array().hash(&mut hash);
        for row in rows {
            row.name.hash(&mut hash);
            row.caliber.hash(&mut hash);
        }
        let key = hash.finish();
        if self
            .layout
            .as_ref()
            .map_or(true, |layout| layout.key != key)
        {
            self.layout = Some(build_layout(ui, rows, size, font.clone(), color, key));
        }
        let layout = self.layout.as_ref().unwrap();
        egui::ScrollArea::both()
            .id_salt("labeled_ammo_chart")
            .max_height(ui.available_height().max(180.0))
            .show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
                let offset = rect.min.to_vec2();
                let painter = ui.painter_at(rect);
                let plot = plot_rect(size).translate(offset);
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
                        format!("{:.0}", layout.max_damage * fraction),
                        font.clone(),
                        color,
                    );
                    painter.text(
                        egui::pos2(plot.left() - 7.0, y),
                        egui::Align2::RIGHT_CENTER,
                        format!("{:.0}", layout.max_pen * fraction),
                        font.clone(),
                        color,
                    );
                }
                let mut hovered = None;
                let mut nearest = 10.0;
                for label in &layout.labels {
                    let point = label.point + offset;
                    let bounds = label.rect.translate(offset);
                    let endpoint = egui::pos2(
                        point.x.clamp(bounds.left(), bounds.right()),
                        point.y.clamp(bounds.top(), bounds.bottom()),
                    );
                    painter.line_segment(
                        [point, endpoint],
                        egui::Stroke::new(0.7_f32, color.gamma_multiply(0.35)),
                    );
                }
                for label in &layout.labels {
                    let point = label.point + offset;
                    painter.circle_filled(point, 3.5, ui.visuals().selection.bg_fill);
                    painter.galley(label.rect.min + offset, label.text.clone(), color);
                    if let Some(pointer) = response.hover_pos() {
                        let distance = pointer.distance(point);
                        if distance < nearest {
                            nearest = distance;
                            hovered = Some(rows[label.row]);
                        }
                    }
                }
                if let Some(ammo) = hovered {
                    response.on_hover_text(format!(
                        "{} / {}\nDamage {} · Pen {}",
                        ammo.name,
                        ammo.caliber,
                        ammo.damage,
                        super::value(ammo.penetration)
                    ));
                }
            });
    }
}
fn plot_rect(size: egui::Vec2) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(48.0, 25.0),
        egui::pos2(size.x - 270.0, size.y - 40.0),
    )
}
fn build_layout(
    ui: &egui::Ui,
    rows: &[&Ammo],
    size: egui::Vec2,
    font: egui::FontId,
    color: egui::Color32,
    key: u64,
) -> Layout {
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
    let plot = plot_rect(size);
    let bounds = egui::Rect::from_min_max(
        egui::pos2(4.0, 4.0),
        egui::pos2(size.x - 4.0, size.y - 42.0),
    );
    let multiple = rows.iter().any(|a| a.caliber != rows[0].caliber);
    let mut labels = Vec::new();
    for (row, ammo) in rows.iter().enumerate() {
        if let (Some(damage), Some(pen)) = (ammo.damage_total, ammo.penetration) {
            let point = egui::pos2(
                plot.left() + damage / max_damage * plot.width(),
                plot.bottom() - pen / max_pen * plot.height(),
            );
            let name = if multiple {
                format!("{} ({})", ammo.name, ammo.caliber)
            } else {
                ammo.name.clone()
            };
            let text = ui.fonts(|fonts| fonts.layout(name, font.clone(), color, 250.0));
            labels.push(Label {
                point,
                rect: egui::Rect::NOTHING,
                text,
                row,
            });
        }
    }
    let points: Vec<egui::Rect> = labels
        .iter()
        .map(|label| egui::Rect::from_center_size(label.point, egui::vec2(9.0, 9.0)))
        .collect();
    let mut occupied = Vec::new();
    for label in &mut labels {
        label.rect = place_label(label.point, label.text.size(), bounds, &occupied, &points);
        occupied.push(label.rect.expand(2.0));
    }
    Layout {
        key,
        labels,
        max_damage,
        max_pen,
    }
}
fn place_label(
    point: egui::Pos2,
    size: egui::Vec2,
    bounds: egui::Rect,
    occupied: &[egui::Rect],
    points: &[egui::Rect],
) -> egui::Rect {
    let fits = |rect: egui::Rect| {
        bounds.contains_rect(rect)
            && !occupied
                .iter()
                .chain(points)
                .any(|other| other.intersects(rect))
    };
    for step in 0..50 {
        let distance = step as f32 * (size.y + 4.0);
        for dy in [distance, -distance] {
            for x in [point.x + 8.0, point.x - size.x - 8.0] {
                let candidate =
                    egui::Rect::from_min_size(egui::pos2(x, point.y - size.y / 2.0 + dy), size);
                if fits(candidate) {
                    return candidate;
                }
            }
        }
    }
    let mut y = bounds.top();
    while y + size.y <= bounds.bottom() {
        let mut x = bounds.left();
        while x + size.x <= bounds.right() {
            let candidate = egui::Rect::from_min_size(egui::pos2(x, y), size);
            if fits(candidate) {
                return candidate;
            }
            x += size.x + 8.0;
        }
        y += size.y + 4.0;
    }
    egui::Rect::from_min_size(point + egui::vec2(8.0, 0.0), size)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_plotted_rounds_have_readable_nonoverlapping_labels() {
        let ctx = egui::Context::default();
        let data = super::super::snapshot().unwrap();
        let rows: Vec<&Ammo> = data.ammo.iter().collect();
        for size in [13.0, 21.0] {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let dimensions = egui::vec2(1400.0, rows.len() as f32 * size * 0.9 + 100.0);
                    let layout = build_layout(
                        ui,
                        &rows,
                        dimensions,
                        egui::FontId::proportional(size),
                        egui::Color32::WHITE,
                        1,
                    );
                    assert_eq!(
                        layout.labels.len(),
                        rows.iter()
                            .filter(|a| a.damage_total.is_some() && a.penetration.is_some())
                            .count()
                    );
                    for (i, label) in layout.labels.iter().enumerate() {
                        assert!(label.text.text().contains(&rows[label.row].name));
                        assert!(egui::Rect::from_min_size(egui::Pos2::ZERO, dimensions)
                            .contains_rect(label.rect));
                        assert!(
                            !layout.labels[..i]
                                .iter()
                                .any(|other| other.rect.intersects(label.rect)),
                            "Label overlap: {}",
                            rows[label.row].name
                        );
                    }
                });
            });
        }
    }
}
