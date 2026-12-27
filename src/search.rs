use eframe::egui;

pub const SEARCH_ID: &str = "global_view_search";

// Text is left in egui's event stream so the search editor receives it exactly once.
pub fn field(ui: &mut egui::Ui, text: &mut String, route_typing: bool) {
    let ctx = ui.ctx();
    let focused = ctx.memory(|memory| memory.focused());
    let editing = focused.is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
    let shortcut = ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
    let typing=ctx.input(|input|input.focused && !input.pointer.any_pressed() && input.events.iter().any(|event|matches!(event,egui::Event::Text(value)|egui::Event::Paste(value) if value.chars().any(|c|!c.is_control()))));
    if route_typing && (shortcut || (typing && !editing)) {
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::new(SEARCH_ID)));
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Search");
        ui.add(
            egui::TextEdit::singleline(text)
                .id(egui::Id::new(SEARCH_ID))
                .hint_text("Type to search this view · Ctrl+F")
                .desired_width((ui.available_width() - 90.0).max(120.0)),
        );
        if ui
            .add_enabled(!text.is_empty(), egui::Button::new("Clear"))
            .clicked()
        {
            text.clear();
        }
    });
}

pub fn reset(ctx: &egui::Context, text: &mut String) {
    text.clear();
    if let Some(id) = ctx.memory(|memory| memory.focused()) {
        ctx.memory_mut(|memory| memory.surrender_focus(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        focused: bool,
        text: &mut String,
        notes: &mut String,
        focus_notes: bool,
    ) {
        let _ = ctx.run(
            egui::RawInput {
                focused,
                events,
                ..Default::default()
            },
            |ctx| {
                if focus_notes {
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("notes_editor")));
                }
                egui::CentralPanel::default().show(ctx, |ui| {
                    field(ui, text, true);
                    ui.add(egui::TextEdit::singleline(notes).id(egui::Id::new("notes_editor")));
                });
            },
        );
    }
    #[test]
    fn typing_starts_search_without_losing_or_duplicating_the_first_character() {
        let ctx = egui::Context::default();
        let mut query = String::new();
        let mut notes = String::new();
        frame(
            &ctx,
            vec![egui::Event::Text("a".into())],
            true,
            &mut query,
            &mut notes,
            false,
        );
        frame(
            &ctx,
            vec![egui::Event::Text("mmo".into())],
            true,
            &mut query,
            &mut notes,
            false,
        );
        assert_eq!(query, "ammo");
        assert!(notes.is_empty());
        reset(&ctx, &mut query);
        assert!(query.is_empty());
    }
    #[test]
    fn active_text_editors_and_unfocused_windows_do_not_feed_search() {
        let ctx = egui::Context::default();
        let mut query = String::new();
        let mut notes = String::new();
        frame(&ctx, vec![], true, &mut query, &mut notes, true);
        frame(
            &ctx,
            vec![egui::Event::Text("my notes".into())],
            true,
            &mut query,
            &mut notes,
            false,
        );
        assert_eq!(notes, "my notes");
        assert!(query.is_empty());
        reset(&ctx, &mut query);
        frame(
            &ctx,
            vec![egui::Event::Text("x".into())],
            false,
            &mut query,
            &mut notes,
            false,
        );
        assert!(query.is_empty());
    }
}
