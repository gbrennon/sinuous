//! Theme Registry
//!
//! Provides a central registry for managing and retrieving themes.
//!
//! # Design Pattern: Registry (PoEAA)
//!
//! The Registry pattern from Patterns of Enterprise Application Architecture
//! provides a well-known object that other objects can use to find common
//! objects and services.
//!
//! # Design Pattern: Service Locator
//!
//! The registry acts as a service locator for themes, allowing the application
//! to request themes by name without knowing their concrete implementations.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use super::{Theme, get_theme};

/// A thread-safe registry for managing themes.
///
/// # Architecture: Service Locator / Registry (PoEAA)
///
/// The ThemeRegistry provides a central point for theme management,
/// allowing themes to be registered, retrieved, and listed.
///
/// # Thread Safety
///
/// The registry uses `RwLock` for interior mutability, allowing
/// concurrent reads with exclusive writes.
pub struct ThemeRegistry {
    themes: RwLock<HashMap<String, Arc<dyn Theme>>>,
    current: RwLock<String>,
}

impl std::fmt::Debug for ThemeRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeRegistry")
            .field("themes", &"<themes>")
            .field("current", &self.current)
            .finish()
    }
}

impl ThemeRegistry {
    /// Create a new registry with all prebuilt themes registered.
    pub fn new() -> Self {
        let mut themes: HashMap<String, Arc<dyn Theme>> = HashMap::new();

        // Register all prebuilt themes
        for name in super::available_themes() {
            let theme = get_theme(name);
            themes.insert(theme.name().to_string(), Arc::from(theme));
        }

        Self {
            themes: RwLock::new(themes),
            current: RwLock::new("default".to_string()),
        }
    }

    /// Create an empty registry without prebuilt themes.
    pub fn empty() -> Self {
        Self {
            themes: RwLock::new(HashMap::new()),
            current: RwLock::new("default".to_string()),
        }
    }

    /// Register a custom theme.
    ///
    /// # Arguments
    ///
    /// * `theme` - The theme to register
    ///
    /// # Returns
    ///
    /// Returns `true` if the theme was newly registered, `false` if it replaced an existing theme.
    pub fn register(&self, theme: impl Theme + 'static) -> bool {
        let name = theme.name().to_string();
        let mut themes = self.themes.write().expect("Lock poisoned");
        let is_new = !themes.contains_key(&name);
        themes.insert(name, Arc::new(theme));
        is_new
    }

    /// Register a boxed theme.
    pub fn register_boxed(&self, theme: Box<dyn Theme>) -> bool {
        let name = theme.name().to_string();
        let mut themes = self.themes.write().expect("Lock poisoned");
        let is_new = !themes.contains_key(&name);
        themes.insert(name, Arc::from(theme));
        is_new
    }

    /// Get a theme by name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the theme to retrieve
    ///
    /// # Returns
    ///
    /// Returns the theme if found, or `None` if not registered.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Theme>> {
        let themes = self.themes.read().expect("Lock poisoned");
        themes.get(name).cloned()
    }

    /// Get the current active theme.
    pub fn current(&self) -> Arc<dyn Theme> {
        let current_name = self.current.read().expect("Lock poisoned").clone();
        self.get(&current_name)
            .unwrap_or_else(|| self.get("default").expect("Default theme must exist"))
    }

    /// Set the current active theme by name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the theme to activate
    ///
    /// # Returns
    ///
    /// Returns `true` if the theme was found and set, `false` otherwise.
    pub fn set_current(&self, name: &str) -> bool {
        let themes = self.themes.read().expect("Lock poisoned");
        if themes.contains_key(name) {
            drop(themes);
            let mut current = self.current.write().expect("Lock poisoned");
            *current = name.to_string();
            true
        } else {
            false
        }
    }

    /// List all registered theme names.
    pub fn list(&self) -> Vec<String> {
        let themes = self.themes.read().expect("Lock poisoned");
        themes.keys().cloned().collect()
    }

    /// Check if a theme is registered.
    pub fn contains(&self, name: &str) -> bool {
        let themes = self.themes.read().expect("Lock poisoned");
        themes.contains_key(name)
    }

    /// Remove a theme from the registry.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the theme to remove
    ///
    /// # Returns
    ///
    /// Returns the removed theme if it existed, or `None` otherwise.
    ///
    /// # Note
    ///
    /// Cannot remove the "default" theme or the currently active theme.
    pub fn remove(&self, name: &str) -> Option<Arc<dyn Theme>> {
        // Prevent removing default theme
        if name == "default" {
            return None;
        }

        // Prevent removing current theme
        {
            let current = self.current.read().expect("Lock poisoned");
            if *current == name {
                return None;
            }
        }

        let mut themes = self.themes.write().expect("Lock poisoned");
        themes.remove(name)
    }

    /// Get the number of registered themes.
    pub fn len(&self) -> usize {
        let themes = self.themes.read().expect("Lock poisoned");
        themes.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for ThemeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// Global theme registry instance
static GLOBAL_REGISTRY: std::sync::OnceLock<ThemeRegistry> = std::sync::OnceLock::new();

/// Get the global theme registry.
pub fn global_registry() -> &'static ThemeRegistry {
    GLOBAL_REGISTRY.get_or_init(ThemeRegistry::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::prebuilt::CustomTheme;
    use crate::theme::ThemeColors;

    #[test]
    fn test_registry_new_contains_prebuilt_themes() {
        let registry = ThemeRegistry::new();

        assert!(registry.contains("default"));
        assert!(registry.contains("gruvbox"));
        assert!(registry.contains("dracula"));
        assert!(registry.contains("catppuccin"));
        assert!(registry.contains("badwolf"));
    }

    #[test]
    fn test_registry_empty() {
        let registry = ThemeRegistry::empty();
        assert!(registry.is_empty());
        assert!(!registry.contains("default"));
    }

    #[test]
    fn test_registry_register() {
        let registry = ThemeRegistry::empty();

        let colors = ThemeColors::default();
        let theme = CustomTheme::new("test-theme", colors);

        assert!(registry.register(theme));
        assert!(registry.contains("test-theme"));
    }

    #[test]
    fn test_registry_register_replaces_existing() {
        let registry = ThemeRegistry::new();

        // Register a theme with the same name as an existing one
        let colors = ThemeColors::default();
        let theme = CustomTheme::new("gruvbox", colors);

        // Should return false because it's replacing
        assert!(!registry.register(theme));
        assert!(registry.contains("gruvbox"));
    }

    #[test]
    fn test_registry_get() {
        let registry = ThemeRegistry::new();

        let theme = registry.get("gruvbox");
        assert!(theme.is_some());
        assert_eq!(theme.unwrap().name(), "gruvbox");

        let theme = registry.get("nonexistent");
        assert!(theme.is_none());
    }

    #[test]
    fn test_registry_current() {
        let registry = ThemeRegistry::new();

        // Default current theme is "default"
        let current = registry.current();
        assert_eq!(current.name(), "default");
    }

    #[test]
    fn test_registry_set_current() {
        let registry = ThemeRegistry::new();

        assert!(registry.set_current("gruvbox"));
        assert_eq!(registry.current().name(), "gruvbox");

        // Try to set a nonexistent theme
        assert!(!registry.set_current("nonexistent"));
        assert_eq!(registry.current().name(), "gruvbox"); // Unchanged
    }

    #[test]
    fn test_registry_list() {
        let registry = ThemeRegistry::new();
        let themes = registry.list();

        assert!(themes.contains(&"default".to_string()));
        assert!(themes.contains(&"gruvbox".to_string()));
        assert!(themes.contains(&"dracula".to_string()));
    }

    #[test]
    fn test_registry_remove() {
        let registry = ThemeRegistry::new();

        // Can remove a non-current theme
        let removed = registry.remove("gruvbox");
        assert!(removed.is_some());
        assert!(!registry.contains("gruvbox"));

        // Cannot remove default theme
        let removed = registry.remove("default");
        assert!(removed.is_none());
        assert!(registry.contains("default"));

        // Cannot remove current theme
        registry.set_current("dracula");
        let removed = registry.remove("dracula");
        assert!(removed.is_none());
        assert!(registry.contains("dracula"));
    }

    #[test]
    fn test_registry_len() {
        let registry = ThemeRegistry::new();
        let initial_len = registry.len();

        let colors = ThemeColors::default();
        let theme = CustomTheme::new("new-theme", colors);
        registry.register(theme);

        assert_eq!(registry.len(), initial_len + 1);
    }

    #[test]
    fn test_global_registry() {
        let registry1 = global_registry();
        let registry2 = global_registry();

        // Should be the same instance
        assert!(std::ptr::eq(registry1, registry2));

        // Should contain prebuilt themes
        assert!(registry1.contains("default"));
    }

    #[test]
    fn test_registry_thread_safety() {
        use std::thread;

        let registry = ThemeRegistry::new();
        let registry = Arc::new(registry);

        let handles: Vec<_> = (0..10)
            .map(|i| {
                let reg = Arc::clone(&registry);
                thread::spawn(move || {
                    let colors = ThemeColors::default();
                    let theme = CustomTheme::new(format!("thread-theme-{}", i), colors);
                    reg.register(theme);
                    reg.list()
                })
            })
            .collect();

        for handle in handles {
            let _ = handle.join();
        }

        // All thread themes should be registered
        for i in 0..10 {
            assert!(registry.contains(&format!("thread-theme-{}", i)));
        }
    }
}
