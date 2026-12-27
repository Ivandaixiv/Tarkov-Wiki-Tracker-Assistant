use eframe::egui;
pub fn mission_surface(dark: bool) -> egui::Color32 {
    if dark {
        egui::Color32::from_rgb(45, 48, 54)
    } else {
        egui::Color32::from_rgb(247, 248, 250)
    }
}
pub fn card_shadow(dark: bool) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: egui::vec2(0.0, 2.0),
        blur: 6.0,
        spread: 0.0,
        color: egui::Color32::from_black_alpha(if dark { 58 } else { 24 }),
    }
}
pub fn visuals(dark: bool) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (normal, hover, active, border, foreground) = if dark {
        visuals.panel_fill = egui::Color32::from_rgb(24, 25, 21);
        visuals.window_fill = egui::Color32::from_rgb(35, 36, 30);
        visuals.extreme_bg_color = egui::Color32::from_rgb(16, 18, 15);
        visuals.faint_bg_color = egui::Color32::from_rgb(42, 43, 35);
        (
            egui::Color32::from_rgb(57, 59, 47),
            egui::Color32::from_rgb(76, 78, 59),
            egui::Color32::from_rgb(92, 88, 61),
            egui::Color32::from_rgb(125, 119, 91),
            egui::Color32::from_rgb(226, 220, 199),
        )
    } else {
        visuals.panel_fill = egui::Color32::from_rgb(235, 232, 220);
        visuals.window_fill = egui::Color32::from_rgb(248, 245, 233);
        visuals.extreme_bg_color = egui::Color32::WHITE;
        visuals.faint_bg_color = egui::Color32::from_rgb(225, 222, 207);
        (
            egui::Color32::from_rgb(221, 218, 199),
            egui::Color32::from_rgb(208, 205, 181),
            egui::Color32::from_rgb(191, 188, 155),
            egui::Color32::from_rgb(142, 137, 109),
            egui::Color32::from_rgb(35, 38, 28),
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
    visuals.hyperlink_color = if dark {
        egui::Color32::from_rgb(193, 177, 126)
    } else {
        egui::Color32::from_rgb(102, 83, 35)
    };
    visuals.selection.bg_fill = active;
    visuals.window_shadow = card_shadow(dark);
    visuals
}
pub fn status_fill(status: crate::model::Status, dark: bool) -> egui::Color32 {
    use crate::model::Status;
    match (status, dark) {
        (Status::Complete, true) => egui::Color32::from_rgb(23, 62, 43),
        (Status::Complete, false) => egui::Color32::from_rgb(221, 243, 230),
        (Status::Active, true) => egui::Color32::from_rgb(72, 32, 37),
        (Status::Active, false) => egui::Color32::from_rgb(253, 229, 231),
        (Status::Unmarked, _) => mission_surface(dark),
    }
}
pub fn status_text(status: crate::model::Status, dark: bool) -> egui::Color32 {
    use crate::model::Status;
    match (status, dark) {
        (Status::Complete, true) => egui::Color32::from_rgb(112, 216, 155),
        (Status::Complete, false) => egui::Color32::from_rgb(26, 105, 58),
        (Status::Active, true) => egui::Color32::from_rgb(246, 144, 152),
        (Status::Active, false) => egui::Color32::from_rgb(153, 30, 46),
        (Status::Unmarked, true) => egui::Color32::from_rgb(224, 229, 237),
        (Status::Unmarked, false) => egui::Color32::from_rgb(35, 42, 53),
    }
}
pub fn status_stroke(status: crate::model::Status, dark: bool) -> egui::Stroke {
    let color = if status == crate::model::Status::Unmarked {
        if dark {
            egui::Color32::from_rgb(83, 89, 99)
        } else {
            egui::Color32::from_rgb(183, 190, 200)
        }
    } else {
        status_text(status, dark).gamma_multiply(0.8)
    };
    egui::Stroke::new(1.0_f32, color)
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
            let gray = mission_surface(dark);
            assert!((i32::from(gray.r()) - i32::from(gray.b())).abs() < 12);
        }
    }
}
