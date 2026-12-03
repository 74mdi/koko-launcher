//! The Koko Launcher window. Backend work lives in koko-core; this crate only draws and wires.
mod app;
mod icons;
mod palette;
mod presence;
mod readme;
mod style;

#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../../design/generated/tokens_iced.rs"]
pub mod design;

pub use app::run;
