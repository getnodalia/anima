//! The loading banner: Ánima's icon beside Muybridge's *The Horse in Motion* while the window
//! gets ready. The Nodalia apps share it (`nodalia-splash`).

use crate::prefs::Prefs;
use nodalia_splash::{Colors, Splash, preference::STAYS};
use nodalia_theme::for_egui::color;

const BACKDROP: &[u8] = include_bytes!("../assets/splash/anima.jpg");
/// Who made the pictures, as the banner prints it.
const CREDIT: &str = "Eadweard Muybridge, 1878"; // i18n-exempt: a name and a year

/// The banner in the person's theme and language, or `None` when they switched it off.
/// `theme` is the command line's palette for this run, if any.
pub fn banner(prefs: &Prefs, theme: Option<crate::theme::Palette>) -> Option<Splash> {
    if !prefs.loading_banner {
        return None;
    }
    let language = crate::i18n::set_language(&prefs.language);
    let palette = theme.unwrap_or_else(|| prefs.palette(crate::platform::system_look()));
    let p = if palette == crate::theme::Palette::Light { crate::theme::NL } else { crate::theme::ND };
    let colors = Colors::new(
        color(p.surface_window),
        color(p.surface_panel),
        color(p.text_primary),
        color(p.text_secondary),
        color(p.accent_default),
        color(p.control_track),
    );
    let icon = crate::platform::app_icon().picture(256);
    let mut splash =
        Splash::new("Ánima", env!("CARGO_PKG_VERSION"), colors).with_status(tr!("Starting…")).with_backdrop_jpeg(BACKDROP).with_credit(CREDIT);
    if icon.width > 0 && icon.height > 0 {
        splash = splash.with_icon_rgba(icon.rgba, icon.width, icon.height);
    }
    splash = splash.with_home(crate::platform::config_dir(), &["prefs.json"], language);
    if prefs.loading_banner_stay > 0 && STAYS.contains(&prefs.loading_banner_stay) {
        splash = splash.with_min_visible(std::time::Duration::from_secs(prefs.loading_banner_stay));
    }
    Some(splash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banner_is_on_until_it_is_switched_off() {
        assert!(Prefs::default().loading_banner);
        assert!(Prefs::from_json("{}").loading_banner, "a file from before the banner keeps it on");
        assert!(banner(&Prefs::default(), None).is_some());
        let off = Prefs::from_json(r#"{"loading_banner": false}"#);
        assert!(banner(&off, None).is_none());
        assert_eq!(Prefs::default().loading_banner_stay, 0);
        assert_eq!(Prefs::from_json(r#"{"loading_banner_stay": 3}"#).loading_banner_stay, 3);
    }
}
