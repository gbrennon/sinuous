//! Audio Controller Trait Definition
//!
//! This module defines the core abstraction for audio control across platforms.
//!
//! # Design Principles
//!
//! ## Clean Architecture (Robert C. Martin)
//! The `AudioController` trait represents an **Interface** at the boundary between
//! the application core and infrastructure. It follows the Dependency Rule where
//! source code dependencies point inward toward higher-level policies.
//!
//! ## Domain-Driven Design (Eric Evans - "The Red Book")
//! The trait can be seen as a **Repository**-like pattern for audio state,
//! providing an abstraction over the underlying infrastructure (OS audio APIs).
//!
//! ## SOLID Principles
//! - **S**ingle Responsibility: Only handles volume control
//! - **O**pen/Closed: Open for extension (new backends), closed for modification
//! - **L**iskov Substitution: All implementations are interchangeable
//! - **I**nterface Segregation: Small, focused interface
//! - **D**ependency Inversion: High-level code depends on this abstraction

use std::fmt;

/// Result type for audio operations
pub type AudioResult<T> = Result<T, AudioError>;

/// Errors that can occur during audio operations
#[derive(Debug, Clone)]
pub enum AudioError {
    /// The audio backend is not available
    BackendNotAvailable(String),
    /// Failed to execute a command
    CommandFailed(String),
    /// Failed to parse output from a command
    ParseError(String),
    /// The platform is not supported
    UnsupportedPlatform(String),
    /// Volume value is out of range
    VolumeOutOfRange(u8),
    /// Generic error
    Other(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::BackendNotAvailable(msg) => write!(f, "Audio backend not available: {}", msg),
            AudioError::CommandFailed(msg) => write!(f, "Command failed: {}", msg),
            AudioError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            AudioError::VolumeOutOfRange(vol) => write!(f, "Volume out of range: {}", vol),
            AudioError::UnsupportedPlatform(msg) => write!(f, "Unsupported platform: {}", msg),
            AudioError::Other(msg) => write!(f, "Audio error: {}", msg),
        }
    }
}

impl std::error::Error for AudioError {}

/// Information about the current volume state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeInfo {
    /// Current volume level (0-100)
    pub level: u8,
    /// Whether the audio is muted
    pub is_muted: bool,
}

impl Default for VolumeInfo {
    fn default() -> Self {
        Self {
            level: 50,
            is_muted: false,
        }
    }
}

/// Platform-agnostic audio controller interface.
///
/// This trait defines the contract for controlling system audio volume.
/// Implementations exist for different platforms (Linux, macOS, Windows)
/// and audio backends (PulseAudio, ALSA, CoreAudio, etc.).
///
/// # Architecture Pattern: Port (Hexagonal Architecture)
///
/// This trait represents a **Port** in the Hexagonal Architecture pattern.
/// It defines how the application core interacts with the outside world
/// (in this case, the operating system's audio subsystem).
///
/// # Design Pattern: Strategy
///
/// Different implementations of this trait can be swapped at runtime,
/// following the Strategy pattern. This allows:
/// - Testing with mock implementations
/// - Supporting multiple audio backends
/// - Graceful fallback when preferred backends aren't available
///
/// # Example
///
/// ```no_run
/// use sinuous::audio::{AudioController, create_audio_controller};
///
/// fn adjust_volume(controller: &dyn AudioController, delta: i8) {
///     if delta > 0 {
///         let _ = controller.increase_volume(delta as u8);
///     } else if delta < 0 {
///         let _ = controller.decrease_volume((-delta) as u8);
///     }
/// }
/// ```
pub trait AudioController: Send + Sync {
    /// Get the current volume information.
    ///
    /// # Returns
    ///
    /// Returns `VolumeInfo` containing the current volume level (0-100)
    /// and mute state.
    fn get_volume(&self) -> AudioResult<VolumeInfo>;

    /// Set the volume to an absolute level.
    ///
    /// # Arguments
    ///
    /// * `level` - Volume level from 0 (silent) to 100 (maximum)
    ///
    /// # Errors
    ///
    /// Returns an error if the volume cannot be set or if the level
    /// is somehow invalid for the backend.
    fn set_volume(&self, level: u8) -> AudioResult<()>;

    /// Increase the volume by a relative amount.
    ///
    /// # Arguments
    ///
    /// * `amount` - Amount to increase (percentage points)
    ///
    /// # Returns
    ///
    /// Returns the new volume level after the increase.
    /// The volume will be clamped to 100 if it would exceed it.
    fn increase_volume(&self, amount: u8) -> AudioResult<u8>;

    /// Decrease the volume by a relative amount.
    ///
    /// # Arguments
    ///
    /// * `amount` - Amount to decrease (percentage points)
    ///
    /// # Returns
    ///
    /// Returns the new volume level after the decrease.
    /// The volume will be clamped to 0 if it would go below it.
    fn decrease_volume(&self, amount: u8) -> AudioResult<u8>;

    /// Mute the audio output.
    fn mute(&self) -> AudioResult<()>;

    /// Unmute the audio output.
    fn unmute(&self) -> AudioResult<()>;

    /// Toggle the mute state.
    ///
    /// # Returns
    ///
    /// Returns `true` if audio is now muted, `false` if unmuted.
    fn toggle_mute(&self) -> AudioResult<bool>;

    /// Get the name of the audio backend.
    ///
    /// # Returns
    ///
    /// A string identifying the audio backend (e.g., "pulseaudio", "alsa", "coreaudio").
    fn backend_name(&self) -> &str;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_volume_info_default() {
        let info = VolumeInfo::default();
        assert_eq!(info.level, 50);
        assert!(!info.is_muted);
    }

    #[test]
    fn test_audio_error_display() {
        let err = AudioError::BackendNotAvailable("test".into());
        assert!(err.to_string().contains("test"));

        let err = AudioError::CommandFailed("cmd".into());
        assert!(err.to_string().contains("cmd"));

        let err = AudioError::ParseError("parse".into());
        assert!(err.to_string().contains("parse"));

        let err = AudioError::VolumeOutOfRange(150);
        assert!(err.to_string().contains("150"));

        let err = AudioError::UnsupportedPlatform("platform".into());
        assert!(err.to_string().contains("platform"));

        let err = AudioError::Other("other".into());
        assert!(err.to_string().contains("other"));
    }

    #[test]
    fn test_volume_info_equality() {
        let info1 = VolumeInfo { level: 50, is_muted: false };
        let info2 = VolumeInfo { level: 50, is_muted: false };
        let info3 = VolumeInfo { level: 75, is_muted: false };

        assert_eq!(info1, info2);
        assert_ne!(info1, info3);
    }
}
