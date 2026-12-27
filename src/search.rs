use eframe::egui;
pub const SEARCH_ID: &str = "global_view_search";
#[derive(Default)]
pub struct Search {
    pub query: String,
    pub visible: bool,
    focus_requested: bool,
}
impl Search {
    pub fn open(&mut self) {
        self.visible = true;
        self.focus_requested = true;
    }
    pub fn reset(&mut self, ctx: &egui::Context) {
        self.query.clear();
        self.visible = false;
        self.focus_requested = false;
        let id = egui::Id::new(SEARCH_ID);
        ctx.memory_mut(|memory| {
            if memory.has_focus(id) {
                memory.surrender_focus(id);
            }
        });
    }
    pub fn prepare(&mut self, ctx: &egui::Context, allow_typing: bool, enabled: bool) {
        if !enabled || !ctx.input(|input| input.focused) {
            return;
        }
        let focused = ctx.memory(|memory| memory.focused());
        let editing =
            focused.is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
        let shortcut =
            ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        let typing=allow_typing&&!editing&&!ctx.memory(|memory|memory.any_popup_open())&&ctx.input(|input|!input.pointer.any_pressed()&&input.events.iter().any(|event|matches!(event,egui::Event::Text(text)|egui::Event::Paste(text) if text.chars().any(|c|!c.is_control()&&!c.is_whitespace()))));
        if shortcut || typing {
            if shortcut {
                ctx.memory_mut(|memory| memory.close_popup());
            }
            self.open();
        }
        if self.visible
            && focused == Some(egui::Id::new(SEARCH_ID))
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.reset(ctx);
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if !self.visible {
            return;
        }
        if std::mem::take(&mut self.focus_requested) {
            ui.ctx()
                .memory_mut(|memory| memory.request_focus(egui::Id::new(SEARCH_ID)));
        }
        let mut close = false;
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .id(egui::Id::new(SEARCH_ID))
                    .hint_text("Search this view")
                    .desired_width((ui.available_width() - 100.0).max(100.0)),
            );
            if ui.button("Close search").clicked() {
                close = true;
            }
        });
        if close {
            self.reset(ui.ctx());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn frame(
        ctx: &egui::Context,
        search: &mut Search,
        notes: &mut String,
        events: Vec<egui::Event>,
        focused: bool,
        mission_area: bool,
        focus_notes: bool,
    ) {
        let _ = ctx.run(
            egui::RawInput {
                events,
                focused,
                ..Default::default()
            },
            |ctx| {
                if focus_notes {
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("notes_editor")));
                }
                search.prepare(ctx, mission_area, true);
                egui::CentralPanel::default().show(ctx, |ui| {
                    search.show(ui);
                    ui.add(egui::TextEdit::singleline(notes).id(egui::Id::new("notes_editor")));
                });
            },
        );
    }
    #[test]
    fn hidden_until_mission_typing_and_preserves_the_first_character() {
        let ctx = egui::Context::default();
        let mut search = Search::default();
        let mut notes = String::new();
        assert!(!search.visible);
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Text("a".into())],
            true,
            true,
            false,
        );
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Text("mmo".into())],
            true,
            true,
            false,
        );
        assert_eq!(search.query, "ammo");
        assert!(search.visible);
        search.reset(&ctx);
        assert!(!search.visible && search.query.is_empty());
    }
    #[test]
    fn editors_other_tabs_and_background_windows_do_not_trigger_typing_search() {
        let ctx = egui::Context::default();
        let mut search = Search::default();
        let mut notes = String::new();
        frame(&ctx, &mut search, &mut notes, vec![], true, true, true);
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Text("my notes".into())],
            true,
            true,
            false,
        );
        assert_eq!(notes, "my notes");
        assert!(!search.visible);
        ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("notes_editor")));
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Text("ammo".into())],
            true,
            false,
            false,
        );
        assert!(!search.visible);
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Text("ammo".into())],
            false,
            true,
            false,
        );
        assert!(!search.visible);
    }
    #[test]
    fn control_f_opens_search_outside_missions() {
        let ctx = egui::Context::default();
        let mut search = Search::default();
        let mut notes = String::new();
        frame(
            &ctx,
            &mut search,
            &mut notes,
            vec![egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
            true,
            false,
            false,
        );
        assert!(search.visible);
    }
}
