//! Configuration Module
//!
//! Handles loading and parsing configuration files for Sinuous,
//! including custom theme definitions.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_derive::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use crate::theme::{CustomTheme, ThemeColor, ThemeColors};

/// Application configuration loaded from file.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Custom theme configuration
    #[serde(default)]
    pub theme: Option<CustomThemeConfig>,
}

/// Custom theme configuration that can be loaded from a TOML file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomThemeConfig {
    /// Name of the custom theme
    #[serde(default = "default_theme_name")]
    pub name: String,

    /// Colors for the theme
    #[serde(default)]
    pub colors: ThemeColorsConfig,
}

fn default_theme_name() -> String {
    "custom".to_string()
}

/// Color configuration that can be partially specified.
/// Missing colors will use defaults.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThemeColorsConfig {
    /// Title bar foreground (hex color like "#ff0000")
    pub title_fg: Option<String>,
    /// Title bar background
    pub title_bg: Option<String>,
    /// Main text color
    pub text: Option<String>,
    /// Dimmed/muted text color
    pub dimmed: Option<String>,
    /// Highlight color for selected items
    pub highlight: Option<String>,
    /// Active/playing indicator color
    pub active: Option<String>,
    /// Border color
    pub border: Option<String>,
    /// Progress bar foreground
    pub gauge_fg: Option<String>,
    /// Progress bar background
    pub gauge_bg: Option<String>,
    /// Tab foreground color
    pub tab_fg: Option<String>,
    /// Selected tab color
    pub tab_selected: Option<String>,
    /// Volume indicator color
    pub volume: Option<String>,
    /// Error message color
    pub error: Option<String>,
    /// Warning message color
    pub warning: Option<String>,
    /// Success message color
    pub success: Option<String>,
    /// Background color
    pub background: Option<String>,
}

impl Config {
    /// Load configuration from the default config file location.
    ///
    /// Config file locations (in order of priority):
    /// 1. `$XDG_CONFIG_HOME/sinuous/config.toml`
    /// 2. `~/.config/sinuous/config.toml`
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path();

        if let Some(path) = config_path {
            if path.exists() {
                info!("Loading config from {:?}", path);
                return Self::load_from_path(&path);
            }
        }

        debug!("No config file found, using defaults");
        Ok(Self::default())
    }

    /// Load configuration from a specific path.
    pub fn load_from_path(path: &PathBuf) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {:?}", path))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {:?}", path))?;

        debug!("Loaded config: {:?}", config);
        Ok(config)
    }

    /// Get the default config file path.
    pub fn config_path() -> Option<PathBuf> {
        // Try XDG_CONFIG_HOME first
        if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
            let path = PathBuf::from(xdg_config).join("sinuous").join("config.toml");
            return Some(path);
        }

        // Fall back to ~/.config
        if let Ok(home) = std::env::var("HOME") {
            let path = PathBuf::from(home)
                .join(".config")
                .join("sinuous")
                .join("config.toml");
            return Some(path);
        }

        None
    }

    /// Get the custom theme if configured.
    pub fn custom_theme(&self) -> Option<CustomTheme> {
        self.theme.as_ref().map(|config| config.to_theme())
    }
}

impl CustomThemeConfig {
    /// Convert the config to a CustomTheme.
    pub fn to_theme(&self) -> CustomTheme {
        let colors = self.colors.to_theme_colors();
        CustomTheme::new(&self.name, colors)
    }
}

impl ThemeColorsConfig {
    /// Convert the config to ThemeColors, using defaults for missing values.
    pub fn to_theme_colors(&self) -> ThemeColors {
        let defaults = ThemeColors::default();

        ThemeColors {
            title_fg: self.parse_color(&self.title_fg).unwrap_or(defaults.title_fg),
            title_bg: self.parse_color(&self.title_bg).unwrap_or(defaults.title_bg),
            text: self.parse_color(&self.text).unwrap_or(defaults.text),
            dimmed: self.parse_color(&self.dimmed).unwrap_or(defaults.dimmed),
            highlight: self.parse_color(&self.highlight).unwrap_or(defaults.highlight),
            active: self.parse_color(&self.active).unwrap_or(defaults.active),
            border: self.parse_color(&self.border).unwrap_or(defaults.border),
            gauge_fg: self.parse_color(&self.gauge_fg).unwrap_or(defaults.gauge_fg),
            gauge_bg: self.parse_color(&self.gauge_bg).unwrap_or(defaults.gauge_bg),
            tab_fg: self.parse_color(&self.tab_fg).unwrap_or(defaults.tab_fg),
            tab_selected: self.parse_color(&self.tab_selected).unwrap_or(defaults.tab_selected),
            volume: self.parse_color(&self.volume).unwrap_or(defaults.volume),
            error: self.parse_color(&self.error).unwrap_or(defaults.error),
            warning: self.parse_color(&self.warning).unwrap_or(defaults.warning),
            success: self.parse_color(&self.success).unwrap_or(defaults.success),
            background: self.parse_color(&self.background).unwrap_or(defaults.background),
        }
    }

    fn parse_color(&self, color: &Option<String>) -> Option<ThemeColor> {
        color.as_ref().and_then(|c| {
            ThemeColor::try_from_hex(c).or_else(|| {
                warn!("Invalid color '{}', using default", c);
                None
            })
        })
    }
}

/// Generate an example config file content.
pub fn example_config() -> &'static str {
    r##"# Sinuous Configuration File
# Place this file at ~/.config/sinuous/config.toml

# Custom theme configuration
[theme]
name = "my-custom-theme"

[theme.colors]
# All colors are optional. Omitted colors use the default theme values.
# Colors must be specified as hex values (e.g., "#ff0000" or "ff0000")

# Title bar
title_fg = "#f9e2af"
title_bg = "#313244"

# Text colors
text = "#cdd6f4"
dimmed = "#6c7086"

# Interactive elements
highlight = "#f5c2e7"
active = "#a6e3a1"

# UI elements
border = "#b4befe"
gauge_fg = "#94e2d5"
gauge_bg = "#1e1e2e"

# Tabs
tab_fg = "#cdd6f4"
tab_selected = "#89b4fa"

# Volume indicator
volume = "#fab387"

# Status colors
error = "#f38ba8"
warning = "#f9e2af"
success = "#a6e3a1"

# Background
background = "#1e1e2e"
"##
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.theme.is_none());
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
[theme]
name = "test"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(config.theme.is_some());
        assert_eq!(config.theme.as_ref().unwrap().name, "test");
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r##"
[theme]
name = "my-theme"

[theme.colors]
title_fg = "#ff0000"
title_bg = "#000000"
text = "#ffffff"
dimmed = "#808080"
highlight = "#00ff00"
active = "#0000ff"
border = "#ffffff"
gauge_fg = "#00ffff"
gauge_bg = "#000000"
tab_fg = "#ffffff"
tab_selected = "#ffff00"
volume = "#ff8800"
error = "#ff0000"
warning = "#ffff00"
success = "#00ff00"
background = "#1a1a1a"
"##;
        let config: Config = toml::from_str(toml).unwrap();
        let theme_config = config.theme.unwrap();
        assert_eq!(theme_config.name, "my-theme");

        let colors = theme_config.colors;
        assert_eq!(colors.title_fg.as_deref(), Some("#ff0000"));
        assert_eq!(colors.error.as_deref(), Some("#ff0000"));
    }

    #[test]
    fn test_parse_partial_colors() {
        let toml = r##"
[theme]
name = "partial"

[theme.colors]
title_fg = "#ff0000"
"##;
        let config: Config = toml::from_str(toml).unwrap();
        let theme_config = config.theme.unwrap();
        let colors = theme_config.colors;

        assert_eq!(colors.title_fg.as_deref(), Some("#ff0000"));
        assert!(colors.title_bg.is_none()); // Should be None, defaults applied in to_theme_colors
    }

    #[test]
    fn test_to_theme_colors_with_defaults() {
        let colors_config = ThemeColorsConfig {
            title_fg: Some("ff0000".to_string()),
            ..Default::default()
        };

        let colors = colors_config.to_theme_colors();

        // Custom color should be applied
        use ratatui::style::Color;
        assert_eq!(Color::from(colors.title_fg), Color::Rgb(255, 0, 0));

        // Default colors should be used for unspecified
        let defaults = ThemeColors::default();
        assert_eq!(colors.error, defaults.error);
    }

    #[test]
    fn test_custom_theme_config_to_theme() {
        let config = CustomThemeConfig {
            name: "test-theme".to_string(),
            colors: ThemeColorsConfig {
                title_fg: Some("abcdef".to_string()),
                ..Default::default()
            },
        };

        let theme = config.to_theme();
        assert_eq!(theme.name(), "test-theme");
    }

    #[test]
    fn test_load_from_file() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r##"
[theme]
name = "file-theme"

[theme.colors]
title_fg = "#123456"
"##).unwrap();

        let path = file.path().to_path_buf();
        let config = Config::load_from_path(&path).unwrap();

        assert!(config.theme.is_some());
        assert_eq!(config.theme.as_ref().unwrap().name, "file-theme");
    }

    #[test]
    fn test_invalid_color_uses_default() {
        let colors_config = ThemeColorsConfig {
            title_fg: Some("not-a-color".to_string()),
            ..Default::default()
        };

        let colors = colors_config.to_theme_colors();
        let defaults = ThemeColors::default();

        // Invalid color should fall back to default
        assert_eq!(colors.title_fg, defaults.title_fg);
    }

    #[test]
    fn test_example_config_is_valid() {
        let example = example_config();
        let result: Result<Config, _> = toml::from_str(&example);
        assert!(result.is_ok(), "Example config should be valid TOML");
    }

    #[test]
    fn test_config_custom_theme() {
        let config = Config {
            theme: Some(CustomThemeConfig {
                name: "my-theme".to_string(),
                colors: ThemeColorsConfig::default(),
            }),
        };

        let custom_theme = config.custom_theme();
        assert!(custom_theme.is_some());
        assert_eq!(custom_theme.unwrap().name(), "my-theme");
    }

    #[test]
    fn test_hex_color_parsing_variants() {
        // With hash
        let config = ThemeColorsConfig {
            title_fg: Some("#ff0000".to_string()),
            ..Default::default()
        };
        let color = config.parse_color(&config.title_fg);
        assert!(color.is_some());

        // Without hash
        let config = ThemeColorsConfig {
            title_fg: Some("00ff00".to_string()),
            ..Default::default()
        };
        let color = config.parse_color(&config.title_fg);
        assert!(color.is_some());
    }
}
