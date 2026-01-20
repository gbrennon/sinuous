# Contributing Guide

Thank you for your interest in contributing to Sinuous!

## Getting Started

### Prerequisites

- Rust 1.75+ (install via [rustup](https://rustup.rs))
- Git
- Linux with PulseAudio or ALSA (for audio control testing)

### Setup

```bash
# Clone the repository
git clone https://github.com/abusch/sinuous.git
cd sinuous

# Build
cargo build

# Run tests
cargo test

# Run with debug logging
RUST_LOG="sinuous=debug" cargo run
```

## Development Workflow

### Running Tests

```bash
# All tests
cargo test

# Specific module
cargo test audio::linux
cargo test theme::prebuilt
cargo test config

# With output
cargo test -- --nocapture
```

### Code Style

```bash
# Format code
cargo fmt

# Lint
cargo clippy
```

### Building for Release

```bash
cargo build --release
```

## Project Structure

```
src/
├── main.rs       # Entry point
├── app.rs        # Application logic
├── config.rs     # Configuration
├── audio/        # Audio control (trait + implementations)
├── theme/        # Theming system
└── view.rs       # UI rendering
```

## Contribution Areas

### Good First Issues

- Add new color themes
- Improve error messages
- Add more tests
- Documentation improvements

### Intermediate

- Add new audio backend (macOS, Windows)
- Implement new Sonos features
- Performance improvements

### Advanced

- Architecture improvements
- New platform support
- Major features

## Adding Features

### Adding a Theme

1. Edit `src/theme/prebuilt.rs`:

```rust
pub struct MyTheme;

impl Theme for MyTheme {
    fn name(&self) -> &str { "mytheme" }

    fn colors(&self) -> &ThemeColors {
        static COLORS: OnceLock<ThemeColors> = OnceLock::new();
        COLORS.get_or_init(|| ThemeColors {
            // Define your colors
        })
    }
}
```

2. Export in `src/theme/mod.rs`
3. Add to `ThemeName` enum and `get_theme()` function
4. Add tests

### Adding an Audio Backend

1. Create `src/audio/<platform>.rs`
2. Implement `AudioController` trait
3. Add to `create_audio_controller()` factory
4. Add conditional compilation

### Testing Guidelines

- Write unit tests for new functionality
- Use descriptive test names
- Test edge cases
- Keep tests fast

Example:

```rust
#[test]
fn test_volume_clamping_at_max() {
    let controller = TestController::new(95);
    let result = controller.increase_volume(10);
    assert_eq!(result.unwrap(), 100);
}
```

## Pull Request Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes
4. Run tests: `cargo test`
5. Run clippy: `cargo clippy`
6. Format code: `cargo fmt`
7. Commit with clear message
8. Push and create PR

### Commit Messages

Use clear, descriptive commit messages:

```
Add Catppuccin theme support

- Implement CatppuccinTheme struct
- Add to available themes
- Add tests for color values
```

## Questions?

- Open an issue for bugs or feature requests
- Check existing issues before creating new ones
- Be respectful and constructive

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
