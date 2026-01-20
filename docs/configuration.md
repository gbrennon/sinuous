# Configuration

Sinuous can be configured via a TOML file located at:

- `$XDG_CONFIG_HOME/sinuous/config.toml`
- `~/.config/sinuous/config.toml` (fallback)

## Example Configuration

```toml
# Custom theme configuration
[theme]
name = "my-custom-theme"

[theme.colors]
# All colors are optional. Omitted colors use defaults.
# Colors are hex values (e.g., "#ff0000" or "ff0000")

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
```

## Using Custom Theme

To use your custom theme:

```bash
sinuous --theme custom
```

## Color Reference

All colors in the theme configuration:

| Property | Description |
|----------|-------------|
| `title_fg` | Title bar text color |
| `title_bg` | Title bar background |
| `text` | Main text color |
| `dimmed` | Muted/secondary text |
| `highlight` | Selected item highlight |
| `active` | Active/playing indicator |
| `border` | Border color |
| `gauge_fg` | Progress bar foreground |
| `gauge_bg` | Progress bar background |
| `tab_fg` | Tab text color |
| `tab_selected` | Selected tab color |
| `volume` | Volume indicator |
| `error` | Error messages |
| `warning` | Warning messages |
| `success` | Success messages |
| `background` | Main background |
