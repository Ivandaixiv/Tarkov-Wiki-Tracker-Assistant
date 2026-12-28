use eframe::egui;
#[derive(Default)]
pub struct Actions {
    pub map: bool,
    pub home: bool,
    #[cfg(test)]
    pub home_rect: Option<egui::Rect>,
    #[cfg(test)]
    pub toggle_rect: Option<egui::Rect>,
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
    let progress = ctx.animate_bool_with_time(egui::Id::new("quick_bar_slide"), !hidden, 0.22);
    let height_id = egui::Id::new("quick_bar_last_height");
    let height = ctx.data(|d| d.get_temp::<f32>(height_id)).unwrap_or(64.0);
    let restore = if hidden {
        Some(
            egui::Area::new(egui::Id::new("quick_tools_restore"))
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-12.0, -12.0))
                .order(egui::Order::Foreground)
                .movable(false)
                .show(ctx, |ui| arrow(ui, true))
                .inner,
        )
    } else {
        None
    };
    if hidden && progress <= 0.0 {
        let response = restore.unwrap();
        return Actions {
            toggle_hidden: response.clicked(),
            #[cfg(test)]
            toggle_rect: Some(response.rect),
            ..Default::default()
        };
    }
    let response = egui::Area::new(egui::Id::new("quick_tools_bar"))
        .anchor(
            egui::Align2::RIGHT_BOTTOM,
            egui::vec2(-12.0, -12.0 + (1.0 - progress) * (height + 16.0)),
        )
        .constrain(false)
        .interactable(!hidden)
        .order(egui::Order::Foreground)
        .movable(false)
        .show(ctx, |ui| {
            if hidden {
                ui.disable();
            }
            let mut actions = Actions::default();
            egui::Frame::popup(ui.style())
                .shadow(crate::theme::card_shadow(ui.visuals().dark_mode))
                .show(ui, |ui| {
                    // Stay on one line even with large text or a narrow window.
                    ui.set_max_width((ctx.screen_rect().width() - 48.0).max(120.0));
                    ui.horizontal(|ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("navigation_row")
                            .auto_shrink([true, true])
                            .max_width((ctx.screen_rect().width() - 100.0).max(70.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let home = ui.button("Home");
                                    actions.home = home.clicked();
                                    #[cfg(test)]
                                    {
                                        actions.home_rect = Some(home.rect);
                                    }
                                    navigation(ui);
                                    let map = ui.add(egui::Button::new("Map").selected(map_open));
                                    actions.map_rect = Some(map.rect);
                                    actions.map =
                                        map.on_hover_text("Map / route planner").clicked();
                                    actions.settings = ui.button("Settings").clicked();
                                });
                            });
                        let response = arrow(ui, false);
                        actions.toggle_hidden = response.clicked();
                        #[cfg(test)]
                        {
                            actions.toggle_rect = Some(response.rect);
                        }
                    });
                });
            actions
        });
    ctx.data_mut(|d| d.insert_temp(height_id, response.response.rect.height()));
    let mut actions = response.inner;
    if hidden {
        actions.map_rect = None;
    }
    if let Some(restore) = restore {
        actions.toggle_hidden |= restore.clicked();
        #[cfg(test)]
        {
            actions.toggle_rect = Some(restore.rect);
        }
    }
    actions
}
// Draw the chevron, avoiding missing-font square glyphs and button chrome.
fn arrow(ui: &mut egui::Ui, up: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    let color = ui.style().interact(&response).text_color();
    let center = rect.center();
    let direction = if up { -1.0 } else { 1.0 };
    ui.painter().add(egui::Shape::line(
        vec![
            center + egui::vec2(-6.0, -3.0 * direction),
            center + egui::vec2(0.0, 3.0 * direction),
            center + egui::vec2(6.0, -3.0 * direction),
        ],
        egui::Stroke::new(2.0_f32, color),
    ));
    response.on_hover_text(if up {
        "Show navigation bar"
    } else {
        "Hide navigation bar"
    })
}
pub fn side_arrow(ui: &mut egui::Ui, expanded: bool, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 28.0), egui::Sense::click());
    let center = rect.center();
    let direction = if expanded { -1.0 } else { 1.0 };
    ui.painter().add(egui::Shape::line(
        vec![
            center + egui::vec2(-3.0 * direction, -6.0),
            center + egui::vec2(3.0 * direction, 0.0),
            center + egui::vec2(-3.0 * direction, 6.0),
        ],
        egui::Stroke::new(2.0_f32, ui.style().interact(&response).text_color()),
    ));
    response.on_hover_text(label)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toolbar_slides_down_and_up_instead_of_disappearing() {
        let ctx = egui::Context::default();
        let draw = |time, hidden| {
            let mut actions = Actions::default();
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| actions = show(ctx, hidden, false),
            );
            actions
        };
        draw(0.0, false);
        let top = draw(0.1, false).home_rect.unwrap().top();
        draw(0.12, true);
        let sliding = draw(0.23, true);
        assert!(sliding.home_rect.unwrap().top() > top);
        let hidden = draw(0.6, true);
        assert!(hidden.home_rect.is_none());
        assert!(hidden.toggle_rect.is_some());
        let start = draw(0.62, false).home_rect.unwrap().top();
        let midway = draw(0.73, false).home_rect.unwrap().top();
        let end = draw(1.0, false).home_rect.unwrap().top();
        assert!(start > midway && midway > end, "{start} {midway} {end}");
        assert!((end - top).abs() < 2.0);
    }
    #[test]
    fn navigation_stays_on_one_line_at_large_text_and_narrow_widths() {
        for width in [640.0, 960.0] {
            let ctx = egui::Context::default();
            ctx.style_mut(|s| {
                for font in s.text_styles.values_mut() {
                    font.size = 26.0;
                }
            });
            let mut actions = Actions::default();
            for _ in 0..2 {
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 760.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        actions = show_with_navigation(ctx, false, false, |ui| {
                            for label in ["Profile: PvP", "Missions", "Guide", "Search"] {
                                let _ = ui.button(label);
                            }
                        });
                    },
                );
            }
            let home = actions.home_rect.unwrap();
            let map = actions.map_rect.unwrap();
            assert!((home.center().y - map.center().y).abs() < 1.0);
            assert!(actions.toggle_rect.unwrap().right() <= width);
        }
    }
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
        let _ = ctx.run(input(), |ctx| actions = show(ctx, true, false));
        assert!(actions.map_rect.is_none());
        assert!(actions.toggle_rect.is_some());
    }
    #[test]
    fn drawn_hide_arrow_is_clickable() {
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
        draw(vec![]);
        let mut initial = Actions::default();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(760.0, 760.0),
                )),
                ..Default::default()
            },
            |ctx| initial = show(ctx, false, false),
        );
        let point = initial.toggle_rect.unwrap().center();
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
    fn home_text_emits_a_home_action() {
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
