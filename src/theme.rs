//! Design tokens. Every colour, radius and target size in the shell comes from here
//! (docs/ui-guidelines.md).
//!
//! Three palettes share these roles: Graphite (dark, the default), Light (ADR 0077) and high
//! contrast (ADR 0022). The look (ADR 0008): graphite neutrals, geometric controls, borders only where they separate
//! layout regions, flat buttons, and vibrant colour spent where it carries meaning (timeline
//! blocks, playhead, selection). Corners follow the role of a shape, not one global value:
//! structure is square, controls are softened slightly, floating surfaces are rounder.

use crate::own::{Button, Controls as _};
use egui::{Color32, CornerRadius, Shadow, Stroke, Visuals};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy)]
pub struct Tokens {
    /// Menu bar, status bar: the frame around the work.
    pub chrome: Color32,
    pub panel: Color32,
    /// Panel headers, alternate rows, windows.
    pub panel_alt: Color32,
    /// Raised surfaces: buttons at rest.
    pub header: Color32,
    /// Buttons under the pointer.
    pub hover: Color32,
    /// The active tool or a toggle that is on: a lighter block, its icon in `on_active`.
    pub active: Color32,
    pub on_active: Color32,
    /// Icons at rest: a step down from `icon_hot` so the active one stands out.
    pub icon: Color32,
    /// Icons under the pointer.
    pub icon_hot: Color32,
    /// Inset surfaces: text and number fields.
    pub field: Color32,
    /// Lines between layout regions and around popups.
    pub border: Color32,
    /// Edges of checkboxes and radio buttons (≥ 3:1 so the unticked state is visible).
    pub control_edge: Color32,
    /// Fine grid lines inside a region (timeline cells, row rules).
    pub separator: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    /// Selection, focus, active tool.
    pub accent: Color32,
    pub accent_dim: Color32,
    /// Accent-coloured text (the current frame, links, prompts): the accent lightened until it
    /// reads at 4.5:1 on the panels.
    pub accent_text: Color32,
    /// Text and icons on filled `accent` and `danger` buttons (Save, Delete, Restore).
    pub on_fill: Color32,
    /// Dark marks drawn on vibrant blocks (keyframe dots, tween arrows, labels, the number on
    /// the playhead's flag).
    pub ink: Color32,
    pub pasteboard: Color32,
    pub stage_shadow: Color32,
    /// Timeline: empty span.
    pub span_empty: Color32,
    /// Timeline: frame cells of the active layer.
    pub row_active: Color32,
    /// Under what is chosen in a list, a tree or a row of choices.
    pub row_selected: Color32,
    /// Timeline: classic tween span (violet), shape tween span (amber) and motion tween span
    /// (sky blue, also its curves in the Motion Editor).
    pub tween: Color32,
    pub tween_shape: Color32,
    pub tween_motion: Color32,
    /// Timeline: a sound's waveform on an empty span (on artwork spans it is drawn in ink).
    pub waveform: Color32,
    pub playhead: Color32,
    pub selection: Color32,
    /// Destructive buttons.
    pub danger: Color32,
    pub error: Color32,
    pub ok: Color32,
    /// Shape hint markers on the stage (ADR 0023): not on an edge yet (rose), placed on the
    /// tween's first keyframe (amber, like the shape tween span) and on its last (mint).
    pub hint_unplaced: Color32,
    pub hint_start: Color32,
    pub hint_end: Color32,
    /// Onion skin (ADR 0047): frames before the playhead (blue, as Animate users know it) and
    /// after it (green); the defaults the onion menu can change. Also the ruler's markers.
    pub onion_past: Color32,
    pub onion_future: Color32,
    /// A symbol's 9-slice guides while it is open for editing (ADR 0055), dashed over a light
    /// underlay so they read on any artwork.
    pub slice_guide: Color32,
    /// A button's hit area (ADR 0057): laid over its other states while it is open for editing,
    /// and over the movie in Test Movie's Show Hit Areas, at [`HIT_AREA_ALPHA`].
    pub hit_area: Color32,
    /// Library symbol kinds.
    pub kind_graphic: Color32,
    pub kind_movie_clip: Color32,
    pub kind_button: Color32,
    /// Buttons and fields carry a visible `control_edge` (WCAG 1.4.11: a control's boundary at
    /// 3:1). Off in the graphite look, where fills and hover carry it; on in high contrast.
    pub control_outline: bool,
    /// A light-on-dark palette (Graphite, high contrast) or dark-on-light (Light, ADR 0077): which
    /// of egui's base looks the widgets start from (text cursor, scroll bars, resize grips).
    pub dark: bool,
    /// Buttons and fields carry a hairline in `border` at rest. No look turns it on: a control is a
    /// fill a shade off its background, never an outline.
    pub control_hairline: bool,
    /// Timeline: the tint on every fifth frame column (a whisper of light on dark, of shade on
    /// light).
    pub cell_tint: Color32,
    /// The line around the stage, where it meets the pasteboard.
    pub stage_edge: Color32,
    /// Opacity of the shadow under windows and under menus and tooltips (black).
    pub window_shadow: u8,
    pub popup_shadow: u8,
    /// Corner radii by role (see `Shape` below).
    pub radius_control: u8,
    pub radius_menu: u8,
    pub radius_window: u8,
}

/// Corner shapes are chosen by what a surface *is*:
///
/// * **Structure is square** (`0.0`): panels, section bands, the timeline grid and its blocks,
///   selections, the stage. They tile against each other; rounding would leave gaps.
/// * **Controls are softened** (`radius_control`): buttons, fields, tools, list highlights,
///   swatches, the playhead flag. Rectangular and geometric, but not sharp.
/// * **Floating surfaces are rounder** (`radius_menu`, `radius_window`): menus, tooltips,
///   dialogs and windows sit above the work, and their shape says so.
/// * **Round only where the thing is round**: keyframe dots, dials, onion-skin marks.
pub const SQUARE: f32 = 0.0;

/// The Nodalia Design Language's palettes with Ánima's accent: Dark and Light take their
/// surfaces, text, borders, controls and accent from them; the timeline's and the stage's own
/// colours stay Ánima's.
///
/// Dark is one ladder of cool greys, the same as Toma's: the window, the islands on it, the controls
/// resting on them, and those under the pointer or chosen. Every control is a shade lighter than its
/// island, never a well.
pub const ND: nodalia_theme::Palette = {
    let mut p = nodalia_theme::Mode::Dark.palette_with(nodalia_theme::Accent::Anima);
    p.surface_window = tone(0x17181c);
    p.surface_panel = tone(0x23252b);
    p.surface_raised = tone(0x2a2c33);
    p.surface_overlay = tone(0x2a2c33);
    p.surface_sunken = tone(0x1d1f24);
    p.control_bg = tone(0x2e3138);
    p.control_field_bg = tone(0x2e3138);
    p.control_bg_hover = tone(0x383b44);
    p.control_bg_pressed = tone(0x434752);
    p.border_subtle = tone(0x31343c);
    p.text_tertiary = tone(0x9da1af);
    p
};
pub const NL: nodalia_theme::Palette = nodalia_theme::Mode::Light.palette_with(nodalia_theme::Accent::Anima);

/// A step of the dark ladder, `0xrrggbb`.
const fn tone(hex: u32) -> nodalia_theme::Rgba {
    nodalia_theme::Rgba::new((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

/// An NDL colour (opaque) as egui's.
const fn ndl(c: nodalia_theme::Rgba) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

/// The graphite look (ADR 0008), the default.
pub const GRAPHITE: Tokens = Tokens {
    chrome: ndl(ND.surface_window),
    panel: ndl(ND.surface_panel),
    panel_alt: ndl(ND.surface_raised),
    header: ndl(ND.control_bg),
    hover: ndl(ND.control_bg_hover),
    active: ndl(ND.control_bg_pressed),
    on_active: ndl(ND.text_primary),
    icon: ndl(ND.text_secondary),
    icon_hot: ndl(ND.text_primary),
    field: ndl(ND.control_field_bg),
    border: ndl(ND.border_subtle),
    control_edge: ndl(ND.border_strong),
    separator: ndl(ND.border_subtle),
    text: ndl(ND.text_primary),
    text_dim: ndl(ND.text_secondary),
    // ≥ 4.5:1 on every surface up to `header`, so even hints stay readable.
    text_faint: ndl(ND.text_tertiary),
    // Ánima's violet (its icon's, assets/app-icon/README.md), a step lighter for 3:1 focus rings.
    accent: ndl(ND.accent_default),
    accent_dim: ndl(ND.accent_subtle),
    accent_text: ndl(ND.accent_text),
    on_fill: ndl(ND.text_on_accent),
    ink: Color32::from_rgb(0x0e, 0x0e, 0x10),
    pasteboard: ndl(ND.surface_panel),
    stage_shadow: Color32::from_black_alpha(150),
    span_empty: Color32::from_rgb(0x3a, 0x3d, 0x47),
    row_active: Color32::from_rgb(0x2c, 0x2f, 0x37),
    row_selected: ndl(ND.control_bg_pressed),
    tween: Color32::from_rgb(0x8a, 0x5c, 0xff),
    tween_shape: Color32::from_rgb(0xf2, 0xa1, 0x3b),
    tween_motion: Color32::from_rgb(0x4c, 0xb8, 0xf5),
    waveform: Color32::from_rgb(0x7c, 0xc4, 0xff),
    playhead: ndl(ND.accent_default),
    selection: Color32::from_rgb(0x2e, 0x66, 0xf0),
    danger: Color32::from_rgb(0xf2, 0x5c, 0x4f),
    error: Color32::from_rgb(0xff, 0x6e, 0x60),
    ok: Color32::from_rgb(0x5f, 0xe0, 0x9a),
    hint_unplaced: Color32::from_rgb(0xff, 0x5c, 0x8a),
    hint_start: Color32::from_rgb(0xff, 0xc2, 0x3d),
    hint_end: Color32::from_rgb(0x4f, 0xe3, 0xa8),
    onion_past: Color32::from_rgb(0x4f, 0x8d, 0xff),
    onion_future: Color32::from_rgb(0x4c, 0xd0, 0x7d),
    slice_guide: Color32::from_rgb(0xd9, 0x3c, 0xc4),
    hit_area: Color32::from_rgb(0x1f, 0xc8, 0x8c),
    kind_graphic: Color32::from_rgb(0x22, 0xc7, 0xa9),
    kind_movie_clip: Color32::from_rgb(0x5a, 0x8f, 0xff),
    kind_button: Color32::from_rgb(0xff, 0xb5, 0x3d),
    control_outline: false,
    dark: true,
    control_hairline: false,
    cell_tint: Color32::from_rgba_premultiplied(6, 6, 6, 6),
    stage_edge: Color32::from_black_alpha(160),
    window_shadow: 150,
    popup_shadow: 130,
    radius_control: 8,
    radius_menu: 10,
    radius_window: 16,
};

/// High contrast (ADR 0022): the same roles on black, with white text, a yellow accent for
/// focus, selection and the active tool, outlined controls and brighter timeline blocks. Every
/// pair a role puts together meets WCAG AA (text 4.5:1, most of it 7:1 and more; UI parts 3:1),
/// checked by `guidelines_tests`.
pub const HIGH_CONTRAST: Tokens = Tokens {
    chrome: Color32::from_rgb(0x00, 0x00, 0x00),
    panel: Color32::from_rgb(0x00, 0x00, 0x00),
    panel_alt: Color32::from_rgb(0x10, 0x10, 0x10),
    header: Color32::from_rgb(0x1c, 0x1c, 0x1c),
    hover: Color32::from_rgb(0x38, 0x38, 0x38),
    active: Color32::from_rgb(0xff, 0xd8, 0x1a),
    on_active: Color32::from_rgb(0x00, 0x00, 0x00),
    icon: Color32::from_rgb(0xff, 0xff, 0xff),
    icon_hot: Color32::from_rgb(0xff, 0xd8, 0x1a),
    field: Color32::from_rgb(0x00, 0x00, 0x00),
    border: Color32::from_rgb(0x9a, 0x9a, 0x9a),
    control_edge: Color32::from_rgb(0xd6, 0xd6, 0xd6),
    separator: Color32::from_rgb(0x44, 0x44, 0x44),
    text: Color32::from_rgb(0xff, 0xff, 0xff),
    text_dim: Color32::from_rgb(0xe8, 0xe8, 0xe8),
    text_faint: Color32::from_rgb(0xc8, 0xc8, 0xc8),
    accent: Color32::from_rgb(0xff, 0xd8, 0x1a),
    accent_dim: Color32::from_rgb(0x4d, 0x3d, 0x00),
    accent_text: Color32::from_rgb(0xff, 0xd8, 0x1a),
    on_fill: Color32::from_rgb(0x00, 0x00, 0x00),
    ink: Color32::from_rgb(0x00, 0x00, 0x00),
    pasteboard: Color32::from_rgb(0x1c, 0x1c, 0x1c),
    stage_shadow: Color32::from_black_alpha(200),
    span_empty: Color32::from_rgb(0x26, 0x26, 0x26),
    row_active: Color32::from_rgb(0x1f, 0x1a, 0x00),
    row_selected: Color32::from_rgb(0x4d, 0x3d, 0x00),
    tween: Color32::from_rgb(0xb3, 0x99, 0xff),
    tween_shape: Color32::from_rgb(0xff, 0xb8, 0x5c),
    tween_motion: Color32::from_rgb(0x6b, 0xd0, 0xff),
    waveform: Color32::from_rgb(0x8f, 0xd3, 0xff),
    playhead: Color32::from_rgb(0xff, 0x6a, 0x5c),
    // Drawn over the artwork, which is usually light: a deep blue stays visible on white.
    selection: Color32::from_rgb(0x1f, 0x5b, 0xff),
    danger: Color32::from_rgb(0xff, 0x70, 0x63),
    error: Color32::from_rgb(0xff, 0x9a, 0x8f),
    ok: Color32::from_rgb(0x74, 0xff, 0xb0),
    hint_unplaced: Color32::from_rgb(0xff, 0x7a, 0xa3),
    hint_start: Color32::from_rgb(0xff, 0xd8, 0x1a),
    hint_end: Color32::from_rgb(0x74, 0xff, 0xb0),
    onion_past: Color32::from_rgb(0x6f, 0xa8, 0xff),
    onion_future: Color32::from_rgb(0x5c, 0xf0, 0x9a),
    slice_guide: Color32::from_rgb(0xff, 0x6e, 0xe6),
    hit_area: Color32::from_rgb(0x3d, 0xff, 0xb0),
    kind_graphic: Color32::from_rgb(0x3d, 0xf0, 0xcf),
    kind_movie_clip: Color32::from_rgb(0x85, 0xad, 0xff),
    kind_button: Color32::from_rgb(0xff, 0xc8, 0x5c),
    control_outline: true,
    dark: true,
    control_hairline: false,
    cell_tint: Color32::from_rgba_premultiplied(6, 6, 6, 6),
    stage_edge: Color32::from_black_alpha(160),
    window_shadow: 150,
    popup_shadow: 130,
    radius_control: 8,
    radius_menu: 10,
    radius_window: 16,
};

/// A colour written as a hex triplet, `0xrrggbb`, as the light palette is specified (ADR 0077).
const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The light look (ADR 0077): designed for daylight, not the dark one inverted. Cool paper greys
/// a step apart (the frame darkest, raised surfaces lightest, fields white), near-black ink for
/// text, hairlines on controls, soft shadows. Colour still goes where it means something, but in
/// deeper mid-tones: the timeline's mint, violet, amber and sky blocks sit at 3:1 against the
/// panels and keep dark marks at 4.5:1, the same rules Graphite meets.
pub const LIGHT: Tokens = Tokens {
    chrome: ndl(NL.surface_window),
    panel: ndl(NL.surface_panel),
    panel_alt: ndl(NL.surface_sunken),
    header: ndl(NL.control_bg),
    hover: ndl(NL.control_bg_hover),
    active: ndl(NL.control_bg_pressed),
    on_active: ndl(NL.text_primary),
    icon: ndl(NL.text_secondary),
    icon_hot: ndl(NL.text_primary),
    field: ndl(NL.control_field_bg),
    border: ndl(NL.border_subtle),
    control_edge: ndl(NL.border_strong),
    separator: ndl(NL.surface_sunken),
    text: ndl(NL.text_primary),
    text_dim: ndl(NL.text_secondary),
    text_faint: rgb(0x555b6e),
    accent: ndl(NL.accent_default),
    accent_dim: ndl(NL.accent_subtle),
    accent_text: ndl(NL.accent_text),
    on_fill: ndl(NL.text_on_accent),
    ink: rgb(0x101014),
    pasteboard: ndl(NL.control_bg_pressed),
    stage_shadow: Color32::from_black_alpha(34),
    span_empty: rgb(0xdbdbe2),
    row_active: rgb(0xf0f0f5),
    row_selected: ndl(NL.control_bg_pressed),
    tween: rgb(0x8f6cf5),
    tween_shape: rgb(0xb97a12),
    tween_motion: rgb(0x2e8fcf),
    waveform: rgb(0x1a5ca8),
    playhead: ndl(NL.accent_default),
    selection: rgb(0x2457e0),
    danger: rgb(0xc42e26),
    error: rgb(0xb8261c),
    ok: rgb(0x126e3e),
    hint_unplaced: rgb(0xf05582),
    hint_start: rgb(0xf2a51f),
    hint_end: rgb(0x2fc88c),
    onion_past: rgb(0x2f6ce6),
    onion_future: rgb(0x1f9a50),
    slice_guide: rgb(0xc42fb0),
    hit_area: rgb(0x13b07a),
    kind_graphic: rgb(0x128a74),
    kind_movie_clip: rgb(0x2f62d8),
    kind_button: rgb(0xb06c08),
    control_outline: false,
    dark: false,
    control_hairline: false,
    cell_tint: Color32::from_black_alpha(9),
    stage_edge: Color32::from_black_alpha(70),
    window_shadow: 46,
    popup_shadow: 40,
    radius_control: 8,
    radius_menu: 10,
    radius_window: 16,
};

/// Which palette the interface uses (Preferences › Appearance › Theme).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Palette {
    /// Dark (Graphite), the default look. (Saved under its old name, so older files still open.)
    #[default]
    Graphite,
    HighContrast,
    /// Light (ADR 0077).
    Light,
}

impl Palette {
    /// The palettes Preferences offers, in the order it lists them: name and a one-line note.
    pub const ALL: [(Palette, &'static str, &'static str); 3] = [
        (Palette::Graphite, tr_noop!("Dark (Graphite)"), tr_noop!("The standard dark look: graphite panels, colour where it means something.")),
        (Palette::Light, tr_noop!("Light"), tr_noop!("Light grey panels and dark text, for bright rooms and eyes that find dark interfaces hard.")),
        (Palette::HighContrast, tr_noop!("High contrast"), tr_noop!("White text on black, a yellow focus and selection colour, outlined controls.")),
    ];

    pub fn tokens(self) -> &'static Tokens {
        match self {
            Palette::Graphite => &GRAPHITE,
            Palette::HighContrast => &HIGH_CONTRAST,
            Palette::Light => &LIGHT,
        }
    }

    fn index(self) -> u8 {
        match self {
            Palette::Graphite => 0,
            Palette::HighContrast => 1,
            Palette::Light => 2,
        }
    }
}

/// The palette in use. Process-wide view state, like the interface scale: one window, one look.
#[cfg(not(test))]
static ACTIVE: AtomicU8 = AtomicU8::new(0);

// Tests run side by side on threads of one process, each with its own app: each keeps its own
// palette, so switching themes in one never shows in another.
#[cfg(test)]
thread_local! {
    static ACTIVE: AtomicU8 = const { AtomicU8::new(0) };
}

fn active() -> u8 {
    #[cfg(not(test))]
    return ACTIVE.load(Ordering::Relaxed);
    #[cfg(test)]
    return ACTIVE.with(|a| a.load(Ordering::Relaxed));
}

fn set_active(i: u8) {
    #[cfg(not(test))]
    ACTIVE.store(i, Ordering::Relaxed);
    #[cfg(test)]
    ACTIVE.with(|a| a.store(i, Ordering::Relaxed));
}

pub fn palette() -> Palette {
    match active() {
        1 => Palette::HighContrast,
        2 => Palette::Light,
        _ => Palette::Graphite,
    }
}

/// The tokens of the palette in use, read as `T.panel` or `T.rc()`. A palette change shows from
/// the next read on, so switching themes is live in the same frame.
pub struct ActiveTokens;

impl std::ops::Deref for ActiveTokens {
    type Target = Tokens;
    fn deref(&self) -> &Tokens {
        palette().tokens()
    }
}

pub static T: ActiveTokens = ActiveTokens;

impl Tokens {
    /// Control corner radius for painter calls.
    pub fn rc(&self) -> f32 {
        f32::from(self.radius_control)
    }
}

/// Smallest click target (WCAG 2.5.8 asks for 24 × 24; we use 28).
pub const TARGET: f32 = 28.0;
/// The radius that rounds a button into a pill.
pub const PILL_RADIUS: u8 = 14;
/// The rulers' thickness along the stage's top and left edges (ADR 0076).
pub const RULER: f32 = 18.0;
/// Tool buttons in the tools bar, and the glyph inside them.
pub const TOOL_BUTTON: f32 = 36.0;
pub const TOOL_ICON: f32 = 18.0;

/// Depth for floating surfaces: tight and downward, so a window lifts off the work without a
/// glow around it.
fn depth(y: i8, blur: u8, alpha: u8) -> Shadow {
    Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(alpha) }
}

/// Fonts and the look, at start-up.
pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx, None, None);
    apply_palette(ctx, Palette::Graphite);
}

/// Switches the palette and restyles every widget with it (Preferences › Theme), live.
pub fn apply_palette(ctx: &egui::Context, palette: Palette) {
    set_active(palette.index());
    let t = *palette.tokens();
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.panel;
    v.window_fill = t.panel_alt;
    v.extreme_bg_color = t.field;
    v.text_edit_bg_color = Some(t.field);
    v.faint_bg_color = t.panel_alt;
    v.override_text_color = Some(t.text);
    v.selection.bg_fill = t.row_selected;
    v.selection.stroke = Stroke::new(2.0, t.accent);
    v.hyperlink_color = t.accent_text;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_shadow = depth(10, 28, t.window_shadow);
    v.popup_shadow = depth(4, 12, t.popup_shadow);
    v.window_corner_radius = CornerRadius::same(t.radius_window);
    v.menu_corner_radius = CornerRadius::same(t.radius_menu);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(t.radius_control);
        w.expansion = 0.0;
    }
    // Separators, group frames and other non-interactive shapes are structure: square.
    v.widgets.noninteractive.corner_radius = CornerRadius::ZERO;
    // Separators and group frames: the layout lines.
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text_dim);
    // Buttons are flat fills at rest; no border on every button (a hairline in the light look).
    let rest = if t.control_outline {
        Stroke::new(1.0, t.control_edge)
    } else if t.control_hairline {
        Stroke::new(1.0, t.border)
    } else {
        Stroke::NONE
    };
    // With no outline, a button must be a shade off every surface it sits on: where the control
    // fill is the colour of dialogs (the light look), buttons rest a step darker and hover two.
    let flat_on_dialogs = rest == Stroke::NONE && t.header == t.panel_alt;
    let (button, button_hover) = if flat_on_dialogs { (t.hover, t.hover.lerp_to_gamma(t.text, 0.1)) } else { (t.header, t.hover) };
    v.widgets.inactive.weak_bg_fill = button;
    v.widgets.inactive.bg_fill = t.header;
    v.widgets.inactive.bg_stroke = rest;
    // Likewise a field the colour of its panel takes the button fill to show.
    if rest == Stroke::NONE && t.field == t.panel {
        v.text_edit_bg_color = Some(button);
    }
    v.widgets.inactive.fg_stroke = Stroke::new(1.5, t.text);
    v.widgets.hovered.weak_bg_fill = button_hover;
    v.widgets.hovered.bg_fill = t.hover;
    v.widgets.hovered.bg_stroke = if t.control_outline { Stroke::new(1.0, t.text) } else { Stroke::NONE };
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, t.text);
    // Pressed and keyboard-focused widgets (egui styles focus as "active"): a visible ring.
    v.widgets.active.weak_bg_fill = t.accent_dim;
    v.widgets.active.bg_fill = t.accent_dim;
    v.widgets.active.bg_stroke = Stroke::new(2.0, t.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.5, t.text);
    v.widgets.open.weak_bg_fill = t.hover;
    v.widgets.open.bg_fill = t.hover;
    v.widgets.open.bg_stroke = rest;
    // egui keeps a dark and a light style and picks one by the OS theme; both are ours, so the
    // palette chosen here is the one drawn (Follow system is decided in `Prefs::palette`). Naming
    // its theme keeps the window's title bar (Windows, macOS) dark or light with it.
    ctx.set_theme(if t.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size = egui::vec2(TARGET, TARGET);
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        // Built-in text styles follow the roles, so plain widgets match the guidelines too.
        use egui::TextStyle;
        s.text_styles.insert(TextStyle::Body, font(Type::Body));
        s.text_styles.insert(TextStyle::Button, font(Type::Body));
        s.text_styles.insert(TextStyle::Small, font(Type::Caption));
        s.text_styles.insert(TextStyle::Heading, font(Type::Title));
        s.text_styles.insert(TextStyle::Monospace, font(Type::Data));
    });
    crate::own::dress(ctx);
}

mod nodalia_fonts {
    include!(concat!(env!("OUT_DIR"), "/fonts.rs"));
}

/// Text being typed on the stage: document content, so it follows the stage zoom rather than a
/// UI role (clamped to stay readable).
pub fn stage_text_font(size: f32) -> egui::FontId {
    egui::FontId::proportional(size.clamp(12.0, 64.0))
}

/// The editor's face for a run of stage text at `size` screen pixels (within what the editor
/// can show legibly).
pub fn stage_text_run_font(size: f32) -> egui::FontId {
    egui::FontId::proportional(if size.is_finite() { size.clamp(6.0, 96.0) } else { 14.0 })
}

/// A run's own colour (document data) as the editor shows it, at least faintly visible.
pub fn stage_text_colour(c: anima_engine::doc::Rgba) -> Color32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(b(c.r), b(c.g), b(c.b), b(c.a.max(0.25)))
}

/// The typefaces embedded at build time (Inter, JetBrains Mono), for text on the stage.
pub fn embedded_fonts() -> Vec<std::sync::Arc<[u8]>> {
    [nodalia_fonts::UI_FONT, nodalia_fonts::MONO_FONT].into_iter().flatten().map(std::sync::Arc::from).collect()
}

/// Noto Sans Georgian (nodalia-fonts `Geor`) when this build embedded a face that parses and covers
/// the Georgian letters. The
/// interface offers Georgian only then (`i18n::ready_codes`), and `install_fonts` loads the same
/// face: epaint panics on bytes it cannot parse, so a damaged file must never reach it.
pub fn georgian_font() -> Option<&'static [u8]> {
    static FACE: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *FACE.get_or_init(|| nodalia_fonts::GEORGIAN_FONT.filter(|b| parses_as_font(b)))
}

/// Whether `bytes` is a font file that draws every Georgian letter (U+10D0..U+10FA).
fn parses_as_font(bytes: &[u8]) -> bool {
    let letters: String = ('\u{10D0}'..='\u{10FA}').collect();
    let fonts = anima_engine::text::Fonts::from_faces([bytes.to_vec()]);
    fonts.layout(&letters, &anima_engine::text::Style::default()).is_ok_and(|laid| laid.missing == 0)
}

/// Which typefaces are active (for About and diagnostics), in the interface language.
pub fn font_summary() -> String {
    let (ui, mono) = bundled_names();
    format!("{ui} + {mono}")
}

/// A user-chosen system font: family name, file bytes, face index.
pub type UserFont = (String, Vec<u8>, u32);

/// Installs the UI typefaces (ADR 0005). Order in each family: the user's system font (from
/// Preferences), then Nodalia Arco and Arco Mono, then egui's bundled
/// fonts, which stay as fallbacks for glyph coverage, then Noto Sans Georgian (when embedded)
/// for the letters none of them has.
pub fn install_fonts(ctx: &egui::Context, ui_font: Option<&UserFont>, data_font: Option<&UserFont>) {
    use egui::{FontData, FontDefinitions, FontFamily};
    use std::sync::Arc;
    let mut defs = FontDefinitions::default();
    // Nodalia Arco always leads the interface, and Arco Mono the data, so every build looks the
    // same. Text on the stage keeps the document's fonts (`embedded_fonts`).
    for (name, face, family) in
        [("nodalia-arco", nodalia_arco::UI[0], FontFamily::Proportional), ("nodalia-arco-mono", nodalia_arco::MONO, FontFamily::Monospace)]
    {
        defs.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(face)));
        defs.families.entry(family).or_default().insert(0, name.to_owned());
    }
    if let Some(b) = georgian_font() {
        defs.font_data.insert("nodalia-noto-sans-georgian".to_owned(), Arc::new(FontData::from_static(b)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            defs.families.entry(family).or_default().push("nodalia-noto-sans-georgian".to_owned());
        }
    }
    // Korean, Arabic and Armenian in Arco's own drawing, right behind it.
    nodalia_arco::scripts!(egui, defs);
    // Titles and headings: Arco semibold, then whatever the interface falls back on.
    let [_, _, heavy, _] = nodalia_arco::UI;
    defs.font_data.insert("nodalia-arco-semibold".to_owned(), Arc::new(FontData::from_static(heavy)));
    let mut titles = vec!["nodalia-arco-semibold".to_owned()];
    titles.extend(defs.families.get(&FontFamily::Proportional).into_iter().flatten().cloned());
    defs.families.insert(semibold(), titles);
    for (user, family) in [(ui_font, FontFamily::Proportional), (data_font, FontFamily::Monospace)] {
        if let Some((name, bytes, index)) = user {
            let key = format!("user:{name}");
            let mut data = FontData::from_owned(bytes.clone());
            data.index = *index;
            defs.font_data.insert(key.clone(), Arc::new(data));
            if family == FontFamily::Proportional {
                defs.families.entry(semibold()).or_default().insert(0, key.clone());
            }
            defs.families.entry(family).or_default().insert(0, key);
        }
    }
    ctx.set_fonts(defs);
}

/// Names of the bundled typefaces actually embedded in this build.
pub fn bundled_names() -> (&'static str, &'static str) {
    // i18n-exempt: font family names
    ("Nodalia Arco", "Nodalia Arco Mono")
}

/// Typographic roles (docs/ui-guidelines.md › Typography). **Prose is proportional; data is
/// monospace.** Data means values that are measured, counted or typed as codes: frame numbers,
/// timecode, rulers, coordinates, sizes, percentages, readouts, shortcut keys, paths and
/// preformatted text. Fixed-width digits do not jitter while a value changes, and columns line
/// up. Everything people *read* (labels, menus, buttons, names, dialog text, hints) stays
/// proportional. Code outside this module uses these roles, never raw font sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// The product's name where it stands alone (About).
    Display,
    /// Dialog titles.
    Title,
    /// Panel and section headings (sentence case, bold; see `section`).
    Heading,
    /// Names and primary text: layer and symbol names, list items.
    Body,
    /// Secondary prose: status messages, field labels.
    Label,
    /// Hints, explanations, footnotes.
    Caption,
    /// Values and readouts: numeric fields, fps, time, coordinates, zoom.
    Data,
    /// Dense data: ruler ticks, playhead and badge numbers.
    DataSmall,
    /// The one hero number: current frame.
    DataLarge,
    /// Keyboard shortcuts and keycaps.
    Key,
    /// File paths, ids and preformatted documents (licence texts, JSON).
    Path,
}

/// The face of titles and headings: Arco semibold.
pub(crate) fn semibold() -> egui::FontFamily {
    egui::FontFamily::Name("semibold".into())
}

/// Font for a role.
pub fn font(t: Type) -> egui::FontId {
    use egui::FontId;
    match t {
        Type::Display => FontId::proportional(24.0),
        Type::Title => FontId::new(17.0, semibold()),
        Type::Heading => FontId::new(13.5, semibold()),
        Type::Body => FontId::proportional(13.0),
        Type::Label => FontId::proportional(12.0),
        Type::Caption => FontId::proportional(11.0),
        Type::Data => FontId::monospace(12.0),
        Type::DataSmall => FontId::monospace(10.0),
        Type::DataLarge => FontId::monospace(14.5),
        Type::Key => FontId::monospace(11.5),
        Type::Path => FontId::monospace(11.0),
    }
}

/// Default colour for a role (override with `.color()` for state: error, accent…).
pub fn color(t: Type) -> Color32 {
    match t {
        Type::Display | Type::Title | Type::Heading | Type::Body | Type::Data | Type::DataLarge | Type::Path => T.text,
        Type::Label | Type::DataSmall => T.text_dim,
        Type::Caption | Type::Key => T.text_faint,
    }
}

/// A menu title with its access key underlined (ADR 0064), as Windows and Linux show it while
/// Alt is held or the menu bar has the keyboard. `at`: the character (not byte) to underline.
pub fn access_key_label(s: &str, at: Option<usize>) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let plain = egui::TextFormat { font_id: font(Type::Body), color: Color32::PLACEHOLDER, ..Default::default() };
    let marked = egui::TextFormat { underline: Stroke::new(1.0, T.text), ..plain.clone() };
    let cut = |n: usize| s.char_indices().nth(n).map_or(s.len(), |(b, _)| b);
    match at {
        Some(i) if i < s.chars().count() => {
            let (a, b) = (cut(i), cut(i + 1));
            job.append(s.get(..a).unwrap_or(""), 0.0, plain.clone());
            job.append(s.get(a..b).unwrap_or(""), 0.0, marked);
            job.append(s.get(b..).unwrap_or(""), 0.0, plain);
        }
        _ => job.append(s, 0.0, plain),
    }
    job
}

/// Dark or light marks for a block of colour `c`, whichever reads better on it.
pub fn ink_on(c: Color32) -> Color32 {
    let lum = |c: Color32| {
        let ch = |v: u8| (f32::from(v) / 255.0).powf(2.2);
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    };
    let l = lum(c);
    if (l + 0.05) / (lum(T.ink) + 0.05) >= 1.05 / (l + 0.05) { T.ink } else { Color32::WHITE }
}

/// Text in a role: font, size, colour (and weight for titles and headings).
pub fn text(t: Type, s: impl Into<String>) -> egui::RichText {
    let rt = egui::RichText::new(s).font(font(t)).color(color(t));
    match t {
        Type::Display | Type::Title | Type::Heading => rt.strong(),
        _ => rt,
    }
}

/// Buttons have no resting border, but a checkbox or radio button without one would vanish
/// when off. These give selection controls their own visible edge.
///
/// Not in a `scope`: one takes what is left of its row, and in a wrapped row the words would break
/// there letter by letter in place of going to the next.
fn with_control_edges<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let before = ui.style().clone();
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.bg_stroke = Stroke::new(1.0, T.control_edge);
    w.hovered.bg_stroke = Stroke::new(1.0, T.text_dim);
    let out = add(ui);
    ui.set_style(before);
    out
}

pub fn checkbox(ui: &mut egui::Ui, on: &mut bool, label: impl Into<egui::WidgetText>) -> egui::Response {
    with_control_edges(ui, |ui| ui.check(on, label))
}

pub fn radio_value<V: PartialEq>(ui: &mut egui::Ui, current: &mut V, value: V, label: impl Into<egui::WidgetText>) -> egui::Response {
    with_control_edges(ui, |ui| ui.mark_value(current, value, label))
}

pub fn radio(ui: &mut egui::Ui, on: bool, label: impl Into<egui::WidgetText>) -> egui::Response {
    with_control_edges(ui, |ui| ui.mark(on, label))
}

/// What is under the row `at` of a list: nothing at rest, a shade under the pointer, and another
/// under the chosen one, which also has a bar at its start where the shades alone are too close
/// (high contrast).
pub fn row_back(p: &egui::Painter, at: egui::Rect, chosen: bool, hovered: bool) {
    if chosen || hovered {
        p.rect_filled(at, T.rc(), if chosen { T.row_selected } else { T.hover });
    }
    if chosen && T.control_outline {
        p.rect_filled(egui::Rect::from_min_size(at.left_top(), egui::vec2(3.0, at.height())), 0.0, T.accent);
    }
}

/// One line of `words` in the middle of `at`, from its start: what does not fit ends in an ellipsis.
pub fn line(ui: &egui::Ui, at: egui::Rect, words: &str, t: Type) {
    let mut job = egui::text::LayoutJob::simple_singleline(words.to_owned(), font(t), color(t));
    job.wrap = egui::text::TextWrapping::truncate_at_width(at.width().max(0.0));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(at.left(), at.center().y - galley.size().y / 2.0), galley, color(t));
}

/// The narrowest a field or list shrinks to in a narrow panel (ADR 0087).
pub const MIN_FIELD: f32 = 56.0;

/// A field's or list's width: `w`, or the room left in the row when that is less (never under
/// `MIN_FIELD`), so a narrow panel shrinks it rather than cutting it off.
pub fn fit(ui: &egui::Ui, w: f32) -> f32 {
    // In a wrapping row `available_width` is a whole row; the room left on this one is less.
    w.min(ui.available_size_before_wrap().x).max(MIN_FIELD)
}

/// Label column widths for forms: dialogs (Preferences) and the narrow dock.
pub const FORM_LABEL_DIALOG: f32 = 150.0;
pub const FORM_LABEL_DOCK: f32 = 78.0;

/// A form row on a two-column grid: the label left-aligned in a fixed column, the controls after
/// it. Every row's controls start at the same x, so a form reads as one column of values.
///
/// In a narrow panel (ADR 0087) a row whose controls don't fit beside the label puts them under
/// it instead, wrapping if they still don't fit, so nothing is drawn past the panel's edge. The
/// controls' width beside the label is remembered per row, so the choice holds steady while the
/// panel is resized; a change of choice redraws the frame at once.
pub fn form_row<R>(ui: &mut egui::Ui, label_w: f32, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = ui.scope_id().with(("form_row", label));
    let avail = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let need: Option<f32> = ui.data(|d| d.get_temp(id));
    if need.is_some_and(|n| label_w + gap + n > avail + 0.5) {
        ui.add(egui::Label::new(text(Type::Label, label)).wrap());
        return ui.horizontal_wrapped(add).inner;
    }
    let (r, used) = ui
        .horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(label_w, TARGET), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_size(egui::vec2(label_w, TARGET));
                ui.set_max_width(label_w);
                ui.add(egui::Label::new(text(Type::Label, label)).wrap());
            });
            let start = ui.cursor().left();
            let r = add(ui);
            (r, ui.min_rect().right() - start)
        })
        .inner;
    if need.is_none_or(|n| (n - used).abs() > 0.5) {
        ui.data_mut(|d| d.insert_temp(id, used));
        if label_w + gap + used > avail + 0.5 {
            ui.ctx().request_discard("a form row no longer fits beside its label"); // i18n-exempt: a debug reason, never shown
        }
    }
    r
}

/// A note that belongs to the controls above it (an explanation, a preview): aligned with the
/// control column, wrapping within it, never back at the label column.
pub fn form_note(ui: &mut egui::Ui, label_w: f32, note: impl Into<egui::WidgetText>) {
    ui.horizontal(|ui| {
        // A row puts one item spacing between its label column and the controls.
        ui.add_space(label_w + ui.spacing().item_spacing.x);
        ui.add(egui::Label::new(note).wrap());
    });
}

/// How a collapsible section header looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// A full-width band with layout borders and an accent edge: top-level dock sections.
    Band,
    /// Title followed by a horizontal rule across the row: groups inside a panel or dialog.
    Rule,
}

/// A filter pill: filled a shade brighter while it is the chosen one.
pub fn pill(ui: &mut egui::Ui, label: &str, on: bool) -> egui::Response {
    let (fill, ink) = if on { (T.active, T.on_active) } else { (T.field, T.text) };
    let button = Button::new(text(Type::Body, label).color(ink)).fill(fill).corner_radius(f32::from(PILL_RADIUS));
    ui.add(button)
}

/// A collapsible section: a header the whole width of the row (one big click target, keyboard
/// focusable, announced as expanded/collapsed), then `add` while open. Open state is kept per
/// `id` for the session. `detail` is an optional data value shown after the title in the data
/// face (a frame number, a count).
pub fn section<R>(ui: &mut egui::Ui, id: &str, style: Section, title: &str, detail: Option<&str>, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    section_with_header(ui, id, style, title, detail, add).1
}

/// [`section`], also returning its header (a panel's keyboard anchor, `a11y::anchor`).
pub fn section_with_header<R>(
    ui: &mut egui::Ui,
    id: &str,
    style: Section,
    title: &str,
    detail: Option<&str>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (egui::Response, Option<R>) {
    use egui::{Sense, StrokeKind, pos2, vec2};
    let key = ui.make_persistent_id(("section", id));
    let mut open = ui.data_mut(|d| *d.get_temp_mut_or(key, true));
    let height = if style == Section::Band { 32.0 } else { TARGET };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(key, open));
    }
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::DisclosureTriangle, enabled, open, title));
    let p = ui.painter();
    let hot = resp.hovered() || resp.has_focus();
    match style {
        Section::Band => {
            p.rect_filled(rect, SQUARE, if hot { T.header } else { T.panel_alt });
            p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, T.border));
            p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, T.border));
            p.rect_filled(egui::Rect::from_min_size(rect.left_top() + vec2(0.0, 1.0), vec2(3.0, rect.height() - 1.0)), SQUARE, T.accent);
        }
        Section::Rule => {
            if hot {
                p.rect_filled(rect.expand2(vec2(6.0, 0.0)), T.rc(), T.panel_alt);
            }
        }
    }
    if resp.has_focus() {
        p.rect_stroke(rect.shrink(1.0), T.rc(), Stroke::new(2.0, T.accent), StrokeKind::Inside);
    }
    // Chevron: right when closed, down when open. A band leads with it; elsewhere the title does,
    // in line with the rows under it, and the chevron follows.
    let icon = if open { crate::icons::Icon::ChevronDown } else { crate::icons::Icon::ChevronRight };
    let chevron = |x: f32| {
        crate::icons::paint(p, egui::Rect::from_center_size(pos2(x, rect.center().y), vec2(14.0, 14.0)), icon, if hot { T.text } else { T.text_dim })
    };
    let mut x = rect.left();
    if style == Section::Band {
        chevron(x + 17.0);
        x += 30.0;
    }
    // A title longer than the row (a narrow dock, a long translation) ends in "…" at its edge;
    // the full title is the header's accessible name.
    let mut job = egui::text::LayoutJob::simple_singleline(title.to_string(), font(Type::Heading), color(Type::Heading));
    job.wrap = egui::text::TextWrapping::truncate_at_width((rect.right() - x - if style == Section::Band { 4.0 } else { 22.0 }).max(0.0));
    let title_g = p.layout_job(job);
    let w = title_g.rect.width();
    p.galley(pos2(x, rect.center().y - title_g.rect.height() * 0.5), title_g, color(Type::Heading));
    x += w;
    if let Some(d) = detail {
        let g = p.layout_no_wrap(d.to_string(), font(Type::Data), T.text_dim);
        x += 8.0;
        let dw = g.rect.width();
        p.galley(pos2(x, rect.center().y - g.rect.height() * 0.5), g, T.text_dim);
        x += dw;
    }
    if style == Section::Rule {
        chevron(x + 12.0);
    }
    if !open {
        if style == Section::Rule {
            ui.add_space(2.0);
        }
        return (resp, None);
    }
    if style == Section::Rule {
        ui.add_space(2.0);
    }
    let r = add(ui);
    ui.add_space(if style == Section::Rule { 10.0 } else { 0.0 });
    (resp, Some(r))
}

/// Runs `add` with every widget's text in `role` (e.g. numeric fields in the Data role).
pub fn with_type<R>(ui: &mut egui::Ui, role: Type, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.style_mut().override_font_id = Some(font(role));
        add(ui)
    })
    .inner
}

/// The document colour of an interface colour (the onion skin's theme colours, ADR 0047).
pub fn to_rgba(c: Color32) -> anima_engine::doc::Rgba {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    anima_engine::doc::Rgba::new(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0, f32::from(a) / 255.0)
}

/// The heat map of a bone's weights (ADR 0090), the same in every palette because it is drawn
/// over artwork: blue (none) through cyan, green and yellow to red (all of the point).
pub const HEAT: [Color32; 5] = [
    Color32::from_rgb(0x2b, 0x4c, 0xd9),
    Color32::from_rgb(0x1f, 0xb5, 0xd6),
    Color32::from_rgb(0x2f, 0xc2, 0x5a),
    Color32::from_rgb(0xf2, 0xd0, 0x2a),
    Color32::from_rgb(0xe8, 0x3a, 0x2a),
];

/// The colour of weight `w` (0…1) on [`HEAT`], blended between its stops.
pub fn heat(w: f32) -> Color32 {
    let w = if w.is_finite() { w.clamp(0.0, 1.0) } else { 0.0 };
    let x = w * (HEAT.len() - 1) as f32;
    let i = (x as usize).min(HEAT.len() - 2);
    let t = x - i as f32;
    let (a, b) = (HEAT.get(i).copied().unwrap_or(Color32::BLACK), HEAT.get(i + 1).copied().unwrap_or(Color32::BLACK));
    let mix = |p: u8, q: u8| (f32::from(p) + (f32::from(q) - f32::from(p)) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// Gives a text field the keyboard with all of `text` selected, so typing replaces what a
/// dialog offers (a name to change, a default name) and the arrow keys still edit it
/// (#196, #322).
pub fn focus_selected(ui: &egui::Ui, field: &egui::Response, text: &str) {
    field.request_focus();
    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), field.id) {
        let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
        state.cursor.set_char_range(Some(all));
        state.store(ui.ctx(), field.id);
    }
}

/// Construct an RGB colour derived from artwork rather than a UI theme token.
/// UI control colours must still come from T.
pub(crate) fn artwork_rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub fn to_color32(c: anima_engine::doc::Rgba) -> Color32 {
    let c = c.sanitized();
    Color32::from_rgba_unmultiplied(
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
        (c.a * 255.0).round() as u8,
    )
}

/// Where a dragged panel tab would dock (ADR 0075): the accent, light enough to see the
/// panels under it.
pub fn dock_drop() -> Color32 {
    T.accent.gamma_multiply(0.28)
}

/// How strongly a button's hit area is laid over the artwork (ADR 0057): enough to see where the
/// pointer finds the button, light enough to see the state under it.
pub const HIT_AREA_ALPHA: f32 = 0.35;

/// The tint and opacity a button's hit area is drawn in (ADR 0057).
pub fn hit_area() -> (anima_engine::doc::Rgba, f32) {
    (to_rgba(T.hit_area), HIT_AREA_ALPHA)
}

/// The gap between islands, and between an island and the window's edge (NDL's creator suite).
pub const ISLAND_GAP: f32 = 8.0;

/// The NDL palette the shared creator parts draw with: the one the theme is built from (high
/// contrast: NDL's dark high-contrast palette with Ánima's yellow focus colour).
pub fn ndl_palette() -> nodalia_theme::Palette {
    match palette() {
        Palette::Graphite => ND,
        Palette::Light => NL,
        Palette::HighContrast => {
            let mut p = *nodalia_theme::Mode::DarkHc.palette();
            let y = nodalia_theme::Rgba::new(HIGH_CONTRAST.accent.r(), HIGH_CONTRAST.accent.g(), HIGH_CONTRAST.accent.b(), 255);
            p.accent_default = y;
            p.border_focus = y;
            p.accent_text = y;
            p.surface_window = nodalia_theme::Rgba::new(0, 0, 0, 255);
            p
        }
    }
}

/// The NDL mode of the palette in use (window controls pick their tints by it).
pub fn ndl_mode() -> nodalia_theme::Mode {
    match palette() {
        Palette::Graphite => nodalia_theme::Mode::Dark,
        Palette::Light => nodalia_theme::Mode::Light,
        Palette::HighContrast => nodalia_theme::Mode::DarkHc,
    }
}

/// The creator suite's look (workspace selector, tabs, dialog buttons, Home) in the palette in use.
pub fn creator() -> nodalia_theme::creator::Look {
    nodalia_theme::creator::Look::new(ndl_palette())
}

/// A panel drawn as an island: `fill` with an outer margin in the window colour, half the gap on
/// each side so two islands sit [`ISLAND_GAP`] apart. Round its corners with [`round_island`].
pub fn island_frame(fill: Color32) -> egui::Frame {
    egui::Frame::NONE.fill(fill).outer_margin(egui::Margin::same((ISLAND_GAP / 2.0) as i8))
}

/// Rounds the corners of an island shown with [`island_frame`] whose outer rect is `outer`.
pub fn round_island(painter: &egui::Painter, outer: egui::Rect) {
    let rect = outer.shrink(ISLAND_GAP / 2.0);
    if !rect.is_positive() {
        return;
    }
    let r = f32::from(nodalia_theme::creator::layout::ISLAND_RADIUS);
    painter.with_clip_rect(rect).rect_stroke(
        rect,
        CornerRadius::same(nodalia_theme::creator::layout::ISLAND_RADIUS),
        Stroke::new(r, T.chrome),
        egui::StrokeKind::Outside,
    );
}

/// The top of an NDL dialog drawn in a window without egui's title bar: its title (when there is
/// one) and Nodalia's round close button at the right. Returns true when the close was clicked.
pub fn dialog_header(ui: &mut egui::Ui, title: Option<&str>) -> bool {
    use egui::{Sense, pos2, vec2};
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    if let Some(title) = title {
        let mut job = egui::text::LayoutJob::simple_singleline(title.to_owned(), font(Type::Title), T.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width((rect.width() - 44.0).max(0.0));
        let g = ui.painter().layout_job(job);
        ui.painter().galley(pos2(rect.left() + 2.0, rect.center().y - g.size().y / 2.0), g, T.text);
    }
    let close = egui::Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(28.0, 28.0));
    let id = ui.scope_id().with("ndl_dialog_close");
    let clicked = nodalia_theme::creator::close_button(ui, &creator(), close, id);
    // NDL names the button in English; screen readers get it in the interface's language.
    ui.ctx().accesskit_node_builder(id, |n| n.set_label(tr!("Close")));
    ui.add_space(4.0);
    clicked
}

#[cfg(test)]
mod georgian_face_tests {
    /// A wrapped row takes the next line for a check box that does not fit, rather than breaking its
    /// words letter by letter at the end of the first.
    #[test]
    fn a_check_box_that_does_not_fit_in_its_row_goes_to_the_next_whole() {
        let ctx = egui::Context::default();
        let mut rects = Vec::new();
        for _ in 0..2 {
            rects.clear();
            ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.set_max_width(260.0);
                ui.horizontal_wrapped(|ui| {
                    let mut on = false;
                    for words in ["Names of the layers", "Scripts of the frames"] {
                        rects.push(super::checkbox(ui, &mut on, words).rect);
                    }
                });
            })
            .textures_delta
            .clear();
        }
        assert!(rects[1].top() >= rects[0].bottom(), "{rects:?}");
        assert!((rects[1].height() - rects[0].height()).abs() < 1.0, "{rects:?}");
    }

    #[test]
    fn the_interface_typeface_is_arco_in_every_build() {
        // Arco comes from nodalia-arco, so a build without the fonts input still has it.
        let width = |ctx: &egui::Context| {
            let input =
                egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0))), ..Default::default() };
            ctx.run_ui(input, |_| {}).textures_delta.clear();
            ctx.fonts_mut(|f| f.glyph_width(&egui::FontId::proportional(20.0), 'W'))
        };
        let plain = egui::Context::default();
        let before = width(&plain);
        let ctx = egui::Context::default();
        super::install_fonts(&ctx, None, None);
        let after = width(&ctx);
        assert!(after > 0.0 && (after - before).abs() > 0.01, "Arco's W ({after}) differs from egui's default ({before})");
        assert_eq!(super::bundled_names().0, "Nodalia Arco");
    }

    #[test]
    fn garbage_bytes_are_not_a_font() {
        assert!(!super::parses_as_font(b"not a font file at all"));
        assert!(!super::parses_as_font(&[]));
    }
}
