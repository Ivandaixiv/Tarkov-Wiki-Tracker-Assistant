use eframe::egui;
#[derive(Default)]
pub struct Actions {
    pub map: bool,
    pub settings: bool,
    pub toggle_hidden: bool,
    pub map_rect: Option<egui::Rect>,
}
pub fn show(ctx: &egui::Context, hidden: bool, map_open: bool) -> Actions {
    egui::Area::new(egui::Id::new("quick_tools_bar"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-12.0, -12.0))
        .order(egui::Order::Foreground)
        .movable(false)
        .show(ctx, |ui| {
            let mut actions = Actions::default();
            if hidden {
                actions.toggle_hidden = ui
                    .small_button("Show tools")
                    .on_hover_text("Show map and settings controls")
                    .clicked();
                return actions;
            }
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let map = icon(ui, false, map_open);
                    actions.map_rect = Some(map.rect);
                    actions.map = map
                        .on_hover_text(if map_open {
                            "Minimize map"
                        } else {
                            "Map / route planner"
                        })
                        .clicked();
                    actions.toggle_hidden = ui.button("Hide bar").clicked();
                    actions.settings = icon(ui, true, false)
                        .on_hover_text("Settings and backups")
                        .clicked();
                });
            });
            actions
        })
        .inner
}
fn icon(ui: &mut egui::Ui, gear: bool, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::click());
    let visuals = ui.style().interact(&response);
    let fill = if selected {
        ui.visuals().selection.bg_fill
    } else {
        visuals.bg_fill
    };
    let painter = ui.painter();
    painter.rect(rect, 8.0, fill, visuals.bg_stroke);
    let stroke = egui::Stroke::new(1.7_f32, visuals.text_color());
    let center = rect.center();
    if gear {
        painter.circle_stroke(center, 10.0, stroke);
        painter.circle_stroke(center, 4.0, stroke);
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;
            let axis = egui::vec2(angle.cos(), angle.sin());
            painter.line_segment([center + axis * 10.0, center + axis * 14.0], stroke);
        }
    } else {
        let a = rect.min + egui::vec2(9.0, 9.0);
        painter.add(egui::Shape::line(
            vec![
                a + egui::vec2(0.0, 3.0),
                a + egui::vec2(8.0, 0.0),
                a + egui::vec2(16.0, 3.0),
                a + egui::vec2(24.0, 0.0),
                a + egui::vec2(24.0, 23.0),
                a + egui::vec2(16.0, 26.0),
                a + egui::vec2(8.0, 23.0),
                a + egui::vec2(0.0, 26.0),
                a + egui::vec2(0.0, 3.0),
            ],
            stroke,
        ));
        painter.line_segment(
            [a + egui::vec2(8.0, 0.0), a + egui::vec2(8.0, 23.0)],
            stroke,
        );
        painter.line_segment(
            [a + egui::vec2(16.0, 3.0), a + egui::vec2(16.0, 26.0)],
            stroke,
        );
    }
    response
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_toolbar_keeps_a_restore_control_and_no_map_hit_target() {
        let ctx = egui::Context::default();
        let mut actions = Actions::default();
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 760.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input(), |ctx| actions = show(ctx, true, false));
        let output = ctx.run(input(), |ctx| actions = show(ctx, true, false));
        assert!(actions.map_rect.is_none());
        assert!(output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text) if text.galley.text()=="Show tools")));
    }
    #[test]
    fn hide_control_is_clickable_in_the_center_of_the_expanded_bar() {
        let ctx = egui::Context::default();
        let draw = |events| {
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
                    show(ctx, false, false);
                },
            )
        };
        draw(vec![]);
        let output = draw(vec![]);
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == "Hide bar" => {
                    Some(text.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .unwrap();
        draw(vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ]);
        let mut action = Actions::default();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(760.0, 760.0),
                )),
                events: vec![egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ctx| action = show(ctx, false, false),
        );
        assert!(action.toggle_hidden);
        assert!(action.map_rect.unwrap().center().x < point.x);
    }
}
