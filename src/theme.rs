//! Colour palette, fonts and egui visuals.
//!
//! The window is painted from one flat `Palette`: a floor, a panel on it, a hover fill, a
//! hairline border, one accent and three status colours. The type is IBM Plex, embedded.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

/// Every colour the window paints.
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub border: Color32,
    pub field: Color32,
    pub ink: Color32,
    pub ink_dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x11, 0x12, 0x16),
    panel: Color32::from_rgb(0x18, 0x1A, 0x20),
    raised: Color32::from_rgb(0x20, 0x23, 0x2B),
    border: Color32::from_rgb(0x2B, 0x2E, 0x39),
    field: Color32::from_rgb(0x11, 0x12, 0x16),
    ink: Color32::from_rgb(0xE7, 0xE9, 0xF0),
    ink_dim: Color32::from_rgb(0x9C, 0xA2, 0xB3),
    accent: Color32::from_rgb(0xA5, 0x8C, 0xF5),
    accent_soft: Color32::from_rgb(0x2A, 0x24, 0x47),
    success: Color32::from_rgb(0x5C, 0xC9, 0x8A),
    warning: Color32::from_rgb(0xE0, 0xB0, 0x4A),
    error: Color32::from_rgb(0xEE, 0x7D, 0x76),
};

pub fn bg() -> Color32 {
    DARK.bg
}
pub fn panel() -> Color32 {
    DARK.panel
}
pub fn raised() -> Color32 {
    DARK.raised
}
pub fn border() -> Color32 {
    DARK.border
}
pub fn ink() -> Color32 {
    DARK.ink
}
pub fn ink_dim() -> Color32 {
    DARK.ink_dim
}
pub fn accent() -> Color32 {
    DARK.accent
}
pub fn accent_soft() -> Color32 {
    DARK.accent_soft
}
pub fn success() -> Color32 {
    DARK.success
}
pub fn warning() -> Color32 {
    DARK.warning
}
pub fn error() -> Color32 {
    DARK.error
}

/// Corner radius of every card, button and field, in points.
pub const RADIUS: CornerRadius = CornerRadius::same(6);

/// Stroke width of every border and rule.
pub const HAIRLINE: f32 = 1.0;

/// Gap between widgets, and between a control and its label.
pub const GAP_WIDGETS: f32 = 8.0;
pub const GAP_LABEL: f32 = 4.0;

/// Padding inside a panel and a card.
pub const PANEL_PADDING: i8 = 12;

/// Height of every interactive control.
const CONTROL_H: f32 = 28.0;

/// The type scale, in points.
pub mod size {
    /// Captions, units and small readouts.
    pub const SMALL: f32 = 11.0;
    /// Readings and names.
    pub const VALUE: f32 = 12.0;
    /// Body text and the title of a card.
    pub const BODY: f32 = 13.0;
    /// The name in the top bar.
    pub const TITLE: f32 = 16.0;
}

/// The family of the semibold weight, used for titles.
pub const FONT_SEMIBOLD: &str = "plex-semibold";

/// Install the fonts and the visuals on `ctx`.
pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals(visuals());
    ctx.all_styles_mut(style);
}

/// IBM Plex first, with egui's own fonts behind it for the symbols Plex does not draw.
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let files: [(&str, &[u8]); 4] = [
        (
            "plex-regular",
            include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf"),
        ),
        (
            FONT_SEMIBOLD,
            include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf"),
        ),
        (
            "plex-mono",
            include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
        ),
        (
            "plex-mono-medium",
            include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"),
        ),
    ];
    for (name, bytes) in files {
        fonts.font_data.insert(
            name.to_string(),
            std::sync::Arc::new(egui::FontData::from_static(bytes)),
        );
    }
    let behind =
        |family: &egui::FontFamily| fonts.families.get(family).cloned().unwrap_or_default();
    let sans = behind(&egui::FontFamily::Proportional);
    let mono = behind(&egui::FontFamily::Monospace);
    let first = |name: &str, rest: &[String]| {
        let mut v = vec![name.to_string()];
        v.extend(rest.iter().cloned());
        v
    };
    fonts
        .families
        .insert(egui::FontFamily::Proportional, first("plex-regular", &sans));
    fonts
        .families
        .insert(egui::FontFamily::Monospace, first("plex-mono", &mono));
    fonts.families.insert(
        egui::FontFamily::Name(FONT_SEMIBOLD.into()),
        first(FONT_SEMIBOLD, &sans),
    );
    ctx.set_fonts(fonts);
}

/// One widget state: a fill, a weaker fill for buttons, a border and an ink.
fn widget(
    bg_fill: Color32,
    weak_bg_fill: Color32,
    border: Color32,
    ink: Color32,
) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill,
        weak_bg_fill,
        bg_stroke: Stroke::new(HAIRLINE, border),
        corner_radius: RADIUS,
        fg_stroke: Stroke::new(HAIRLINE, ink),
        expansion: 0.0,
    }
}

/// Everything flat: plain fills with a hairline border, the raised fill under the pointer,
/// and the accent as a ring on hover and a wash when pressed.
fn visuals() -> egui::Visuals {
    let p = &DARK;
    let mut v = egui::Visuals::dark();
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.field;
    v.text_edit_bg_color = Some(p.field);
    v.faint_bg_color = p.raised;
    v.window_stroke = Stroke::new(HAIRLINE, p.border);
    v.window_corner_radius = RADIUS;
    v.menu_corner_radius = RADIUS;
    v.selection.bg_fill = tinted(p.accent, 90);
    v.selection.stroke = Stroke::new(HAIRLINE, p.accent);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.error;
    v.widgets.noninteractive = widget(p.panel, p.panel, p.border, p.ink);
    v.widgets.inactive = widget(p.field, p.panel, p.border, p.ink);
    v.widgets.hovered = widget(p.raised, p.raised, p.accent.gamma_multiply(0.5), p.ink);
    let wash = tinted(p.accent, 60);
    v.widgets.active = widget(wash, wash, p.accent, p.ink);
    v.widgets.open = widget(p.raised, p.raised, p.accent, p.ink);
    v.striped = false;
    v
}

fn style(style: &mut egui::Style) {
    use egui::{FontFamily, FontId, TextStyle};
    style.text_styles = [
        (
            TextStyle::Body,
            FontId::new(size::BODY, FontFamily::Proportional),
        ),
        (
            TextStyle::Button,
            FontId::new(size::VALUE, FontFamily::Proportional),
        ),
        (
            TextStyle::Heading,
            FontId::new(size::TITLE, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(size::VALUE, FontFamily::Monospace),
        ),
        (
            TextStyle::Small,
            FontId::new(size::SMALL, FontFamily::Proportional),
        ),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(GAP_WIDGETS, GAP_LABEL);
    style.spacing.button_padding = egui::vec2(GAP_WIDGETS, GAP_LABEL);
    style.spacing.interact_size.y = CONTROL_H;
}

/// `color` with an unmultiplied alpha byte.
pub fn tinted(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// A title: semibold, in the ink.
pub fn title(s: &str, pt: f32) -> egui::RichText {
    egui::RichText::new(s)
        .font(egui::FontId::new(
            pt,
            egui::FontFamily::Name(FONT_SEMIBOLD.into()),
        ))
        .color(ink())
}

/// A short fact in a rounded wash of `tint`, such as a node's health.
pub fn pill(ui: &mut egui::Ui, text: &str, tint: Color32) -> egui::Response {
    egui::Frame::NONE
        .fill(tinted(tint, 30))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(size::SMALL).color(tint))
        })
        .response
}

/// A headless window for a test that draws text. The fonts bind one frame after they are set,
/// so the first frame installs them and draws nothing.
#[cfg(test)]
pub(crate) fn test_harness<'a>(
    mut app: impl FnMut(&mut egui::Ui) + 'a,
) -> egui_kittest::Harness<'a> {
    let mut ready = false;
    egui_kittest::Harness::new_ui(move |ui| {
        if !ready {
            apply(ui.ctx());
            egui_extras::install_image_loaders(ui.ctx());
            ready = true;
            return;
        }
        app(ui);
    })
}

/// A toggle drawn as a chip: the soft accent wash and the accent ink while on.
pub fn chip(ui: &mut egui::Ui, text: &str, on: bool) -> egui::Response {
    let (fill, ink) = if on {
        (accent_soft(), accent())
    } else {
        (Color32::TRANSPARENT, ink_dim())
    };
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(size::VALUE).color(ink))
            .fill(fill)
            .stroke(Stroke::new(HAIRLINE, if on { accent() } else { border() }))
            .corner_radius(CornerRadius::same(255)),
    )
}
