//! Audio Control Module
//!
//! This module provides a platform-agnostic interface for controlling system audio.
//!
//! # Architecture
//!
//! The module follows the **Port & Adapter** (Hexagonal Architecture) pattern from
//! Clean Architecture, where:
//! - The `AudioController` trait defines the **Port** (interface)
//! - Platform-specific implementations (Linux, macOS, Windows) are **Adapters**
//!
//! This design also aligns with the **Dependency Inversion Principle** (DIP) from SOLID,
//! where high-level modules depend on abstractions rather than concrete implementations.
//!
//! # Design Patterns Used
//!
//! - **Strategy Pattern**: Different audio backends can be swapped at runtime
//! - **Factory Pattern**: `create_audio_controller()` creates the appropriate implementation
//! - **Null Object Pattern**: `NoopAudioController` for unsupported platforms

mod controller;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "windows")]
mod windows;

pub use controller::{AudioController, AudioError, AudioResult, VolumeInfo};

#[cfg(target_os = "linux")]
pub use linux::{AlsaController, LinuxAudioController, PulseAudioController};

/// Factory function to create the appropriate audio controller for the current platform.
///
/// This implements the **Factory Pattern** and **Abstract Factory Pattern** concepts,
/// providing a single entry point that returns the correct implementation based on
/// the target OS.
///
/// # Returns
///
/// Returns a boxed `AudioController` trait object appropriate for the current platform.
///
/// # Example
///
/// ```no_run
/// use sinuous::audio::create_audio_controller;
///
/// let controller = create_audio_controller();
/// if let Ok(ctrl) = controller {
///     let _ = ctrl.increase_volume(5);
/// }
/// ```
pub fn create_audio_controller() -> AudioResult<Box<dyn AudioController>> {
    #[cfg(target_os = "linux")]
    {
        LinuxAudioController::new().map(|c| Box::new(c) as Box<dyn AudioController>)
    }

    #[cfg(target_os = "macos")]
    {
        // Placeholder for macOS implementation
        Err(AudioError::UnsupportedPlatform("macOS support not yet implemented".into()))
    }

    #[cfg(target_os = "windows")]
    {
        // Placeholder for Windows implementation
        Err(AudioError::UnsupportedPlatform("Windows support not yet implemented".into()))
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err(AudioError::UnsupportedPlatform("Unknown platform".into()))
    }
}

/// Creates a no-op audio controller that does nothing.
/// Useful for testing or when audio control is not available.
pub fn create_noop_controller() -> Box<dyn AudioController> {
    Box::new(NoopAudioController)
}

/// A no-op audio controller that implements the Null Object Pattern.
/// All operations succeed but do nothing.
#[derive(Debug, Clone, Copy)]
pub struct NoopAudioController;

impl AudioController for NoopAudioController {
    fn get_volume(&self) -> AudioResult<VolumeInfo> {
        Ok(VolumeInfo {
            level: 50,
            is_muted: false,
        })
    }

    fn set_volume(&self, _level: u8) -> AudioResult<()> {
        Ok(())
    }

    fn increase_volume(&self, _amount: u8) -> AudioResult<u8> {
        Ok(50)
    }

    fn decrease_volume(&self, _amount: u8) -> AudioResult<u8> {
        Ok(50)
    }

    fn mute(&self) -> AudioResult<()> {
        Ok(())
    }

    fn unmute(&self) -> AudioResult<()> {
        Ok(())
    }

    fn toggle_mute(&self) -> AudioResult<bool> {
        Ok(false)
    }

    fn backend_name(&self) -> &str {
        "noop"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_noop_controller_get_volume() {
        let ctrl = NoopAudioController;
        let info = ctrl.get_volume().unwrap();
        assert_eq!(info.level, 50);
        assert!(!info.is_muted);
    }

    #[test]
    fn test_noop_controller_set_volume() {
        let ctrl = NoopAudioController;
        assert!(ctrl.set_volume(75).is_ok());
    }

    #[test]
    fn test_noop_controller_increase_volume() {
        let ctrl = NoopAudioController;
        assert_eq!(ctrl.increase_volume(5).unwrap(), 50);
    }

    #[test]
    fn test_noop_controller_decrease_volume() {
        let ctrl = NoopAudioController;
        assert_eq!(ctrl.decrease_volume(5).unwrap(), 50);
    }

    #[test]
    fn test_noop_controller_mute_operations() {
        let ctrl = NoopAudioController;
        assert!(ctrl.mute().is_ok());
        assert!(ctrl.unmute().is_ok());
        assert_eq!(ctrl.toggle_mute().unwrap(), false);
    }

    #[test]
    fn test_noop_controller_backend_name() {
        let ctrl = NoopAudioController;
        assert_eq!(ctrl.backend_name(), "noop");
    }

    #[test]
    fn test_create_noop_controller() {
        let ctrl = create_noop_controller();
        assert_eq!(ctrl.backend_name(), "noop");
    }
}
