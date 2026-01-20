# Themes

Sinuous includes several built-in themes and supports custom themes via configuration file.

## Built-in Themes

### Default

Standard terminal colors. Works on any terminal without true-color support.

```bash
sinuous --theme default
```

### Gruvbox

Warm, retro color scheme with earthy tones. Based on [morhetz/gruvbox](https://github.com/morhetz/gruvbox).

```bash
sinuous --theme gruvbox
```

### Dracula

Dark theme with purple accents. Based on [draculatheme.com](https://draculatheme.com/).

```bash
sinuous --theme dracula
```

### Catppuccin

Soothing pastel colors (Mocha variant). Based on [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin).

```bash
sinuous --theme catppuccin
```

### Badwolf

High-contrast dark theme. Based on [sjl/badwolf](https://github.com/sjl/badwolf).

```bash
sinuous --theme badwolf
```

## Custom Themes

Create a custom theme in your config file:

1. Create `~/.config/sinuous/config.toml`:

```toml
[theme]
name = "my-theme"

[theme.colors]
title_fg = "#ff79c6"
title_bg = "#282a36"
text = "#f8f8f2"
highlight = "#ff79c6"
active = "#50fa7b"
border = "#bd93f9"
gauge_fg = "#8be9fd"
gauge_bg = "#282a36"
```

2. Run with custom theme:

```bash
sinuous --theme custom
```

## Creating Themes

### Color Format

Colors are specified as 6-digit hex values:

- With hash: `"#ff0000"`
- Without hash: `"ff0000"`

### Partial Themes

You can specify only the colors you want to change. Unspecified colors use the default theme values:

```toml
[theme]
name = "minimal-custom"

[theme.colors]
# Only override a few colors
highlight = "#ff00ff"
active = "#00ff00"
```

### Theme Color Reference

| Color | Used For |
|-------|----------|
| `title_fg` | Application title text |
| `title_bg` | Title bar background |
| `text` | Normal text |
| `dimmed` | Help text, disabled items |
| `highlight` | Selected list items |
| `active` | Playing track, active state |
| `border` | Window borders |
| `gauge_fg` | Progress bar fill |
| `gauge_bg` | Progress bar background |
| `tab_fg` | Tab text |
| `tab_selected` | Active tab |
| `volume` | Volume indicator |
| `error` | Error messages |
| `warning` | Warning messages |
| `success` | Success messages |
| `background` | Main background |
