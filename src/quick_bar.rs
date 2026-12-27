use eframe::egui;
#[derive(Default)]
pub struct Actions {
    pub map: bool,
    pub home: bool,
    #[cfg(test)]
    pub home_rect: Option<egui::Rect>,
    pub settings: bool,
    pub toggle_hidden: bool,
    pub map_rect: Option<egui::Rect>,
}
#[cfg(test)]
pub fn show(ctx: &egui::Context, hidden: bool, map_open: bool) -> Actions {
    show_with_navigation(ctx, hidden, map_open, |_| {})
}
pub fn show_with_navigation(
    ctx: &egui::Context,
    hidden: bool,
    map_open: bool,
    mut navigation: impl FnMut(&mut egui::Ui),
) -> Actions {
    egui::Area::new(egui::Id::new("quick_tools_bar"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-12.0, -12.0))
        .order(egui::Order::Foreground)
        .movable(false)
        .show(ctx, |ui| {
            let mut actions = Actions::default();
            if hidden {
                actions.toggle_hidden = ui
                    .small_button("Show tools")
                    .on_hover_text("Show navigation and tools")
                    .clicked();
                return actions;
            }
            egui::Frame::popup(ui.style())
                .shadow(crate::theme::card_shadow(ui.visuals().dark_mode))
                .show(ui, |ui| {
                    ui.set_max_width((ctx.screen_rect().width() - 48.0).clamp(220.0, 520.0));
                    navigation(ui);
                    ui.horizontal(|ui| {
                        let home = icon(ui, Icon::Home, false);
                        actions.home = home.clone().on_hover_text("Home / traders").clicked();
                        #[cfg(test)]
                        {
                            actions.home_rect = Some(home.rect);
                        }
                        let map = icon(ui, Icon::Map, map_open);
                        actions.map_rect = Some(map.rect);
                        actions.map = map
                            .on_hover_text(if map_open {
                                "Minimize map"
                            } else {
                                "Map / route planner"
                            })
                            .clicked();
                        actions.settings = icon(ui, Icon::Settings, false)
                            .on_hover_text("Settings and backups")
                            .clicked();
                    });
                    actions.toggle_hidden = ui
                        .add_sized(
                            [ui.min_rect().width(), 24.0],
                            egui::Button::new("\u{25BE}").frame(false),
                        )
                        .on_hover_text("Hide navigation bar")
                        .clicked();
                });
            actions
        })
        .inner
}
#[derive(Clone, Copy)]
enum Icon {
    Home,
    Map,
    Settings,
}
fn icon(ui: &mut egui::Ui, kind: Icon, selected: bool) -> egui::Response {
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
    if matches!(kind, Icon::Home) {
        painter.add(egui::Shape::line(
            vec![
                center + egui::vec2(-13.0, -1.0),
                center + egui::vec2(0.0, -12.0),
                center + egui::vec2(13.0, -1.0),
            ],
            stroke,
        ));
        painter.add(egui::Shape::line(
            vec![
                center + egui::vec2(-9.0, -3.0),
                center + egui::vec2(-9.0, 11.0),
                center + egui::vec2(9.0, 11.0),
                center + egui::vec2(9.0, -3.0),
            ],
            stroke,
        ));
        painter.rect_stroke(
            egui::Rect::from_min_size(center + egui::vec2(-3.0, 3.0), egui::vec2(6.0, 8.0)),
            0.0,
            stroke,
        );
    } else if matches!(kind, Icon::Settings) {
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
                egui::epaint::Shape::Text(text) if text.galley.text() == "\u{25BE}" => {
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
        assert!(action.home_rect.unwrap().center().x < action.map_rect.unwrap().center().x);
    }
    #[test]
    fn home_icon_emits_a_home_action() {
        let ctx = egui::Context::default();
        let mut action = Actions::default();
        let mut draw = |events: Vec<egui::Event>| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(760.0, 760.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| action = show(ctx, false, false),
            );
            action.home_rect.unwrap()
        };
        draw(vec![]);
        let point = draw(vec![]).center();
        draw(vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ]);
        draw(vec![egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }]);
        assert!(action.home);
    }
}
