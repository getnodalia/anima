//! The top bar (Nodalia's creator suite, 44 pt): the main menu (≡) with the menus, workspaces,
//! About, Preferences, Keyboard Shortcuts and Quit, Home (the start screen), the menus in a row
//! when asked for, the document's name, the screens (Draw, Animate, Sound, Publish) centred, and
//! Export at the right. On Linux with Nodalia's window controls ([`App::custom_titlebar`]) the bar is the
//! window's title bar too: its empty space drags the window and the round controls take its end.

use crate::app::App;
use crate::own::{Button, Controls as _};
use crate::theme::{T, Type, font};
use egui::{Rect, Role, Sense, pos2, vec2};

/// The bar's height.
pub const HEIGHT: f32 = nodalia_theme::creator::layout::APP_BAR;
/// A bar button's side.
const BUTTON: f32 = 28.0;

/// A 28 pt icon button of the bar: Nodalia's icon `icon`, a rounded fill under the pointer.
fn icon_button(ui: &mut egui::Ui, rect: Rect, icon: &str, name: &str, selected: bool) -> egui::Response {
    let resp = ui.interact(rect, egui::Id::unique(("top_bar", icon)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, true, selected, name));
    let fill = if selected {
        T.active
    } else if resp.hovered() {
        T.hover
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, nodalia_theme::component::CONTROL_RADIUS, fill);
    if let Some(glyph) = nodalia_theme::icons::get(icon) {
        let ink = if selected || resp.hovered() { T.icon_hot } else { T.icon };
        nodalia_theme::icons::suite::paint_tool(ui.painter(), rect.shrink(6.0), glyph, ink, crate::theme::T.accent);
    }
    crate::a11y::focus_ring(ui, &resp);
    resp
}

/// What the main menu offers besides the menus.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    About,
    Preferences,
    Shortcuts,
    Quit,
}

/// Nodalia's main menu: a hamburger at the start of the bar with the menus (when the bar has no
/// row for them), the workspaces and the app's own entries.
fn main_menu(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    let button = icon_button(ui, rect, "menu", tr!("Main menu"), false);
    let mut chosen = None;
    egui::Popup::menu(&button).show(|ui| {
        ui.set_min_width(230.0);
        if !crate::global_menu::shown() && !app.prefs.inline_menu_bar {
            crate::menus::column(app, ui);
            ui.separator();
        }
        ui.menu(tr!("Workspaces"), |ui| workspace_items(app, ui));
        ui.separator();
        let entries = [
            (Entry::About, tr!("About Ánima"), ""),
            (Entry::Preferences, tr!("Preferences…"), if crate::platform::OS == crate::platform::Os::Mac { "Ctrl+," } else { "Ctrl+U" }),
            (Entry::Shortcuts, tr!("Keyboard Shortcuts"), "F1"),
            (Entry::Quit, tr!("Quit Ánima"), "Ctrl+Q"),
        ];
        for (entry, label, keys) in entries {
            if entry == Entry::Quit {
                ui.separator();
            }
            let keys = if keys.is_empty() { String::new() } else { crate::platform::shortcut_label(keys) };
            let row = ui.add(Button::new(label).shortcut_text(keys).min_size(vec2(0.0, 26.0)));
            if row.clicked() {
                chosen = Some(entry);
                ui.close();
            }
        }
    });
    match chosen {
        Some(Entry::About) => app.show_about = true,
        Some(Entry::Preferences) => app.open_prefs(),
        Some(Entry::Shortcuts) => app.show_shortcuts = true,
        Some(Entry::Quit) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
        None => {}
    }
}

/// The workspaces (built in, then yours), and Reset, Save Workspace… and Manage Workspaces….
fn workspace_items(app: &mut App, ui: &mut egui::Ui) {
    ui.set_min_width(210.0);
    let current = app.prefs.workspaces.current.clone();
    for key in app.prefs.workspaces.keys() {
        let name = crate::i18n::t_dyn(crate::dock::Workspaces::name(&key)).into_owned();
        if ui.add(Button::new(name).selected(key == current).min_size(vec2(0.0, 24.0))).clicked() {
            app.switch_workspace(&key);
            ui.close();
        }
    }
    ui.separator();
    if ui.press(tr!("Reset Workspace")).clicked() {
        app.reset_workspace();
        ui.close();
    }
    if ui.press(tr!("Save Workspace…")).clicked() {
        app.prompt =
            Some(crate::app::Prompt { title: tr_noop!("Save Workspace"), cmd: "view.save_workspace", key: "name", text: String::new(), focus: true });
        ui.close();
    }
    if ui.press(tr!("Manage Workspaces…")).clicked() {
        crate::workspaces_window::open(app);
        ui.close();
    }
}

/// The screens in the middle of the bar: what the animator is doing, each its own layout.
const SCREENS: [(&str, &str); 4] =
    [("designer", tr_noop!("Draw")), ("essentials", tr_noop!("Animate")), ("sound", tr_noop!("Sound")), ("publish", tr_noop!("Publish"))];

/// The width the screens' capsule takes, and the capsule itself, centred at `center`.
fn screen_widths(ui: &egui::Ui) -> (Vec<f32>, f32) {
    let widths: Vec<f32> = SCREENS
        .iter()
        .map(|(_, name)| ui.painter().layout_no_wrap(crate::i18n::t(name).to_string(), font(Type::Body), T.text).size().x + 28.0)
        .collect();
    let total = widths.iter().sum::<f32>() + 8.0;
    (widths, total)
}

fn screens(app: &mut App, ui: &mut egui::Ui, center: egui::Pos2) {
    let (widths, total) = screen_widths(ui);
    let capsule = Rect::from_center_size(center, vec2(total, 32.0));
    ui.painter().rect_filled(capsule, 16.0, T.panel);
    let mut x = capsule.left() + 4.0;
    let current = app.prefs.workspaces.current.clone();
    for ((key, name), w) in SCREENS.into_iter().zip(widths) {
        let r = Rect::from_min_size(pos2(x, capsule.top() + 3.0), vec2(w, 26.0));
        x = r.right();
        let label = crate::i18n::t(name).to_string();
        let selected = key == current;
        let resp = ui.interact(r, egui::Id::unique(("screen", key)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, true, selected, label.clone()));
        let fill = if selected {
            T.text
        } else if resp.hovered() {
            T.hover
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(r, 13.0, fill);
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label.as_str(), font(Type::Body), if selected { T.chrome } else { T.text_dim });
        crate::a11y::focus_ring(ui, &resp);
        if resp.clicked() {
            if key == "publish" {
                crate::publish_panel::open(app);
            } else if !selected {
                app.switch_workspace(key);
            }
        }
    }
}

/// The Export button: an accent pill, publishing with the current settings (File › Publish).
fn export_pill(app: &mut App, ui: &mut egui::Ui, rx: &mut f32, cy: f32) {
    let label = tr!("Export");
    let w = ui.painter().layout_no_wrap(label.to_string(), font(Type::Body), T.text).size().x + 32.0;
    let r = Rect::from_min_size(pos2(*rx - w, cy - 15.0), vec2(w, 30.0));
    *rx = r.left() - 8.0;
    let resp = ui.interact(r, egui::Id::unique("export_pill"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, label));
    let fill = if resp.hovered() { T.accent_text } else { T.accent };
    ui.painter().rect_filled(r, 15.0, fill);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, font(Type::Body), T.on_fill);
    crate::a11y::focus_ring(ui, &resp);
    if resp.clicked() {
        app.request("file.publish", serde_json::json!({}));
    }
}

/// The least room the scene and the open symbols take beside the document's name.
const SCENES_W: f32 = 150.0;

/// Draws the top bar in `rect` and handles its clicks. Says whether the scene and the open symbols
/// fitted beside the document's name (they take a row under the bar otherwise).
pub fn show(app: &mut App, ui: &mut egui::Ui, rect: Rect) -> bool {
    let p = ui.painter().clone();
    // The bar is the window's frame around the islands: the window colour, no line under it.
    p.rect_filled(rect, 0.0, T.chrome);
    if app.custom_titlebar || crate::platform::OS == crate::platform::Os::Mac {
        crate::titlebar::drag_area(ui, rect);
    }
    let cy = rect.center().y;
    // macOS: the traffic lights sit over the bar's start.
    // Nodalia's window controls at the left (the desktop's choice on Linux) take the bar's first
    // stretch and the right end is free.
    let side = crate::titlebar::side(app);
    let controls_left = side == Some(nodalia_theme::titlebar::Side::Left);
    let mut x = rect.min.x
        + if controls_left {
            crate::titlebar::WIDTH + nodalia_theme::titlebar::CONTENT_GAP
        } else {
            crate::platform::menu_inset().max(crate::theme::ISLAND_GAP + 2.0)
        };
    let square = |x: f32| Rect::from_min_size(pos2(x, cy - BUTTON / 2.0), vec2(BUTTON, BUTTON));
    main_menu(app, ui, square(x));
    x += BUTTON + 4.0;
    let home = square(x);
    if icon_button(ui, home, "home", tr!("Home"), app.start.is_some()).on_hover_text(tr!("Home")).clicked() {
        if app.start.is_some() {
            app.start = None;
        } else {
            crate::start::open(app);
        }
    }
    x = home.max.x + 8.0;
    // The menus, unless the desktop shows them in its own bar.
    let mut left_end = x;
    if !crate::global_menu::shown() && app.prefs.inline_menu_bar {
        let menu_rect = Rect::from_min_max(pos2(x, rect.min.y + 8.0), pos2(rect.max.x, rect.max.y - 8.0));
        let mut mu = ui.new_child(egui::UiBuilder::new().max_rect(menu_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        {
            let v = mu.visuals_mut();
            v.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            v.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
            v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, T.text_dim);
        }
        left_end = crate::menus::bar(app, &mut mu);
    }
    // Right group, from the right: window controls, then the workspace selector.
    let mut rx =
        rect.max.x - if side == Some(nodalia_theme::titlebar::Side::Right) { crate::titlebar::WIDTH + 4.0 } else { crate::theme::ISLAND_GAP + 2.0 };
    if let Some(side) = side {
        crate::titlebar::window_controls(ui, rect, side);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if app.assistant_offered() {
        let r = Rect::from_min_size(pos2(rx - BUTTON, cy - BUTTON / 2.0), vec2(BUTTON, BUTTON));
        rx = r.min.x - 4.0;
        let mut au = ui.new_child(egui::UiBuilder::new().max_rect(r));
        app.assistant_button(&mut au, BUTTON);
    }
    export_pill(app, ui, &mut rx, cy);
    // The screens in the middle of the bar (clear of the groups either side), then the
    // document's name after the hamburger.
    let (_, total) = screen_widths(ui);
    let center = rect.center().x.min(rx - 8.0 - total / 2.0).max(left_end + 8.0 + total / 2.0);
    screens(app, ui, pos2(center, cy));
    let name = app.s.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| tr!("Untitled").to_string(), |n| n.to_string_lossy().into_owned());
    let title = if app.s.is_dirty() { tr!("{name} — Edited", name = name) } else { name };
    let (left, right) = (left_end + 4.0, center - total / 2.0 - 12.0);
    // Each open symbol adds its name to the row.
    let scenes_w = SCENES_W + 90.0 * app.s.editing.len() as f32;
    let scenes = app.start.is_none() && right - left > scenes_w + 60.0;
    let mut title_end = left;
    if right > left + 40.0 {
        let mut job = egui::text::LayoutJob::simple_singleline(title, font(Type::Heading), T.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width(right - left - if scenes { scenes_w } else { 0.0 });
        let galley = p.layout_job(job);
        let at = pos2(left, cy - galley.size().y / 2.0);
        title_end = at.x + galley.size().x;
        p.with_clip_rect(Rect::from_min_max(pos2(left, rect.min.y), pos2(right, rect.max.y))).galley(at, galley, T.text);
    }
    if scenes {
        let room = Rect::from_min_max(pos2(title_end + 12.0, rect.min.y), pos2(right, rect.max.y));
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(room).id_salt("top_bar_scenes"));
        row.set_clip_rect(room.intersect(ui.clip_rect()));
        crate::panels::edit_bar(app, &mut row);
    }
    scenes
}
