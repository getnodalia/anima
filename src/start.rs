//! The start screen (ADR 0059): what Ánima shows when it starts without a document to open,
//! as Animate's Home screen does. Stage-size presets drawn as blank sheets (and a custom size),
//! Open, the recent files with their pictures, the sample animation, and the templates (ADR 0065:
//! built-in and the user's own; File › New from Template opens the screen on them). It takes the
//! place of the workspace, never sits over it as a dialog: the menus keep working, Esc goes back
//! to the document, and New, Open or a recent file dismisses it once the document is there.

use crate::a11y::Named;
use crate::app::App;
use crate::theme::{TARGET, Type, form_row, text};
use egui::{Align2, Vec2, vec2};
use nodalia_theme::creator_start as home;
use nodalia_theme::shell;
use serde_json::json;
use std::sync::LazyLock;

/// A New preset: its name (English, translated where drawn), stage width and height.
pub struct Preset {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
}

/// The sizes artists start from most: video in HD and Full HD, square and vertical social posts.
pub const PRESETS: [Preset; 4] = [
    Preset { name: tr_noop!("HD video"), width: 1280, height: 720 },
    Preset { name: tr_noop!("Full HD video"), width: 1920, height: 1080 },
    Preset { name: tr_noop!("Square post"), width: 1080, height: 1080 },
    Preset { name: tr_noop!("Vertical story"), width: 1080, height: 1920 },
];

/// The frame rates offered for a new document.
pub const RATES: [f32; 5] = [12.0, 24.0, 25.0, 30.0, 60.0];

/// The shelves of the tray: recent files, then templates.
const RECENT: usize = 0;
const TEMPLATE_SHELF: usize = 1;

/// What the start screen holds between frames.
pub struct StartScreen {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    /// Opened from File › New from Template: show the templates once.
    pub show_templates: bool,
    /// The custom size dialog is open.
    pub custom: bool,
    /// Which shelf of the tray is shown.
    pub home: home::State,
}

impl Default for StartScreen {
    fn default() -> Self {
        let d = anima_engine::doc::Stage::default();
        StartScreen { width: d.width, height: d.height, fps: d.fps, show_templates: false, custom: false, home: home::State::default() }
    }
}

/// `file.new`'s params for a size and rate.
pub fn new_params(width: u32, height: u32, fps: f32) -> serde_json::Value {
    json!({"width": width, "height": height, "fps": fps})
}

/// Shows the start screen (File › Start Screen, and at launch).
pub fn open(app: &mut App) {
    app.playing = false;
    app.start = Some(StartScreen { fps: app.s.doc.stage.fps, ..StartScreen::default() });
    crate::templates::rescan(app);
    // The Home speaks for itself: an earlier message about the document would sit over the tray.
    app.status = None;
}

/// The Home's colours for the palette in use.
fn style() -> shell::Style {
    let mode = crate::theme::ndl_mode();
    let mut colors = shell::Colors::new(mode != nodalia_theme::Mode::Light, nodalia_theme::Accent::Anima);
    // The Home sits in the app's window: the same colour, with no frame around it.
    let chrome = crate::theme::T.chrome;
    colors.bg = nodalia_theme::Rgba::new(chrome.r(), chrome.g(), chrome.b(), 255);
    if mode == nodalia_theme::Mode::DarkHc {
        let p = crate::theme::ndl_palette();
        (colors.text, colors.accent, colors.on_accent) = (p.text_primary, p.accent_default, p.text_on_accent);
    }
    shell::Style::new(colors).strong_family(crate::theme::semibold())
}

/// The Home's words. In the pseudo-locale they go through it like the rest of the interface.
fn words() -> &'static home::Words {
    static PSEUDO: LazyLock<home::Words> = LazyLock::new(|| home::words("en").map(|s| Box::leak(crate::i18n::pseudo::transform(s).into_boxed_str())));
    if crate::i18n::code() == crate::i18n::PSEUDO { &PSEUDO } else { home::words(crate::i18n::code()) }
}

/// A recent file as the tray shows it.
struct Recent {
    index: usize,
    title: String,
    detail: &'static str,
    badge: &'static str,
    path: String,
    picture: Option<(egui::TextureId, Vec2)>,
    menu: [&'static str; 2],
    missing: bool,
}

fn recents(app: &mut App, ctx: &egui::Context) -> Vec<Recent> {
    crate::recent::entries(app)
        .into_iter()
        .map(|(index, e, missing)| Recent {
            index,
            title: crate::recent::display_name(&e.path),
            // Empty: the Home says how long ago the file changed.
            detail: if missing { tr!("Missing") } else { "" },
            badge: if e.pinned { tr!("Pinned") } else { "" },
            path: e.path.display().to_string(),
            picture: (!missing).then(|| app.thumbs.get(ctx, &e.path)).flatten().map(|t| (t.id(), t.size_vec2())),
            menu: [if e.pinned { tr!("Unpin") } else { tr!("Pin") }, tr!("Remove")],
            missing,
        })
        .collect()
}

/// The start screen in the space the workspace normally takes: the Creator Home (NDL), with the
/// presets as blank sheets and the recent files and templates on its tray.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !app.modal_open() && !egui::Popup::is_any_open(ui.ctx()) {
        match app.start.as_mut() {
            Some(st) if st.custom => st.custom = false,
            _ => app.start = None,
        }
        return;
    }
    let ctx = ui.ctx().clone();
    let recent = recents(app, &ctx);
    let templates = crate::templates::cards(app, &ctx);
    let Some(st) = app.start.as_mut() else { return };
    if std::mem::take(&mut st.show_templates) {
        st.home.shelf = TEMPLATE_SHELF;
        st.home.all = true;
    }
    let mut state = std::mem::take(&mut st.home);

    let sizes: Vec<String> = PRESETS.iter().map(|p| format!("{} × {}", p.width, p.height)).collect();
    let sheets: Vec<home::Sheet> =
        PRESETS.iter().zip(&sizes).map(|(p, size)| home::Sheet { name: crate::i18n::t(p.name), detail: size, size: (p.width, p.height) }).collect();
    let recent_cards: Vec<home::Work> = recent
        .iter()
        .map(|r| home::Work {
            title: &r.title,
            detail: r.detail,
            badge: r.badge,
            path: &r.path,
            thumb: r.picture,
            // A missing file can only be taken off the list.
            menu: if r.missing { &r.menu[1..] } else { &r.menu },
            missing: r.missing,
            ..home::Work::default()
        })
        .collect();
    let delete = [tr!("Delete")];
    let template_cards: Vec<home::Work> = templates
        .iter()
        .map(|t| home::Work {
            title: &t.title,
            detail: &t.category,
            thumb: t.picture,
            menu: if t.delete.is_some() { &delete } else { &[] },
            ..home::Work::default()
        })
        .collect();
    let shelves = [
        home::Shelf { title: "", works: &recent_cards, empty: tr!("Documents you open or save show here, with a picture of their first frame.") },
        home::Shelf { title: tr!("Templates"), works: &template_cards, empty: "" },
    ];
    let extras = [tr!("Sample animation")];
    let page = home::Home { words: words(), kind: home::Kind::Animation, sheets: &sheets, custom: true, shelves: &shelves, extras: &extras };
    let rect = ui.max_rect();
    let picked = home::view(ui, &style(), nodalia_theme::Accent::Anima, rect, &page, &mut state);

    let Some(st) = app.start.as_mut() else { return };
    st.home = state;
    let fps = st.fps;
    match picked {
        Some(home::Pick::Sheet(i)) => {
            if let Some(p) = PRESETS.get(i) {
                app.request("file.new", new_params(p.width, p.height, fps));
            }
        }
        Some(home::Pick::Custom) => st.custom = true,
        Some(home::Pick::Open) => app.invoke("file.open"),
        Some(home::Pick::Extra(_)) => app.request("file.new_sample", json!({})),
        Some(home::Pick::Work { shelf: RECENT, index }) => {
            if let Some(r) = recent.get(index) {
                app.request("file.open_recent", json!({"index": r.index}));
            }
        }
        Some(home::Pick::Work { index, .. }) => {
            if let Some(t) = templates.get(index) {
                app.request("file.new_from_template", t.params.clone());
            }
        }
        Some(home::Pick::Menu { shelf: RECENT, index, item }) => {
            if let Some(r) = recent.get(index) {
                // The rows are Pin and Remove; a missing file has only the second.
                let id = if item == 0 && !r.missing { "prefs.recent_pin" } else { "prefs.recent_remove" };
                crate::recent::open_or_run(app, id, json!({"index": r.index}));
            }
        }
        Some(home::Pick::Menu { index, .. }) => {
            if let Some(params) = templates.get(index).and_then(|t| t.delete.clone()) {
                app.request("file.delete_template", params);
            }
        }
        None => {}
    }
    custom_size(app, &ctx);
}

/// The dialog of the sheet of one's own size.
fn custom_size(app: &mut App, ctx: &egui::Context) {
    let Some(st) = app.start.as_mut().filter(|s| s.custom) else { return };
    let max = anima_engine::doc::MAX_STAGE_EDGE;
    let (mut create, mut close) = (false, false);
    crate::windows::new(ctx, tr!("Custom size"))
        // NDL: its own header (the title and the round close button) instead of egui's title bar.
        .title_bar(false)
        .id(egui::Id::unique("start_custom_size"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, -40.0])
        .show(ctx, |ui| {
            close = crate::theme::dialog_header(ui, Some(tr!("Custom size")));
            ui.set_width(320.0);
            form_row(ui, LABEL_WIDTH, tr!("Width"), |ui| {
                ui.add(egui::DragValue::new(&mut st.width).range(1..=max).suffix(" px")).named(tr!("Custom width")); // i18n-exempt: a unit
            });
            form_row(ui, LABEL_WIDTH, tr!("Height"), |ui| {
                ui.add(egui::DragValue::new(&mut st.height).range(1..=max).suffix(" px")).named(tr!("Custom height")); // i18n-exempt: a unit
            });
            form_row(ui, LABEL_WIDTH, tr!("Frame rate"), |ui| {
                egui::ComboBox::from_id_salt("start_fps")
                    .selected_text(text(Type::Data, tr!("{fps} fps", fps = st.fps)))
                    .show_ui(ui, |ui| {
                        for r in RATES {
                            ui.selectable_value(&mut st.fps, r, text(Type::Data, tr!("{fps} fps", fps = r)));
                        }
                    })
                    .response
                    .set_name(tr!("Frame rate"));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                create =
                    ui.add(egui::Button::new(tr!("Create")).min_size(vec2(96.0, TARGET))).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter));
                close |= ui.add(egui::Button::new(tr!("Cancel")).min_size(vec2(0.0, TARGET))).clicked();
            });
        });
    let (w, h, f) = (st.width, st.height, st.fps);
    if close {
        st.custom = false;
    }
    if create {
        st.custom = false;
        app.request("file.new", new_params(w, h, f));
    }
}

/// The custom size dialog's labels.
const LABEL_WIDTH: f32 = 120.0;

#[cfg(test)]
mod tests {
    use super::*;
    use anima_engine::Session;

    fn app() -> (App, egui::Context) {
        let ctx = egui::Context::default();
        let app = App::with_context(&ctx, Session::new(anima_engine::doc::sample::demo()), Some(std::path::PathBuf::from("unused.png")));
        (app, ctx)
    }

    #[test]
    fn every_preset_makes_a_document_of_its_size() {
        let (mut app, _) = app();
        for p in &PRESETS {
            for fps in [24.0, 30.0] {
                crate::start::open(&mut app);
                app.request("file.new", new_params(p.width, p.height, fps));
                let st = app.s.doc.stage;
                assert_eq!((st.width, st.height, st.fps), (p.width, p.height, fps), "{}", p.name);
                assert!(app.start.is_none(), "New dismisses the start screen");
            }
        }
        let names: Vec<(u32, u32)> = PRESETS.iter().map(|p| (p.width, p.height)).collect();
        for want in [(1280, 720), (1920, 1080), (1080, 1080)] {
            assert!(names.contains(&want), "{want:?} is a preset");
        }
        // A custom size, and one past the limit that the engine refuses (the screen stays).
        crate::start::open(&mut app);
        app.request("file.new", new_params(640, 480, 12.0));
        assert_eq!((app.s.doc.stage.width, app.s.doc.stage.height, app.s.doc.stage.fps), (640, 480, 12.0));
        crate::start::open(&mut app);
        app.request("file.new", new_params(anima_engine::doc::MAX_STAGE_EDGE + 1, 10, 24.0));
        assert!(app.start.is_some(), "a refused New leaves the start screen up");
    }

    #[test]
    fn over_unsaved_work_new_asks_first_and_esc_goes_back() {
        let (mut app, ctx) = app();
        app.run("draw.rect", json!({"x": 0, "y": 0, "w": 10, "h": 10}));
        crate::start::open(&mut app);
        app.request("file.new", new_params(1920, 1080, 24.0));
        assert!(app.confirm.is_some(), "unsaved work asks first");
        assert!(app.start.is_some(), "and the start screen waits for the answer");
        app.confirm = None;
        // Esc returns to the work, untouched.
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        assert!(app.start.is_none());
        assert!(app.s.is_dirty(), "the work is still there");
    }

    fn key(ctx: &egui::Context, app: &mut App, key: egui::Key) {
        let input = egui::RawInput {
            events: vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn new_from_template_opens_on_every_template() {
        let (mut app, ctx) = app();
        app.invoke("file.new_from_template");
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| app.frame(ui));
        out.textures_delta.clear();
        let st = app.start.as_ref().unwrap();
        assert_eq!((st.home.shelf, st.home.all), (TEMPLATE_SHELF, true));
        let cards = crate::templates::cards(&mut app, &ctx);
        assert_eq!(cards.len(), app.templates.user.len() + anima_engine::doc::templates::TEMPLATES.len());
        assert!(cards.iter().skip(app.templates.user.len()).all(|c| c.delete.is_none() && c.picture.is_some()), "built-in ones stay");
    }

    #[test]
    fn esc_closes_the_custom_size_before_the_start_screen() {
        let (mut app, ctx) = app();
        crate::start::open(&mut app);
        app.start.as_mut().unwrap().custom = true;
        key(&ctx, &mut app, egui::Key::Escape);
        assert!(app.start.as_ref().is_some_and(|s| !s.custom), "the dialog closes and the screen stays");
        key(&ctx, &mut app, egui::Key::Escape);
        assert!(app.start.is_none());
    }
}
