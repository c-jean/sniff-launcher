//! Color themes. The background is always the terminal's own: `Daylight` is for
//! light ones and the rest for dark ones.

use ratatui::{
    crossterm::style::{Color as AnsiColor, Stylize as _},
    style::{Color, Modifier, Style},
};

use crate::config::ThemeName;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// Mascot, its name, prompt, keys and markers.
    pub accent: Color,
    /// The mascot's nose and the characters that match the search.
    pub secondary: Color,
    /// Decoration only, never text: it is too faint to be read.
    pub tertiary: Color,
    /// The selected row, which has to stand out at once.
    pub selected: Style,
    pub text: Color,
    /// Paths, column titles and help.
    pub muted: Color,
    pub warning: Color,
    pub success: Color,
}

const fn highlight(text: Color, background: Color) -> Style {
    Style::new()
        .fg(text)
        .bg(background)
        .add_modifier(Modifier::BOLD)
}

const fn hex(value: u32) -> Color {
    let [_, r, g, b] = value.to_be_bytes();
    Color::Rgb(r, g, b)
}

/// Leather, copper and gold.
const BLOODHOUND: Theme = Theme {
    accent: hex(0xE7B45A),
    secondary: hex(0xC98A45),
    tertiary: hex(0xA9683F),
    selected: highlight(hex(0x21180F), hex(0xE7B45A)),
    text: hex(0xD9D2C6),
    muted: hex(0x8C887F),
    warning: hex(0xE7B45A),
    success: hex(0x86A987),
};

/// Steel blue and silver.
const MIDNIGHT: Theme = Theme {
    accent: hex(0x8BA9D6),
    secondary: hex(0x6687B5),
    tertiary: hex(0x466181),
    selected: highlight(hex(0x111A27), hex(0x8BA9D6)),
    text: hex(0xD5DFEC),
    muted: hex(0x858F9F),
    warning: hex(0xD9B36C),
    success: hex(0x82B8A5),
};

/// Forest, moss and olive.
const MOSS: Theme = Theme {
    accent: hex(0xA4BC79),
    secondary: hex(0x7F9D61),
    tertiary: hex(0x536F48),
    selected: highlight(hex(0x141A0F), hex(0xA4BC79)),
    text: hex(0xD8E0CC),
    muted: hex(0x899184),
    warning: hex(0xD9B36C),
    success: hex(0x8FB8A0),
};

/// The Bloodhound colors, darkened for a light background.
const DAYLIGHT: Theme = Theme {
    accent: hex(0x7A4B00),
    secondary: hex(0xA4551C),
    tertiary: hex(0xC08A63),
    selected: highlight(hex(0xFFF8EC), hex(0x7A4B00)),
    text: hex(0x2B2620),
    muted: hex(0x66615A),
    warning: hex(0x7A4B00),
    success: hex(0x3D6B45),
};

impl Theme {
    pub fn new(name: ThemeName) -> Self {
        match name {
            ThemeName::Bloodhound => BLOODHOUND,
            ThemeName::Midnight => MIDNIGHT,
            ThemeName::Moss => MOSS,
            ThemeName::Daylight => DAYLIGHT,
        }
    }

    /// `NO_COLOR` is honored.
    pub fn check(&self) -> String {
        match self.success {
            Color::Rgb(r, g, b) => "✓".with(AnsiColor::Rgb { r, g, b }).to_string(),
            _ => "✓".to_string(),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        BLOODHOUND
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Relative luminance, as defined by WCAG.
    fn luminance(color: Color) -> Option<f64> {
        let Color::Rgb(r, g, b) = color else {
            return None;
        };
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        Some(0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b))
    }

    fn contrast(a: Color, b: Color) -> Option<f64> {
        let (a, b) = (luminance(a)?, luminance(b)?);
        Some((a.max(b) + 0.05) / (a.min(b) + 0.05))
    }

    /// WCAG asks for 4.5 to 1 for normal text.
    #[test]
    fn every_text_color_is_readable_on_its_background() {
        let (dark, light) = (hex(0x1C1E25), hex(0xF3F3F3));
        for (theme, background) in [
            (BLOODHOUND, dark),
            (MIDNIGHT, dark),
            (MOSS, dark),
            (DAYLIGHT, light),
        ] {
            let colors = [
                theme.accent,
                theme.secondary,
                theme.text,
                theme.muted,
                theme.warning,
                theme.success,
            ];
            for color in colors {
                let ratio = contrast(color, background).unwrap();
                // The secondary color only marks single characters, bold or underlined.
                let needed = if color == theme.secondary { 3.0 } else { 4.5 };
                assert!(ratio >= needed, "{color:?} is {ratio:.1}");
            }
            let (text, bar) = (theme.selected.fg.unwrap(), theme.selected.bg.unwrap());
            assert!(contrast(text, bar).unwrap() >= 4.5, "{bar:?}");
        }
    }
}
