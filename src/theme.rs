use eframe::egui;

pub fn visuals(dark: bool) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (normal, hover, active, border, foreground) = if dark {
        (
            egui::Color32::from_rgb(43, 64, 87),
            egui::Color32::from_rgb(61, 89, 119),
            egui::Color32::from_rgb(35, 97, 151),
            egui::Color32::from_rgb(106, 138, 170),
            egui::Color32::from_rgb(241, 246, 252),
        )
    } else {
        (
            egui::Color32::from_rgb(210, 226, 243),
            egui::Color32::from_rgb(180, 207, 234),
            egui::Color32::from_rgb(145, 185, 224),
            egui::Color32::from_rgb(66, 103, 143),
            egui::Color32::from_rgb(18, 38, 62),
        )
    };
    for (widget, fill) in [
        (&mut visuals.widgets.inactive, normal),
        (&mut visuals.widgets.hovered, hover),
        (&mut visuals.widgets.active, active),
        (&mut visuals.widgets.open, active),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = egui::Stroke::new(1.0_f32, border);
        widget.fg_stroke.color = foreground;
    }
    visuals.selection.bg_fill = active;
    visuals
}
