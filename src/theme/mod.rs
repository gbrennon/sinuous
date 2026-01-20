//! Theme System Module
//!
//! This module provides a flexible theming system for the TUI application.
//!
//! # Architecture
//!
//! The theme system follows several architectural principles:
//!
//! ## Clean Architecture
//! The `Theme` trait defines the **domain interface** for theming,
//! independent of any specific UI framework. Concrete implementations
//! bridge to ratatui's color system.
//!
//! ## Domain-Driven Design (DDD)
//! The theme system treats colors and styles as **Value Objects** -
//! immutable, identity-less objects defined by their attributes.
//! `ThemeColors` and individual color definitions are examples of this.
//!
//! ## Patterns of Enterprise Application Architecture (PoEAA)
//! - **Registry Pattern**: `ThemeRegistry` provides a central lookup for themes
//! - **Plugin Pattern**: Themes can be added dynamically
//!
//! # Design Patterns
//!
//! - **Strategy Pattern**: Different themes are interchangeable strategies for coloring
//! - **Builder Pattern**: `CustomTheme::builder()` for constructing custom themes
//! - **Factory Pattern**: `create_theme()` and `ThemeRegistry` for theme creation
//! - **Null Object Pattern**: `DefaultTheme` as fallback
//! - **Value Object Pattern**: `ThemeColors`, `ColorPalette` as immutable value types

mod colors;
mod prebuilt;
mod registry;

pub use colors::{ColorPalette, ThemeColor, ThemeColors};
pub use prebuilt::{BadwolfTheme, CatppuccinTheme, CustomTheme, DefaultTheme, DraculaTheme, GruvboxTheme};
pub use registry::ThemeRegistry;

use ratatui::style::Style;
use serde_derive::{Deserialize, Serialize};

/// Theme trait defining the interface for all themes.
///
/// This trait follows the **Interface Segregation Principle** (ISP) from SOLID,
/// providing a focused interface for theme-related operations.
///
/// # Design Pattern: Strategy
///
/// Themes are strategies for applying colors and styles to the UI.
/// Different themes can be swapped at runtime without changing the UI code.
///
/// # Example
///
/// ```
/// use sinuous::theme::{Theme, GruvboxTheme};
///
/// let theme = GruvboxTheme;
/// let colors = theme.colors();
/// let title_style = theme.title_style();
/// ```
pub trait Theme: Send + Sync {
    /// Get the name of the theme
    fn name(&self) -> &str;

    /// Get the complete color palette for this theme
    fn colors(&self) -> &ThemeColors;

    /// Get the style for the title bar
    fn title_style(&self) -> Style {
        Style::default()
            .fg(self.colors().title_fg.into())
            .bg(self.colors().title_bg.into())
    }

    /// Get the style for highlighted/selected items
    fn highlight_style(&self) -> Style {
        Style::default().fg(self.colors().highlight.into())
    }

    /// Get the style for secondary/dimmed text
    fn dimmed_style(&self) -> Style {
        Style::default().fg(self.colors().dimmed.into())
    }

    /// Get the style for the progress bar/gauge
    fn gauge_style(&self) -> Style {
        Style::default()
            .fg(self.colors().gauge_fg.into())
            .bg(self.colors().gauge_bg.into())
    }

    /// Get the style for active/playing items
    fn active_style(&self) -> Style {
        Style::default().fg(self.colors().active.into())
    }

    /// Get the style for borders
    fn border_style(&self) -> Style {
        Style::default().fg(self.colors().border.into())
    }

    /// Get the style for normal text
    fn text_style(&self) -> Style {
        Style::default().fg(self.colors().text.into())
    }

    /// Get the style for tabs
    fn tab_style(&self) -> Style {
        Style::default().fg(self.colors().tab_fg.into())
    }

    /// Get the style for selected tabs
    fn tab_selected_style(&self) -> Style {
        Style::default().fg(self.colors().tab_selected.into())
    }

    /// Get the style for volume indicator
    fn volume_style(&self) -> Style {
        Style::default().fg(self.colors().volume.into())
    }

    /// Get the style for error messages
    fn error_style(&self) -> Style {
        Style::default().fg(self.colors().error.into())
    }

    /// Get the style for warning messages
    fn warning_style(&self) -> Style {
        Style::default().fg(self.colors().warning.into())
    }

    /// Get the style for success messages
    fn success_style(&self) -> Style {
        Style::default().fg(self.colors().success.into())
    }
}

/// Available prebuilt themes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    Default,
    Gruvbox,
    Dracula,
    Catppuccin,
    Badwolf,
    Custom,
}

impl std::fmt::Display for ThemeName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeName::Default => write!(f, "default"),
            ThemeName::Gruvbox => write!(f, "gruvbox"),
            ThemeName::Dracula => write!(f, "dracula"),
            ThemeName::Catppuccin => write!(f, "catppuccin"),
            ThemeName::Badwolf => write!(f, "badwolf"),
            ThemeName::Custom => write!(f, "custom"),
        }
    }
}

impl std::str::FromStr for ThemeName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "default" => Ok(ThemeName::Default),
            "gruvbox" => Ok(ThemeName::Gruvbox),
            "dracula" => Ok(ThemeName::Dracula),
            "catppuccin" => Ok(ThemeName::Catppuccin),
            "badwolf" => Ok(ThemeName::Badwolf),
            "custom" => Ok(ThemeName::Custom),
            _ => Err(format!("Unknown theme: {}", s)),
        }
    }
}

/// Get a theme by name.
///
/// # Arguments
///
/// * `name` - The name of the theme to retrieve
///
/// # Returns
///
/// Returns a boxed theme trait object.
pub fn get_theme(name: ThemeName) -> Box<dyn Theme> {
    match name {
        ThemeName::Default => Box::new(DefaultTheme),
        ThemeName::Gruvbox => Box::new(GruvboxTheme),
        ThemeName::Dracula => Box::new(DraculaTheme),
        ThemeName::Catppuccin => Box::new(CatppuccinTheme),
        ThemeName::Badwolf => Box::new(BadwolfTheme),
        ThemeName::Custom => Box::new(DefaultTheme), // Fallback, should use CustomTheme::from_config
    }
}

/// List all available theme names.
pub fn available_themes() -> Vec<ThemeName> {
    vec![
        ThemeName::Default,
        ThemeName::Gruvbox,
        ThemeName::Dracula,
        ThemeName::Catppuccin,
        ThemeName::Badwolf,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_name_display() {
        assert_eq!(ThemeName::Default.to_string(), "default");
        assert_eq!(ThemeName::Gruvbox.to_string(), "gruvbox");
        assert_eq!(ThemeName::Dracula.to_string(), "dracula");
        assert_eq!(ThemeName::Catppuccin.to_string(), "catppuccin");
        assert_eq!(ThemeName::Badwolf.to_string(), "badwolf");
        assert_eq!(ThemeName::Custom.to_string(), "custom");
    }

    #[test]
    fn test_theme_name_from_str() {
        assert_eq!("default".parse::<ThemeName>().unwrap(), ThemeName::Default);
        assert_eq!("gruvbox".parse::<ThemeName>().unwrap(), ThemeName::Gruvbox);
        assert_eq!("DRACULA".parse::<ThemeName>().unwrap(), ThemeName::Dracula);
        assert_eq!("Catppuccin".parse::<ThemeName>().unwrap(), ThemeName::Catppuccin);
        assert!("unknown".parse::<ThemeName>().is_err());
    }

    #[test]
    fn test_get_theme() {
        let theme = get_theme(ThemeName::Default);
        assert_eq!(theme.name(), "default");

        let theme = get_theme(ThemeName::Gruvbox);
        assert_eq!(theme.name(), "gruvbox");
    }

    #[test]
    fn test_available_themes() {
        let themes = available_themes();
        assert!(themes.contains(&ThemeName::Default));
        assert!(themes.contains(&ThemeName::Gruvbox));
        assert!(themes.contains(&ThemeName::Dracula));
        assert!(themes.contains(&ThemeName::Catppuccin));
        assert!(themes.contains(&ThemeName::Badwolf));
        assert!(!themes.contains(&ThemeName::Custom)); // Custom not in available list
    }
}
