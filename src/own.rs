//! Nodui's own controls ([`nodui_controls`]) with Ánima's look: its colours and its words.

pub(crate) use nodui_controls::{Area, Button, Capsule, Combo, Controls, Dialog, Field, Number, Radio};

use crate::theme::{T, creator};
use egui::Context;
use nodui_controls::{Look, Words};

/// Gives the controls the look of the active palette and their words in the interface language.
pub(crate) fn dress(ctx: &Context) {
    look().set(ctx);
}

pub(crate) fn look() -> Look {
    Look {
        accent: T.accent,
        text: T.text,
        faint: T.text_dim,
        panel: T.panel_alt,
        hover: T.hover,
        pressed: T.active,
        radius: T.rc(),
        title: "semibold", // i18n-exempt: a font's name
        close: Some(|ui, at, id| nodalia_theme::creator::close_button(ui, &creator(), at, id)),
        words: Words {
            close: tr!("Close"),
            hue: tr!("Hue"),
            saturation: tr!("Saturation"),
            brightness: tr!("Brightness"),
            opacity: tr!("Opacity"),
            code: tr!("Hex colour"),
        },
    }
}
