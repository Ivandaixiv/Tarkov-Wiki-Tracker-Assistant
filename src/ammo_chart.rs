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
        ui.label("X axis: Damage (total HP) · Y axis: Penetration power · Scroll sideways for high-damage rounds");
        ui.small("Fixed linear scale: 6 pixels per damage, 7 per penetration point. The 40mm round extends the canvas instead of squeezing other ammunition. Every point remains labeled.");
        let font = egui::TextStyle::Small.resolve(ui.style());
        let plotted = rows
            .iter()
            .filter(|a| a.damage_total.is_some() && a.penetration.is_some())
            .count();
        if plotted == 0 {
            ui.label("No ammunition matches this search.");
            return;
        }
        let size = chart_size(rows);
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
                let stroke = egui::Stroke::new(1.4_f32, color);
                painter.line_segment([plot.left_top(), plot.left_bottom()], stroke);
                painter.line_segment([plot.left_bottom(), plot.right_bottom()], stroke);
                for damage in (0..=layout.max_damage as u32).step_by(100) {
                    let x = plot.left() + damage as f32 * DAMAGE_PIXELS;
                    painter.line_segment(
                        [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                        ui.visuals().widgets.noninteractive.bg_stroke,
                    );
                    painter.text(
                        egui::pos2(x, plot.bottom() + 8.0),
                        egui::Align2::CENTER_TOP,
                        damage,
                        font.clone(),
                        color,
                    );
                }
                for pen in (0..=layout.max_pen as u32).step_by(20) {
                    let y = plot.bottom() - pen as f32 * PEN_PIXELS;
                    painter.line_segment(
                        [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
                        ui.visuals().widgets.noninteractive.bg_stroke,
                    );
                    painter.text(
                        egui::pos2(plot.left() - 7.0, y),
                        egui::Align2::RIGHT_CENTER,
                        pen,
                        font.clone(),
                        color,
                    );
                }
                painter.text(
                    egui::pos2(plot.left(), rect.top() + 2.0),
                    egui::Align2::LEFT_TOP,
                    "Y: Penetration",
                    font.clone(),
                    color,
                );
                painter.text(
                    egui::pos2(plot.left() + 260.0, plot.bottom() + 35.0),
                    egui::Align2::CENTER_TOP,
                    "X: Damage (total HP)",
                    font.clone(),
                    color,
                );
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
const DAMAGE_PIXELS: f32 = 6.0;
const PEN_PIXELS: f32 = 7.0;
fn axis_limits(rows: &[&Ammo]) -> (f32, f32) {
    let damage = rows
        .iter()
        .filter_map(|a| a.damage_total)
        .fold(200.0_f32, f32::max);
    let pen = rows
        .iter()
        .filter_map(|a| a.penetration)
        .fold(120.0_f32, f32::max);
    ((damage / 100.0).ceil() * 100.0, (pen / 20.0).ceil() * 20.0)
}
fn chart_size(rows: &[&Ammo]) -> egui::Vec2 {
    let (damage, pen) = axis_limits(rows);
    egui::vec2(
        48.0 + damage * DAMAGE_PIXELS + 270.0,
        25.0 + pen * PEN_PIXELS + 70.0,
    )
}

fn plot_rect(size: egui::Vec2) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(48.0, 25.0),
        egui::pos2(size.x - 270.0, size.y - 70.0),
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
    let (max_damage, max_pen) = axis_limits(rows);
    let plot = plot_rect(size);
    let bounds = egui::Rect::from_min_max(
        egui::pos2(4.0, 4.0),
        egui::pos2(size.x - 4.0, size.y - 72.0),
    );
    let multiple = rows.iter().any(|a| a.caliber != rows[0].caliber);
    let mut labels = Vec::new();
    for (row, ammo) in rows.iter().enumerate() {
        if let (Some(damage), Some(pen)) = (ammo.damage_total, ammo.penetration) {
            let point = egui::pos2(
                plot.left() + damage * DAMAGE_PIXELS,
                plot.bottom() - pen * PEN_PIXELS,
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
                    let dimensions = chart_size(&rows);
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
    #[test]
    fn grenade_extends_scroll_width_without_compressing_regular_rounds() {
        let data = super::super::snapshot().unwrap();
        let all: Vec<&Ammo> = data.ammo.iter().collect();
        let regular: Vec<&Ammo> = all
            .iter()
            .copied()
            .filter(|a| a.damage_total.unwrap_or(0.0) < 1000.0)
            .collect();
        assert!(chart_size(&all).x > 14000.0);
        assert!(chart_size(&regular).x < 5000.0);
        let x_all = plot_rect(chart_size(&all)).left() + 60.0 * DAMAGE_PIXELS;
        let x_regular = plot_rect(chart_size(&regular)).left() + 60.0 * DAMAGE_PIXELS;
        assert_eq!(x_all, x_regular);
        assert_eq!(axis_limits(&all).1, 120.0);
    }
}
