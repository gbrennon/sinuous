# Sinuous Documentation

Welcome to Sinuous, a terminal user interface for controlling Sonos speakers and Linux system audio.

## Quick Start

```bash
# Install
cargo install --path .

# Run with Sonos
cargo run

# Run standalone (local audio only)
cargo run -- --standalone
```

## Features

- Control Sonos speakers via local network
- Manage playback, volume, and favorites
- Linux system audio control (PulseAudio/ALSA)
- Multiple color themes
- Custom theme support via config file

## Navigation

- [User Guide](user-guide.md) - How to use Sinuous
- [Configuration](configuration.md) - Configuration options
- [Themes](themes.md) - Available themes and customization
- [Architecture](architecture.md) - Technical design
- [Contributing](contributing.md) - How to contribute
