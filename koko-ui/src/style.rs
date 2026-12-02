//! One look for buttons, fields and panels. Colours come from the generated tokens, corners are sharp.
use crate::design::Palette;
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color};

/// Sharp corners, from `shapes.sharp` in tokens.json.
pub const R_SM: f32 = 3.0;
pub const R_MD: f32 = 5.0;

pub fn flat(c: Color) -> Option<Background> {
    Some(Background::Color(c))
}

pub fn fill(c: Color) -> container::Style {
    container::Style {
        background: flat(c),
        ..Default::default()
    }
}

pub fn panel(p: &'static Palette) -> container::Style {
    container::Style {
        background: flat(p.surface),
        border: Border {
            radius: R_MD.into(),
            width: 1.0,
            color: p.line,
        },
        ..Default::default()
    }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r * t + b.r * (1.0 - t),
        g: a.g * t + b.g * (1.0 - t),
        b: a.b * t + b.b * (1.0 - t),
        a: 1.0,
    }
}

/// Kinds of button: the primary action, a selected list row, and the quiet default.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Selected,
    Quiet,
    Danger,
}

pub fn button_style(p: &'static Palette, kind: Kind, st: button::Status) -> button::Style {
    let hover = matches!(st, button::Status::Hovered | button::Status::Pressed);
    let disabled = matches!(st, button::Status::Disabled);
    let (bg, fg) = match kind {
        Kind::Primary => (
            Some(if hover {
                mix(p.accent, p.ink, 0.88)
            } else {
                p.accent
            }),
            p.on_accent,
        ),
        Kind::Danger => (
            Some(if hover {
                mix(p.danger, p.ink, 0.88)
            } else {
                p.danger
            }),
            p.on_accent,
        ),
        Kind::Selected => (Some(p.highlight), p.ink),
        Kind::Quiet => (if hover { Some(p.surface2) } else { None }, p.ink2),
    };
    button::Style {
        background: bg.map(|c| Background::Color(if disabled { mix(c, p.bg, 0.4) } else { c })),
        text_color: if disabled { p.ink3 } else { fg },
        border: Border {
            radius: R_SM.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn field_style(p: &'static Palette, st: text_input::Status) -> text_input::Style {
    let focused = matches!(st, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(p.surface2),
        border: Border {
            radius: R_SM.into(),
            width: if focused { 2.0 } else { 0.0 },
            color: p.accent,
        },
        icon: p.ink2,
        placeholder: p.ink3,
        value: p.ink,
        selection: Color {
            a: 0.35,
            ..p.accent
        },
    }
}
