# User Guide

## Installation

### From Source

```bash
git clone https://github.com/abusch/sinuous.git
cd sinuous
cargo install --path .
```

### Requirements

- Rust 1.75+ (install via [rustup](https://rustup.rs))
- For Linux audio: `pulseaudio-utils` or `alsa-utils`

## Running Modes

### Full Mode (Sonos + System Audio)

```bash
# Auto-discover Sonos speakers
sinuous

# Connect to specific speaker
sinuous --device 192.168.1.100
sinuous --device "Living Room"

# Multiple devices
sinuous --device "192.168.1.100,Kitchen"
```

### Standalone Mode (System Audio Only)

```bash
sinuous --standalone
```

## Key Bindings

### Full Mode

| Key | Action |
|-----|--------|
| `Space` | Play/Pause |
| `n` / `p` | Next/Previous track |
| `[` / `]` | Adjust Sonos volume |
| `{` / `}` | Adjust system volume |
| `Tab` | Next speaker group |
| `Shift+Tab` | Previous speaker group |
| `1` / `2` | Switch Queue/Favorites view |
| `j` / `k` | Navigate favorites |
| `Enter` | Play selected favorite |
| `q` | Quit |

### Standalone Mode

| Key | Action |
|-----|--------|
| `Up` / `]` / `}` | Volume up |
| `Down` / `[` / `{` | Volume down |
| `m` | Toggle mute |
| `0-9` | Set volume (0=0%, 5=50%, etc.) |
| `q` | Quit |

## Themes

Select a theme with `--theme`:

```bash
sinuous --theme gruvbox
sinuous --theme dracula
sinuous --theme catppuccin
sinuous --theme badwolf
sinuous --theme custom  # Uses config file
```

## Debugging

Enable debug logs:

```bash
RUST_LOG="sinuous=debug" sinuous
```

Logs are written to `/tmp/sinuous.log`.
