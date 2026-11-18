use eframe::egui::{
    self, Color32, CornerRadius, Margin, Stroke, Style, Visuals,
};

pub const BG_VOID: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1F);
pub const BG_ACTIVE: Color32 = Color32::from_rgb(0x27, 0x27, 0x2A);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x3F, 0x3F, 0x46);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x8E, 0x8E, 0x93);
pub const ACCENT_WHITE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const ACCENT_BLACK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

/// Applies a high-contrast `#000` / `#fff` Vercel-inspired theme to `egui`.
pub fn configure_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.panel_fill = BG_VOID;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = BG_VOID;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.code_bg_color = BG_ELEVATED;
    visuals.override_text_color = None;

    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = ACCENT_WHITE;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_BLACK);

    visuals.widgets.noninteractive.bg_fill = BG_VOID;
    visuals.widgets.noninteractive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, ACCENT_WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);

    visuals.widgets.active.bg_fill = BG_ACTIVE;
    visuals.widgets.active.weak_bg_fill = BG_ACTIVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_WHITE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);

    let mut style = Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.window_margin = Margin::same(10);
    ctx.set_style(style);
}

/// High-contrast `#fff` on `#000` primary CTA button for key attention actions.
pub fn primary_button(label: &str) -> egui::Button<'static> {
    egui::Button::new(
        egui::RichText::new(label)
            .color(ACCENT_BLACK)
            .strong(),
    )
    .fill(ACCENT_WHITE)
    .stroke(Stroke::new(1.0, ACCENT_WHITE))
}

/// Elevated `#111` card frame with subtle `#242424` border.
pub fn card_frame(style: &egui::Style) -> egui::Frame {
    egui::Frame::group(style)
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(10))
}
