//! The Linux desktop's global menu (NDL): Ánima's menus exported to the desktop's top bar through
//! `nodalia-global-menu`, so a top bar that shows the focused app's menus (Nodalix's)
//! shows Ánima's, and the window's top bar leaves them out while it does.
//!
//! The menus are the engine's: every command with a menu path, under the same top menus as the
//! window's bar, plus the window's own entries (Preferences, Exit, the zoom, Keyboard Shortcuts,
//! the Start Screen, the user guide, About). A chosen item reaches the app as a click on the
//! window's menu does ([`App::invoke`]). Items the window's menus draw by hand (a panel's tick,
//! a recent file) stay in the window and the command palette (Ctrl+K).
//!
//! The registration names this process rather than a window (a Wayland window has no global id),
//! so only a registrar that pairs a menu with its window by process can show it: Nodalix's, whose
//! process also owns `space.unmade.GlobalMenu`. With any other registrar, none, or one that goes
//! away, the menus stay in (or come back to) the window.

use std::sync::atomic::{AtomicBool, Ordering};

/// Set while the desktop's top bar shows Ánima's menus.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// The desktop shows Ánima's menus in its own bar.
pub fn shown() -> bool {
    SHOWN.load(Ordering::Relaxed)
}

/// One entry of the exported menus: the id it runs, its label, its menu path (top menu first) and
/// whether it can run now.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub path: Vec<String>,
    pub enabled: bool,
    pub checked: Option<bool>,
}

/// The window's own entries, which are not engine commands: id, label, top menu.
pub const OWN: [(&str, &str, &str); 9] = [
    ("ui.prefs", tr_noop!("Preferences…"), "Edit"), // i18n-exempt: a top menu's key, translated where drawn
    ("ui.exit", tr_noop!("Exit"), "File"),          // i18n-exempt: a top menu's key, translated where drawn
    ("ui.start", tr_noop!("Start Screen"), "File"), // i18n-exempt: a top menu's key, translated where drawn
    ("ui.zoom_in", tr_noop!("Zoom In"), "View"),    // i18n-exempt: a top menu's key, translated where drawn
    ("ui.zoom_out", tr_noop!("Zoom Out"), "View"),  // i18n-exempt: a top menu's key, translated where drawn
    ("ui.fit", tr_noop!("Fit in Window"), "View"),  // i18n-exempt: a top menu's key, translated where drawn
    ("ui.shortcuts", tr_noop!("Keyboard Shortcuts"), "Help"), // i18n-exempt: a top menu's key, translated where drawn
    ("ui.guide", tr_noop!("User Guide"), "Help"),   // i18n-exempt: a top menu's key, translated where drawn
    ("ui.about", tr_noop!("About Ánima"), "Help"),  // i18n-exempt: a top menu's key, translated where drawn
];

/// The menus as the desktop shows them: the engine's commands with a menu path, then the
/// window's own entries, in the window bar's menu order.
pub fn items(app: &crate::app::App) -> Vec<Item> {
    let mut out = Vec::new();
    for spec in anima_engine::commands() {
        if spec.menu.is_empty() || crate::platform::unavailable(spec.id).is_some() {
            continue;
        }
        let path: Vec<String> = spec.menu.split('/').map(|s| crate::i18n::t(s).to_string()).collect();
        out.push(Item {
            id: spec.id.to_string(),
            label: crate::i18n::t_cmd(spec.id, spec.label).to_string(),
            path,
            enabled: crate::menus::enabled_for(app, spec.id),
            checked: crate::menus::checked_for(app, spec.id),
        });
    }
    for (id, label, top) in OWN {
        out.push(Item {
            id: id.to_string(),
            label: crate::i18n::t(label).to_string(),
            path: vec![crate::i18n::t(top).to_string()],
            enabled: true,
            checked: None,
        });
    }
    out
}

/// Runs an item the desktop's menu sent: an engine command as the window's menu runs it, or one
/// of the window's own entries.
pub fn run(app: &mut crate::app::App, ctx: &egui::Context, id: &str) {
    let canvas = app.stage_cache.canvas;
    match id {
        "ui.prefs" => app.open_prefs(),
        "ui.exit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        "ui.start" => crate::start::open(app),
        "ui.zoom_in" => {
            let z = app.view.zoom * 1.5;
            app.zoom_about(canvas, canvas.center(), z);
        }
        "ui.zoom_out" => {
            let z = app.view.zoom / 1.5;
            app.zoom_about(canvas, canvas.center(), z);
        }
        "ui.fit" => app.view.fit = true,
        "ui.shortcuts" => app.show_shortcuts = true,
        "ui.guide" => app.open_user_guide(),
        "ui.about" => app.show_about = true,
        _ => {
            if let Some(spec) = anima_engine::commands().into_iter().find(|c| c.id == id) {
                app.invoke(spec.id);
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub use dbus::{GlobalMenu, install};

/// The exporter's side: the menus go to the desktop through `nodalia-global-menu`, the exporter
/// every Nodalia app shares.
#[cfg(target_os = "linux")]
mod dbus {
    use super::{Item, SHOWN};
    use nodalia_global_menu::{Action, Entry, GlobalMenu as Exporter, Menu};
    use std::sync::atomic::Ordering;

    /// The exporter's menus for `items`: the top menus in the window bar's order, and a submenu
    /// where its first item is. A menu not in the bar is left out.
    pub(super) fn menus(items: &[Item]) -> Vec<Menu> {
        fn level(items: &[&Item], depth: usize) -> Vec<Entry> {
            let mut entries = Vec::new();
            let mut subs: Vec<&str> = Vec::new();
            for it in items {
                match it.path.get(depth).map(String::as_str) {
                    Some(sub) => {
                        if subs.contains(&sub) {
                            continue;
                        }
                        subs.push(sub);
                        let inner: Vec<&Item> = items.iter().copied().filter(|x| x.path.get(depth).map(String::as_str) == Some(sub)).collect();
                        entries.push(Entry::Submenu(Menu::new(sub.to_string(), level(&inner, depth.saturating_add(1)))));
                    }
                    None => {
                        let mut action = Action::new(it.id.clone(), it.label.clone()).enabled(it.enabled);
                        if let Some(on) = it.checked {
                            action = action.checked(on);
                        }
                        entries.push(Entry::Action(action));
                    }
                }
            }
            entries
        }
        crate::menus::TOP_MENUS
            .iter()
            .filter_map(|top| {
                let top = crate::i18n::t(top);
                let mine: Vec<&Item> = items.iter().filter(|i| i.path.first().map(String::as_str) == Some(top)).collect();
                (!mine.is_empty()).then(|| Menu::new(top.to_string(), level(&mine, 1)))
            })
            .collect()
    }

    /// What the app keeps of the global menu.
    pub struct GlobalMenu {
        exporter: Exporter,
    }

    impl GlobalMenu {
        /// The ids of the items chosen in the top bar since the last call, to run with
        /// [`super::run`]. Also keeps [`super::shown`] current.
        pub fn take(&self) -> Vec<String> {
            SHOWN.store(self.exporter.shown(), Ordering::Relaxed);
            self.exporter.take()
        }

        /// Takes `items` to the desktop when they changed since last time.
        pub fn update(&mut self, items: &[Item]) {
            self.exporter.update(&menus(items));
        }
    }

    /// Exports the menus and registers them with the desktop's registrar, now and whenever a
    /// registrar appears. `None` (the menus stay in the window) without a session bus.
    pub fn install(ctx: &egui::Context, items: &[Item]) -> Option<GlobalMenu> {
        let wake = ctx.clone();
        let exporter = Exporter::start(&menus(items), move || wake.request_repaint())?;
        SHOWN.store(exporter.shown(), Ordering::Relaxed);
        Some(GlobalMenu { exporter })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn item(id: &str, label: &str, path: &[&str], enabled: bool) -> Item {
            Item { id: id.into(), label: label.into(), path: path.iter().map(|s| s.to_string()).collect(), enabled, checked: Some(false) }
        }

        fn items() -> Vec<Item> {
            vec![
                item("edit.undo", "Undo", &["Edit"], true),
                item("file.new_doc", "New_Doc", &["File"], true),
                item("file.export.png", "PNG", &["File", "Export"], true),
                item("file.export.gif", "GIF", &["File", "Export"], false),
                item("file.save", "Save", &["File"], true),
                item("nowhere", "Lost", &["Nowhere"], true),
            ]
        }

        #[test]
        fn menus_follow_the_window_bar() {
            let m = menus(&items());
            // File comes before Edit, as in the bar; a menu not in the bar is left out.
            assert_eq!(m.iter().map(|m| m.title.as_str()).collect::<Vec<_>>(), vec!["File", "Edit"]);
            // The submenu sits where its first item was; checks are shown.
            let file = &m[0].entries;
            assert_eq!(file.len(), 3);
            assert_eq!(file[0], Entry::Action(Action::new("file.new_doc", "New_Doc").enabled(true).checked(false)));
            let Entry::Submenu(export) = &file[1] else { panic!("Export is a submenu") };
            assert_eq!(export.title, "Export");
            assert_eq!(export.entries.len(), 2);
            assert_eq!(export.entries[1], Entry::Action(Action::new("file.export.gif", "GIF").enabled(false).checked(false)));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_menu_command_is_exported_under_a_window_menu() {
        let ctx = egui::Context::default();
        let app = crate::app::App::with_context(&ctx, anima_engine::Session::new(anima_engine::doc::sample::demo()), Some("unused.png".into()));
        let items = super::items(&app);
        let tops: Vec<&str> = crate::menus::TOP_MENUS.to_vec();
        assert!(items.iter().any(|i| i.id == "file.save"));
        assert!(items.iter().all(|i| i.path.first().is_some_and(|t| tops.contains(&t.as_str()))), "every item sits under a top menu of the bar");
    }
}
