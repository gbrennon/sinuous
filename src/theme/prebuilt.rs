//! Prebuilt Theme Implementations
//!
//! This module provides ready-to-use theme implementations for popular color schemes.
//!
//! # Available Themes
//!
//! - **Default**: Standard terminal colors, works on any terminal
//! - **Gruvbox**: Warm, retro color scheme with earthy tones
//! - **Dracula**: Dark theme with purple accents
//! - **Catppuccin**: Pastel color palette (Mocha variant)
//! - **Badwolf**: High-contrast dark theme
//!
//! # Design Pattern: Strategy
//!
//! Each theme is a concrete implementation of the `Theme` trait,
//! following the Strategy pattern for interchangeable visual styles.

use super::{Theme, ThemeColor, ThemeColors};

/// Default theme using standard terminal colors.
///
/// This theme is designed to work well on any terminal emulator
/// without requiring true color support.
#[derive(Debug, Clone, Copy)]
pub struct DefaultTheme;

impl Theme for DefaultTheme {
    fn name(&self) -> &str {
        "default"
    }

    fn colors(&self) -> &ThemeColors {
        // Use a static reference to avoid allocations
        static COLORS: std::sync::OnceLock<ThemeColors> = std::sync::OnceLock::new();
        COLORS.get_or_init(ThemeColors::default)
    }
}

/// Gruvbox theme - warm, retro color scheme.
///
/// Based on the popular Gruvbox color palette by morhetz.
/// Uses the dark variant with medium contrast.
///
/// Reference: https://github.com/morhetz/gruvbox
#[derive(Debug, Clone, Copy)]
pub struct GruvboxTheme;

impl Theme for GruvboxTheme {
    fn name(&self) -> &str {
        "gruvbox"
    }

    fn colors(&self) -> &ThemeColors {
        static COLORS: std::sync::OnceLock<ThemeColors> = std::sync::OnceLock::new();
        COLORS.get_or_init(|| {
            // Gruvbox dark palette
            let bg0 = ThemeColor::from_hex("#282828");      // Dark background
            let bg1 = ThemeColor::from_hex("#3c3836");      // Lighter background
            let fg0 = ThemeColor::from_hex("#ebdbb2");      // Light foreground
            let fg1 = ThemeColor::from_hex("#d5c4a1");      // Slightly darker foreground
            let red = ThemeColor::from_hex("#fb4934");      // Bright red
            let green = ThemeColor::from_hex("#b8bb26");    // Bright green
            let yellow = ThemeColor::from_hex("#fabd2f");   // Bright yellow
            let _blue = ThemeColor::from_hex("#83a598");     // Bright blue
            let purple = ThemeColor::from_hex("#d3869b");   // Bright purple
            let aqua = ThemeColor::from_hex("#8ec07c");     // Bright aqua
            let orange = ThemeColor::from_hex("#fe8019");   // Bright orange
            let gray = ThemeColor::from_hex("#928374");     // Gray

            ThemeColors {
                title_fg: yellow,
                title_bg: bg1,
                text: fg0,
                dimmed: gray,
                highlight: purple,
                active: green,
                border: fg1,
                gauge_fg: aqua,
                gauge_bg: bg0,
                tab_fg: fg0,
                tab_selected: green,
                volume: orange,
                error: red,
                warning: yellow,
                success: green,
                background: bg0,
            }
        })
    }
}

/// Dracula theme - dark with purple accents.
///
/// Based on the Dracula color palette.
///
/// Reference: https://draculatheme.com/
#[derive(Debug, Clone, Copy)]
pub struct DraculaTheme;

impl Theme for DraculaTheme {
    fn name(&self) -> &str {
        "dracula"
    }

    fn colors(&self) -> &ThemeColors {
        static COLORS: std::sync::OnceLock<ThemeColors> = std::sync::OnceLock::new();
        COLORS.get_or_init(|| {
            // Dracula palette
            let background = ThemeColor::from_hex("#282a36");   // Background
            let current_line = ThemeColor::from_hex("#44475a"); // Current Line / Selection
            let foreground = ThemeColor::from_hex("#f8f8f2");   // Foreground
            let comment = ThemeColor::from_hex("#6272a4");      // Comment
            let cyan = ThemeColor::from_hex("#8be9fd");         // Cyan
            let green = ThemeColor::from_hex("#50fa7b");        // Green
            let orange = ThemeColor::from_hex("#ffb86c");       // Orange
            let pink = ThemeColor::from_hex("#ff79c6");         // Pink
            let purple = ThemeColor::from_hex("#bd93f9");       // Purple
            let red = ThemeColor::from_hex("#ff5555");          // Red
            let yellow = ThemeColor::from_hex("#f1fa8c");       // Yellow

            ThemeColors {
                title_fg: purple,
                title_bg: current_line,
                text: foreground,
                dimmed: comment,
                highlight: pink,
                active: green,
                border: purple,
                gauge_fg: cyan,
                gauge_bg: background,
                tab_fg: foreground,
                tab_selected: cyan,
                volume: orange,
                error: red,
                warning: yellow,
                success: green,
                background,
            }
        })
    }
}

/// Catppuccin theme - soothing pastel colors.
///
/// Uses the Mocha (dark) variant of Catppuccin.
///
/// Reference: https://github.com/catppuccin/catppuccin
#[derive(Debug, Clone, Copy)]
pub struct CatppuccinTheme;

impl Theme for CatppuccinTheme {
    fn name(&self) -> &str {
        "catppuccin"
    }

    fn colors(&self) -> &ThemeColors {
        static COLORS: std::sync::OnceLock<ThemeColors> = std::sync::OnceLock::new();
        COLORS.get_or_init(|| {
            // Catppuccin Mocha palette
            let base = ThemeColor::from_hex("#1e1e2e");       // Base background
            let surface0 = ThemeColor::from_hex("#313244");   // Surface
            let text = ThemeColor::from_hex("#cdd6f4");       // Text
            let _subtext0 = ThemeColor::from_hex("#a6adc8");   // Subtext
            let overlay0 = ThemeColor::from_hex("#6c7086");   // Overlay (muted)
            let red = ThemeColor::from_hex("#f38ba8");        // Red
            let green = ThemeColor::from_hex("#a6e3a1");      // Green
            let yellow = ThemeColor::from_hex("#f9e2af");     // Yellow
            let blue = ThemeColor::from_hex("#89b4fa");       // Blue
            let mauve = ThemeColor::from_hex("#cba6f7");      // Mauve (purple)
            let teal = ThemeColor::from_hex("#94e2d5");       // Teal
            let peach = ThemeColor::from_hex("#fab387");      // Peach
            let pink = ThemeColor::from_hex("#f5c2e7");       // Pink
            let lavender = ThemeColor::from_hex("#b4befe");   // Lavender

            ThemeColors {
                title_fg: mauve,
                title_bg: surface0,
                text,
                dimmed: overlay0,
                highlight: pink,
                active: green,
                border: lavender,
                gauge_fg: teal,
                gauge_bg: base,
                tab_fg: text,
                tab_selected: blue,
                volume: peach,
                error: red,
                warning: yellow,
                success: green,
                background: base,
            }
        })
    }
}

/// Badwolf theme - high-contrast dark theme.
///
/// Based on the Badwolf Vim color scheme by Steve Losh.
///
/// Reference: https://github.com/sjl/badwolf
#[derive(Debug, Clone, Copy)]
pub struct BadwolfTheme;

impl Theme for BadwolfTheme {
    fn name(&self) -> &str {
        "badwolf"
    }

    fn colors(&self) -> &ThemeColors {
        static COLORS: std::sync::OnceLock<ThemeColors> = std::sync::OnceLock::new();
        COLORS.get_or_init(|| {
            // Badwolf palette
            let plain = ThemeColor::from_hex("#f8f6f2");         // Plain text
            let coal = ThemeColor::from_hex("#141413");          // Background
            let brightgravel = ThemeColor::from_hex("#d9cec3");  // Comments, muted
            let _lightgravel = ThemeColor::from_hex("#998f84");   // Very muted
            let gravel = ThemeColor::from_hex("#857f78");        // Line numbers
            let _mediumgravel = ThemeColor::from_hex("#666462");  // Even more muted
            let deepgravel = ThemeColor::from_hex("#45413b");    // Status lines
            let _deepergravel = ThemeColor::from_hex("#35322d");  // Slightly lighter bg
            let dalespale = ThemeColor::from_hex("#fade3e");     // Yellow/gold
            let _dirtyblonde = ThemeColor::from_hex("#f4cf86");   // Strings
            let taffy = ThemeColor::from_hex("#ff2c4b");         // Errors, important
            let saltwatertaffy = ThemeColor::from_hex("#8cffba");// Diff add
            let tardis = ThemeColor::from_hex("#0a9dff");        // Blue
            let orange = ThemeColor::from_hex("#ffa724");        // Orange
            let lime = ThemeColor::from_hex("#aeee00");          // Bright green
            let dress = ThemeColor::from_hex("#ff9eb8");         // Pink

            ThemeColors {
                title_fg: dalespale,
                title_bg: deepgravel,
                text: plain,
                dimmed: gravel,
                highlight: dress,
                active: lime,
                border: brightgravel,
                gauge_fg: saltwatertaffy,
                gauge_bg: coal,
                tab_fg: plain,
                tab_selected: tardis,
                volume: orange,
                error: taffy,
                warning: dalespale,
                success: lime,
                background: coal,
            }
        })
    }
}

/// Custom theme that can be configured by the user.
///
/// This theme follows the **Builder Pattern** for construction
/// and allows full customization of all colors.
#[derive(Debug, Clone)]
pub struct CustomTheme {
    name: String,
    colors: ThemeColors,
}

impl CustomTheme {
    /// Create a new custom theme with the given name and colors.
    pub fn new(name: impl Into<String>, colors: ThemeColors) -> Self {
        Self {
            name: name.into(),
            colors,
        }
    }

    /// Create a builder for constructing a custom theme.
    pub fn builder(name: impl Into<String>) -> CustomThemeBuilder {
        CustomThemeBuilder::new(name)
    }

    /// Create a custom theme by modifying an existing theme's colors.
    pub fn from_base<T: Theme>(base: &T, name: impl Into<String>) -> CustomThemeBuilder {
        CustomThemeBuilder {
            name: name.into(),
            colors: base.colors().clone(),
        }
    }
}

impl Theme for CustomTheme {
    fn name(&self) -> &str {
        &self.name
    }

    fn colors(&self) -> &ThemeColors {
        &self.colors
    }
}

/// Builder for constructing custom themes.
///
/// # Design Pattern: Builder
///
/// The builder pattern allows step-by-step construction of themes
/// with sensible defaults.
#[derive(Debug, Clone)]
pub struct CustomThemeBuilder {
    name: String,
    colors: ThemeColors,
}

impl CustomThemeBuilder {
    /// Create a new builder with default colors.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            colors: ThemeColors::default(),
        }
    }

    /// Set the title foreground color.
    pub fn title_fg(mut self, color: ThemeColor) -> Self {
        self.colors.title_fg = color;
        self
    }

    /// Set the title background color.
    pub fn title_bg(mut self, color: ThemeColor) -> Self {
        self.colors.title_bg = color;
        self
    }

    /// Set the text color.
    pub fn text(mut self, color: ThemeColor) -> Self {
        self.colors.text = color;
        self
    }

    /// Set the dimmed text color.
    pub fn dimmed(mut self, color: ThemeColor) -> Self {
        self.colors.dimmed = color;
        self
    }

    /// Set the highlight color.
    pub fn highlight(mut self, color: ThemeColor) -> Self {
        self.colors.highlight = color;
        self
    }

    /// Set the active/playing color.
    pub fn active(mut self, color: ThemeColor) -> Self {
        self.colors.active = color;
        self
    }

    /// Set the border color.
    pub fn border(mut self, color: ThemeColor) -> Self {
        self.colors.border = color;
        self
    }

    /// Set the gauge foreground color.
    pub fn gauge_fg(mut self, color: ThemeColor) -> Self {
        self.colors.gauge_fg = color;
        self
    }

    /// Set the gauge background color.
    pub fn gauge_bg(mut self, color: ThemeColor) -> Self {
        self.colors.gauge_bg = color;
        self
    }

    /// Set the tab foreground color.
    pub fn tab_fg(mut self, color: ThemeColor) -> Self {
        self.colors.tab_fg = color;
        self
    }

    /// Set the tab selected color.
    pub fn tab_selected(mut self, color: ThemeColor) -> Self {
        self.colors.tab_selected = color;
        self
    }

    /// Set the volume indicator color.
    pub fn volume(mut self, color: ThemeColor) -> Self {
        self.colors.volume = color;
        self
    }

    /// Set the error color.
    pub fn error(mut self, color: ThemeColor) -> Self {
        self.colors.error = color;
        self
    }

    /// Set the warning color.
    pub fn warning(mut self, color: ThemeColor) -> Self {
        self.colors.warning = color;
        self
    }

    /// Set the success color.
    pub fn success(mut self, color: ThemeColor) -> Self {
        self.colors.success = color;
        self
    }

    /// Set the background color.
    pub fn background(mut self, color: ThemeColor) -> Self {
        self.colors.background = color;
        self
    }

    /// Build the custom theme.
    pub fn build(self) -> CustomTheme {
        CustomTheme {
            name: self.name,
            colors: self.colors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Color;

    // ========================================================================
    // Default Theme Tests
    // ========================================================================

    #[test]
    fn test_default_theme_name() {
        let theme = DefaultTheme;
        assert_eq!(theme.name(), "default");
    }

    #[test]
    fn test_default_theme_colors() {
        let theme = DefaultTheme;
        let colors = theme.colors();
        assert_eq!(Color::from(colors.title_fg), Color::Yellow);
        assert_eq!(Color::from(colors.error), Color::Red);
    }

    // ========================================================================
    // Gruvbox Theme Tests
    // ========================================================================

    #[test]
    fn test_gruvbox_theme_name() {
        let theme = GruvboxTheme;
        assert_eq!(theme.name(), "gruvbox");
    }

    #[test]
    fn test_gruvbox_theme_colors() {
        let theme = GruvboxTheme;
        let colors = theme.colors();
        // Gruvbox yellow: #fabd2f
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(250, 189, 47));
        // Gruvbox red: #fb4934
        assert_eq!(Color::from(colors.error), Color::Rgb(251, 73, 52));
    }

    // ========================================================================
    // Dracula Theme Tests
    // ========================================================================

    #[test]
    fn test_dracula_theme_name() {
        let theme = DraculaTheme;
        assert_eq!(theme.name(), "dracula");
    }

    #[test]
    fn test_dracula_theme_colors() {
        let theme = DraculaTheme;
        let colors = theme.colors();
        // Dracula purple: #bd93f9
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(189, 147, 249));
        // Dracula red: #ff5555
        assert_eq!(Color::from(colors.error), Color::Rgb(255, 85, 85));
    }

    // ========================================================================
    // Catppuccin Theme Tests
    // ========================================================================

    #[test]
    fn test_catppuccin_theme_name() {
        let theme = CatppuccinTheme;
        assert_eq!(theme.name(), "catppuccin");
    }

    #[test]
    fn test_catppuccin_theme_colors() {
        let theme = CatppuccinTheme;
        let colors = theme.colors();
        // Catppuccin mauve: #cba6f7
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(203, 166, 247));
        // Catppuccin red: #f38ba8
        assert_eq!(Color::from(colors.error), Color::Rgb(243, 139, 168));
    }

    // ========================================================================
    // Badwolf Theme Tests
    // ========================================================================

    #[test]
    fn test_badwolf_theme_name() {
        let theme = BadwolfTheme;
        assert_eq!(theme.name(), "badwolf");
    }

    #[test]
    fn test_badwolf_theme_colors() {
        let theme = BadwolfTheme;
        let colors = theme.colors();
        // Badwolf dalespale: #fade3e
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(250, 222, 62));
        // Badwolf taffy: #ff2c4b
        assert_eq!(Color::from(colors.error), Color::Rgb(255, 44, 75));
    }

    // ========================================================================
    // Custom Theme Tests
    // ========================================================================

    #[test]
    fn test_custom_theme_new() {
        let colors = ThemeColors::default();
        let theme = CustomTheme::new("my-theme", colors);
        assert_eq!(theme.name(), "my-theme");
    }

    #[test]
    fn test_custom_theme_builder() {
        let theme = CustomTheme::builder("test-theme")
            .title_fg(ThemeColor::from_hex("#ff0000"))
            .title_bg(ThemeColor::from_hex("#000000"))
            .text(ThemeColor::from_hex("#ffffff"))
            .build();

        assert_eq!(theme.name(), "test-theme");
        assert_eq!(Color::from(theme.colors().title_fg), Color::Rgb(255, 0, 0));
        assert_eq!(Color::from(theme.colors().title_bg), Color::Rgb(0, 0, 0));
        assert_eq!(Color::from(theme.colors().text), Color::Rgb(255, 255, 255));
    }

    #[test]
    fn test_custom_theme_from_base() {
        let base = GruvboxTheme;
        let theme = CustomTheme::from_base(&base, "gruvbox-modified")
            .error(ThemeColor::from_hex("#ff0000"))
            .build();

        assert_eq!(theme.name(), "gruvbox-modified");
        // Modified error color
        assert_eq!(Color::from(theme.colors().error), Color::Rgb(255, 0, 0));
        // Inherited colors from Gruvbox
        assert_eq!(Color::from(theme.colors().title_fg), Color::from(base.colors().title_fg));
    }

    #[test]
    fn test_custom_theme_builder_all_setters() {
        let theme = CustomTheme::builder("full-custom")
            .title_fg(ThemeColor::rgb(1, 1, 1))
            .title_bg(ThemeColor::rgb(2, 2, 2))
            .text(ThemeColor::rgb(3, 3, 3))
            .dimmed(ThemeColor::rgb(4, 4, 4))
            .highlight(ThemeColor::rgb(5, 5, 5))
            .active(ThemeColor::rgb(6, 6, 6))
            .border(ThemeColor::rgb(7, 7, 7))
            .gauge_fg(ThemeColor::rgb(8, 8, 8))
            .gauge_bg(ThemeColor::rgb(9, 9, 9))
            .tab_fg(ThemeColor::rgb(10, 10, 10))
            .tab_selected(ThemeColor::rgb(11, 11, 11))
            .volume(ThemeColor::rgb(12, 12, 12))
            .error(ThemeColor::rgb(13, 13, 13))
            .warning(ThemeColor::rgb(14, 14, 14))
            .success(ThemeColor::rgb(15, 15, 15))
            .background(ThemeColor::rgb(16, 16, 16))
            .build();

        let colors = theme.colors();
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(1, 1, 1));
        assert_eq!(Color::from(colors.background), Color::Rgb(16, 16, 16));
    }

    // ========================================================================
    // Theme Trait Implementation Tests
    // ========================================================================

    #[test]
    fn test_theme_styles() {
        let theme = GruvboxTheme;

        // Test that style methods return valid styles
        let title_style = theme.title_style();
        let highlight_style = theme.highlight_style();
        let dimmed_style = theme.dimmed_style();
        let gauge_style = theme.gauge_style();
        let active_style = theme.active_style();
        let border_style = theme.border_style();
        let text_style = theme.text_style();
        let tab_style = theme.tab_style();
        let tab_selected_style = theme.tab_selected_style();
        let volume_style = theme.volume_style();
        let error_style = theme.error_style();
        let warning_style = theme.warning_style();
        let success_style = theme.success_style();

        // Basic validation - styles should have foreground colors set
        assert!(title_style.fg.is_some());
        assert!(highlight_style.fg.is_some());
        assert!(dimmed_style.fg.is_some());
        assert!(active_style.fg.is_some());
        assert!(border_style.fg.is_some());
        assert!(text_style.fg.is_some());
        assert!(tab_style.fg.is_some());
        assert!(tab_selected_style.fg.is_some());
        assert!(volume_style.fg.is_some());
        assert!(error_style.fg.is_some());
        assert!(warning_style.fg.is_some());
        assert!(success_style.fg.is_some());
    }

    #[test]
    fn test_all_prebuilt_themes_have_consistent_interface() {
        let themes: Vec<Box<dyn Theme>> = vec![
            Box::new(DefaultTheme),
            Box::new(GruvboxTheme),
            Box::new(DraculaTheme),
            Box::new(CatppuccinTheme),
            Box::new(BadwolfTheme),
        ];

        for theme in themes {
            // All themes should have a name
            assert!(!theme.name().is_empty());

            // All themes should return colors
            let colors = theme.colors();
            assert!(Color::from(colors.text) != Color::Reset || colors.text == ThemeColor::named(super::super::colors::NamedColor::Reset));

            // All style methods should work
            let _ = theme.title_style();
            let _ = theme.highlight_style();
            let _ = theme.dimmed_style();
            let _ = theme.gauge_style();
            let _ = theme.active_style();
            let _ = theme.border_style();
            let _ = theme.text_style();
            let _ = theme.tab_style();
            let _ = theme.tab_selected_style();
            let _ = theme.volume_style();
            let _ = theme.error_style();
            let _ = theme.warning_style();
            let _ = theme.success_style();
        }
    }
}
