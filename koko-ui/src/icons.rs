//! Icons from design/icons. The SVGs use `currentColor`; the svg style supplies it.
use iced::widget::svg::{self, Svg};
use iced::{Color, Length};

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(pub const $name: &[u8] = include_bytes!(concat!("../../design/icons/", $file, ".svg"));)*
    };
}

icons! {
    PLUS => "plus", SEARCH => "search", SETTINGS => "settings", REFRESH => "refresh", SUN => "sun", MOON => "moon", BACK => "back",
}

/// A square icon of `size` logical pixels tinted with `color`.
pub fn icon<'a>(bytes: &'static [u8], size: f32, color: Color) -> Svg<'a> {
    Svg::new(svg::Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
}
