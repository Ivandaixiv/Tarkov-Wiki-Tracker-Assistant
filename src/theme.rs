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

pub fn status_fill(status: crate::model::Status, dark: bool) -> egui::Color32 {
    use crate::model::Status;
    match (status, dark) {
        (Status::Complete, true) => egui::Color32::from_rgb(23, 62, 43),
        (Status::Complete, false) => egui::Color32::from_rgb(221, 243, 230),
        (Status::Active, true) => egui::Color32::from_rgb(72, 32, 37),
        (Status::Active, false) => egui::Color32::from_rgb(253, 229, 231),
        (Status::Unmarked, true) => egui::Color32::from_rgb(43, 64, 87),
        (Status::Unmarked, false) => egui::Color32::from_rgb(210, 226, 243),
    }
}
pub fn status_text(status: crate::model::Status, dark: bool) -> egui::Color32 {
    use crate::model::Status;
    match (status, dark) {
        (Status::Complete, true) => egui::Color32::from_rgb(112, 216, 155),
        (Status::Complete, false) => egui::Color32::from_rgb(26, 105, 58),
        (Status::Active, true) => egui::Color32::from_rgb(246, 144, 152),
        (Status::Active, false) => egui::Color32::from_rgb(153, 30, 46),
        (Status::Unmarked, true) => egui::Color32::from_rgb(224, 233, 246),
        (Status::Unmarked, false) => egui::Color32::from_rgb(28, 47, 73),
    }
}
pub fn status_stroke(status: crate::model::Status, dark: bool) -> egui::Stroke {
    egui::Stroke::new(1.4_f32, status_text(status, dark))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_and_active_colors_have_clear_semantics_in_both_themes() {
        for dark in [true, false] {
            let green = status_fill(crate::model::Status::Complete, dark);
            let red = status_fill(crate::model::Status::Active, dark);
            assert!(green.g() > green.r());
            assert!(red.r() > red.g());
            assert_ne!(green, red);
        }
    }
}
