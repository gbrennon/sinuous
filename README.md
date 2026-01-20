# Sinuous

[![dependency status](https://deps.rs/repo/github/abusch/sinuous/status.svg)](https://deps.rs/repo/github/abusch/sinuous)
[![CI](https://github.com/abusch/sinuous/actions/workflows/rust.yml/badge.svg)](https://github.com/abusch/sinuous/actions/workflows/rust.yml)

A terminal user interface for controlling Sonos speakers and Linux system audio.

![screenshot](assets/screenshot.png)

## Features

- Control Sonos speakers via local network (UPnP/SSDP)
- Linux system audio control (PulseAudio/ALSA)
- Standalone mode for local audio without Sonos
- Multiple color themes (Gruvbox, Dracula, Catppuccin, Badwolf)
- Custom themes via config file

## Quick Start

```bash
# With Sonos speakers
cargo run

# Standalone (local audio only)
cargo run -- --standalone

# With theme
cargo run -- --theme gruvbox
```

## Documentation

Full documentation available in the [docs/](docs/) directory:

- [User Guide](docs/user-guide.md)
- [Configuration](docs/configuration.md)
- [Themes](docs/themes.md)
- [Architecture](docs/architecture.md)

## Contributing

We welcome contributions! See [docs/contributing.md](docs/contributing.md) for guidelines.

### Development Setup

```bash
git clone https://github.com/abusch/sinuous.git
cd sinuous
cargo build
cargo test
```

### Running Tests

```bash
# All tests (75 tests)
cargo test

# Specific module
cargo test audio::linux
cargo test theme
cargo test config
```

### Project Structure

```
src/
├── main.rs       # Entry point, CLI
├── app.rs        # Application orchestration
├── config.rs     # Configuration loading
├── view.rs       # UI rendering
├── audio/        # Audio control abstraction
│   ├── controller.rs  # AudioController trait
│   └── linux.rs       # Linux implementation
└── theme/        # Theming system
    ├── colors.rs      # Color types
    ├── prebuilt.rs    # Built-in themes
    └── registry.rs    # Theme management
```

### Key Abstractions

The codebase uses trait-based abstractions following Clean Architecture principles:

- `AudioController` - Platform-agnostic audio control
- `Theme` - UI styling abstraction

See [docs/architecture.md](docs/architecture.md) for details.

## License

MIT
