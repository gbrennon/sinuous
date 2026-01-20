//! Color Definitions for Themes
//!
//! This module defines the color types and structures used by the theme system.
//!
//! # Design Pattern: Value Object (DDD)
//!
//! Colors are **Value Objects** in Domain-Driven Design terminology:
//! - They are immutable
//! - They have no identity (two colors with the same RGB values are equal)
//! - They are defined entirely by their attributes
//!
//! # Architecture
//!
//! `ThemeColor` provides an abstraction layer between our theme system and
//! ratatui's `Color` type, following the **Anti-Corruption Layer** pattern
//! from DDD. This allows the theme system to evolve independently.

use ratatui::style::Color;
use serde_derive::{Deserialize, Serialize};

/// A theme color that can be converted to ratatui's Color.
///
/// This type acts as an **Anti-Corruption Layer** (DDD) between
/// our domain model and the ratatui library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ThemeColor {
    /// RGB color with explicit red, green, blue values (0-255)
    Rgb { r: u8, g: u8, b: u8 },
    /// Named color from ratatui's palette
    Named(NamedColor),
    /// 256-color palette index
    Indexed(u8),
    /// Hex color string (stored as RGB after parsing)
    #[serde(skip)]
    Hex(u8, u8, u8),
}

/// Named colors matching ratatui's basic color palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NamedColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    Gray,
    DarkGray,
    LightRed,
    LightGreen,
    LightYellow,
    LightBlue,
    LightMagenta,
    LightCyan,
    White,
    Reset,
}

impl ThemeColor {
    /// Create a new RGB color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        ThemeColor::Rgb { r, g, b }
    }

    /// Create a color from a hex string (e.g., "#ff0000" or "ff0000").
    ///
    /// # Panics
    ///
    /// Panics if the hex string is invalid.
    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        if hex.len() != 6 {
            panic!("Invalid hex color: {}", hex);
        }
        let r = u8::from_str_radix(&hex[0..2], 16).expect("Invalid hex color");
        let g = u8::from_str_radix(&hex[2..4], 16).expect("Invalid hex color");
        let b = u8::from_str_radix(&hex[4..6], 16).expect("Invalid hex color");
        ThemeColor::Hex(r, g, b)
    }

    /// Try to create a color from a hex string, returning None if invalid.
    pub fn try_from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(ThemeColor::Hex(r, g, b))
    }

    /// Create a named color.
    pub const fn named(color: NamedColor) -> Self {
        ThemeColor::Named(color)
    }

    /// Create an indexed color (256-color palette).
    pub const fn indexed(index: u8) -> Self {
        ThemeColor::Indexed(index)
    }
}

impl From<ThemeColor> for Color {
    fn from(tc: ThemeColor) -> Self {
        match tc {
            ThemeColor::Rgb { r, g, b } => Color::Rgb(r, g, b),
            ThemeColor::Hex(r, g, b) => Color::Rgb(r, g, b),
            ThemeColor::Indexed(i) => Color::Indexed(i),
            ThemeColor::Named(named) => match named {
                NamedColor::Black => Color::Black,
                NamedColor::Red => Color::Red,
                NamedColor::Green => Color::Green,
                NamedColor::Yellow => Color::Yellow,
                NamedColor::Blue => Color::Blue,
                NamedColor::Magenta => Color::Magenta,
                NamedColor::Cyan => Color::Cyan,
                NamedColor::Gray => Color::Gray,
                NamedColor::DarkGray => Color::DarkGray,
                NamedColor::LightRed => Color::LightRed,
                NamedColor::LightGreen => Color::LightGreen,
                NamedColor::LightYellow => Color::LightYellow,
                NamedColor::LightBlue => Color::LightBlue,
                NamedColor::LightMagenta => Color::LightMagenta,
                NamedColor::LightCyan => Color::LightCyan,
                NamedColor::White => Color::White,
                NamedColor::Reset => Color::Reset,
            },
        }
    }
}

impl Default for ThemeColor {
    fn default() -> Self {
        ThemeColor::Named(NamedColor::White)
    }
}

/// Complete color palette for a theme.
///
/// This structure follows the **Value Object** pattern from DDD,
/// representing an immutable collection of colors that define a theme's appearance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColors {
    // Title bar
    pub title_fg: ThemeColor,
    pub title_bg: ThemeColor,

    // General text
    pub text: ThemeColor,
    pub dimmed: ThemeColor,

    // Interactive elements
    pub highlight: ThemeColor,
    pub active: ThemeColor,

    // Borders
    pub border: ThemeColor,

    // Progress bar/gauge
    pub gauge_fg: ThemeColor,
    pub gauge_bg: ThemeColor,

    // Tabs
    pub tab_fg: ThemeColor,
    pub tab_selected: ThemeColor,

    // Volume indicator
    pub volume: ThemeColor,

    // Status colors
    pub error: ThemeColor,
    pub warning: ThemeColor,
    pub success: ThemeColor,

    // Background
    pub background: ThemeColor,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            title_fg: ThemeColor::named(NamedColor::Yellow),
            title_bg: ThemeColor::named(NamedColor::DarkGray),
            text: ThemeColor::named(NamedColor::White),
            dimmed: ThemeColor::named(NamedColor::DarkGray),
            highlight: ThemeColor::named(NamedColor::LightMagenta),
            active: ThemeColor::named(NamedColor::Green),
            border: ThemeColor::named(NamedColor::White),
            gauge_fg: ThemeColor::named(NamedColor::LightGreen),
            gauge_bg: ThemeColor::named(NamedColor::Black),
            tab_fg: ThemeColor::named(NamedColor::White),
            tab_selected: ThemeColor::named(NamedColor::Cyan),
            volume: ThemeColor::named(NamedColor::White),
            error: ThemeColor::named(NamedColor::Red),
            warning: ThemeColor::named(NamedColor::Yellow),
            success: ThemeColor::named(NamedColor::Green),
            background: ThemeColor::named(NamedColor::Reset),
        }
    }
}

/// A reusable color palette for creating themes.
///
/// This structure provides semantic color names that can be mapped
/// to theme-specific colors.
#[derive(Debug, Clone)]
pub struct ColorPalette {
    pub bg0: ThemeColor,
    pub bg1: ThemeColor,
    pub bg2: ThemeColor,
    pub fg0: ThemeColor,
    pub fg1: ThemeColor,
    pub fg2: ThemeColor,
    pub red: ThemeColor,
    pub green: ThemeColor,
    pub yellow: ThemeColor,
    pub blue: ThemeColor,
    pub purple: ThemeColor,
    pub aqua: ThemeColor,
    pub orange: ThemeColor,
    pub gray: ThemeColor,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_color_rgb() {
        let color = ThemeColor::rgb(255, 128, 64);
        match color {
            ThemeColor::Rgb { r, g, b } => {
                assert_eq!(r, 255);
                assert_eq!(g, 128);
                assert_eq!(b, 64);
            }
            _ => panic!("Expected Rgb variant"),
        }
    }

    #[test]
    fn test_theme_color_from_hex() {
        let color = ThemeColor::from_hex("#ff8040");
        match color {
            ThemeColor::Hex(r, g, b) => {
                assert_eq!(r, 255);
                assert_eq!(g, 128);
                assert_eq!(b, 64);
            }
            _ => panic!("Expected Hex variant"),
        }

        // Without #
        let color = ThemeColor::from_hex("00ff00");
        match color {
            ThemeColor::Hex(r, g, b) => {
                assert_eq!(r, 0);
                assert_eq!(g, 255);
                assert_eq!(b, 0);
            }
            _ => panic!("Expected Hex variant"),
        }
    }

    #[test]
    fn test_theme_color_try_from_hex() {
        assert!(ThemeColor::try_from_hex("#ff8040").is_some());
        assert!(ThemeColor::try_from_hex("invalid").is_none());
        assert!(ThemeColor::try_from_hex("#fff").is_none()); // Too short
        assert!(ThemeColor::try_from_hex("#gggggg").is_none()); // Invalid hex
    }

    #[test]
    fn test_theme_color_to_ratatui_color() {
        let rgb = ThemeColor::rgb(255, 128, 64);
        assert_eq!(Color::from(rgb), Color::Rgb(255, 128, 64));

        let hex = ThemeColor::from_hex("#ff8040");
        assert_eq!(Color::from(hex), Color::Rgb(255, 128, 64));

        let named = ThemeColor::named(NamedColor::Red);
        assert_eq!(Color::from(named), Color::Red);

        let indexed = ThemeColor::indexed(42);
        assert_eq!(Color::from(indexed), Color::Indexed(42));
    }

    #[test]
    fn test_theme_color_default() {
        let color = ThemeColor::default();
        assert_eq!(Color::from(color), Color::White);
    }

    #[test]
    fn test_theme_colors_default() {
        let colors = ThemeColors::default();
        assert_eq!(Color::from(colors.title_fg), Color::Yellow);
        assert_eq!(Color::from(colors.error), Color::Red);
        assert_eq!(Color::from(colors.success), Color::Green);
    }

    #[test]
    fn test_named_color_conversions() {
        let colors = vec![
            (NamedColor::Black, Color::Black),
            (NamedColor::Red, Color::Red),
            (NamedColor::Green, Color::Green),
            (NamedColor::Yellow, Color::Yellow),
            (NamedColor::Blue, Color::Blue),
            (NamedColor::Magenta, Color::Magenta),
            (NamedColor::Cyan, Color::Cyan),
            (NamedColor::Gray, Color::Gray),
            (NamedColor::DarkGray, Color::DarkGray),
            (NamedColor::LightRed, Color::LightRed),
            (NamedColor::LightGreen, Color::LightGreen),
            (NamedColor::LightYellow, Color::LightYellow),
            (NamedColor::LightBlue, Color::LightBlue),
            (NamedColor::LightMagenta, Color::LightMagenta),
            (NamedColor::LightCyan, Color::LightCyan),
            (NamedColor::White, Color::White),
            (NamedColor::Reset, Color::Reset),
        ];

        for (named, expected) in colors {
            let theme_color = ThemeColor::named(named);
            assert_eq!(Color::from(theme_color), expected);
        }
    }
}
