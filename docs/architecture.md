# Architecture

This document describes the technical architecture of Sinuous.

## Overview

Sinuous is a Rust TUI application built with:

- **ratatui** - Terminal UI rendering
- **tokio** - Async runtime
- **crossterm** - Terminal input handling
- **sonor** - Sonos speaker control

## Design Principles

The codebase follows principles from:

1. **Clean Architecture** (Robert C. Martin) - Dependencies point inward; business logic is independent of frameworks
2. **Hexagonal Architecture** (Ports & Adapters) - Core logic communicates through well-defined interfaces
3. **Domain-Driven Design** (Eric Evans) - Value objects, anti-corruption layers, repository patterns

## Module Structure

```
src/
├── main.rs           # Entry point, CLI parsing
├── app.rs            # Application orchestration
├── config.rs         # Configuration loading
├── input.rs          # Input handling
├── sonos.rs          # Sonos speaker control
├── view.rs           # UI rendering
├── audio/
│   ├── mod.rs        # Audio module, factories
│   ├── controller.rs # AudioController trait (Port)
│   └── linux.rs      # Linux implementations (Adapters)
└── theme/
    ├── mod.rs        # Theme module, Theme trait
    ├── colors.rs     # Color value objects
    ├── prebuilt.rs   # Built-in themes
    └── registry.rs   # Theme registry
```

## Key Abstractions

### AudioController Trait

Platform-agnostic audio control interface:

```rust
pub trait AudioController: Send + Sync {
    fn get_volume(&self) -> AudioResult<VolumeInfo>;
    fn set_volume(&self, level: u8) -> AudioResult<()>;
    fn increase_volume(&self, amount: u8) -> AudioResult<u8>;
    fn decrease_volume(&self, amount: u8) -> AudioResult<u8>;
    fn mute(&self) -> AudioResult<()>;
    fn unmute(&self) -> AudioResult<()>;
    fn toggle_mute(&self) -> AudioResult<bool>;
    fn backend_name(&self) -> &str;
}
```

Implementations:
- `LinuxAudioController` - Auto-detects PulseAudio/ALSA
- `PulseAudioController` - Direct PulseAudio access
- `AlsaController` - Direct ALSA access
- `NoopAudioController` - Null object for unsupported platforms

### Theme Trait

Theme abstraction for UI styling:

```rust
pub trait Theme: Send + Sync {
    fn name(&self) -> &str;
    fn colors(&self) -> &ThemeColors;
    fn title_style(&self) -> Style;
    fn highlight_style(&self) -> Style;
    // ... more style methods
}
```

Implementations:
- `DefaultTheme`, `GruvboxTheme`, `DraculaTheme`, `CatppuccinTheme`, `BadwolfTheme`
- `CustomTheme` - User-defined via config file

## Data Flow

```
User Input
    ↓
Crossterm Event
    ↓
view::handle_input() → Action
    ↓
├── Audio Actions → AudioController (local)
└── Sonos Actions → SonosService (via channel)
    ↓
State Update → update_rx channel
    ↓
view::render_ui() with Theme
    ↓
Terminal Display
```

## Async Architecture

The application uses tokio's `select!` macro for concurrent operations:

- Keyboard input events
- Sonos state updates (1-second polling)
- Command processing

Communication between UI and SonosService uses tokio mpsc channels.

## Extension Points

### Adding Audio Backends

1. Implement `AudioController` trait
2. Add detection logic in `audio/mod.rs`
3. Update `create_audio_controller()` factory

### Adding Themes

1. Create struct implementing `Theme` trait
2. Add to `available_themes()` in `theme/mod.rs`
3. Add variant to `ThemeName` enum

### Platform Support

The `AudioController` trait enables cross-platform audio:

```rust
#[cfg(target_os = "linux")]
pub use linux::LinuxAudioController;

#[cfg(target_os = "macos")]
pub use macos::MacAudioController;  // Future
```
