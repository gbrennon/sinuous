//! Linux Audio Controller Implementations
//!
//! This module provides audio control implementations for Linux systems,
//! supporting both PulseAudio and ALSA backends.
//!
//! # Architecture
//!
//! This module implements the **Adapter** pattern from Hexagonal Architecture,
//! adapting the platform-specific Linux audio APIs to the generic `AudioController` trait.
//!
//! # Design Patterns
//!
//! - **Adapter Pattern**: Adapts `pactl` and `amixer` CLI tools to the `AudioController` interface
//! - **Strategy Pattern**: `LinuxAudioController` selects the appropriate backend at runtime
//! - **Template Method Pattern**: Common volume adjustment logic with backend-specific I/O

use std::process::Command;

use tracing::debug;

use super::{AudioController, AudioError, AudioResult, VolumeInfo};

/// Represents the audio backend being used on Linux
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxAudioBackend {
    /// PulseAudio (most common on modern Linux desktops)
    PulseAudio,
    /// ALSA (Advanced Linux Sound Architecture)
    Alsa,
}

impl std::fmt::Display for LinuxAudioBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinuxAudioBackend::PulseAudio => write!(f, "pulseaudio"),
            LinuxAudioBackend::Alsa => write!(f, "alsa"),
        }
    }
}

/// Linux audio controller that auto-detects and uses the available backend.
///
/// This controller follows the **Facade Pattern**, providing a simplified interface
/// that internally delegates to the appropriate backend (PulseAudio or ALSA).
///
/// # Backend Selection
///
/// The controller attempts to detect backends in the following order:
/// 1. PulseAudio (via `pactl`)
/// 2. ALSA (via `amixer`)
///
/// # Example
///
/// ```no_run
/// use sinuous::audio::LinuxAudioController;
///
/// let controller = LinuxAudioController::new().expect("No audio backend found");
/// println!("Using backend: {}", controller.backend_name());
/// ```
#[derive(Debug)]
pub struct LinuxAudioController {
    backend: LinuxAudioBackend,
}

impl LinuxAudioController {
    /// Create a new LinuxAudioController, auto-detecting the available backend.
    ///
    /// # Errors
    ///
    /// Returns an error if no supported audio backend is found.
    pub fn new() -> AudioResult<Self> {
        let backend = Self::detect_backend()?;
        debug!(?backend, "Detected Linux audio backend");
        Ok(Self { backend })
    }

    /// Create a LinuxAudioController with a specific backend.
    ///
    /// # Arguments
    ///
    /// * `backend` - The audio backend to use
    ///
    /// # Note
    ///
    /// This does not verify that the backend is actually available.
    /// Use `new()` for auto-detection with verification.
    pub fn with_backend(backend: LinuxAudioBackend) -> Self {
        Self { backend }
    }

    /// Detect which audio backend is available.
    fn detect_backend() -> AudioResult<LinuxAudioBackend> {
        // Try PulseAudio first (most common on modern Linux)
        if Self::is_pulseaudio_available() {
            return Ok(LinuxAudioBackend::PulseAudio);
        }

        // Fall back to ALSA
        if Self::is_alsa_available() {
            return Ok(LinuxAudioBackend::Alsa);
        }

        Err(AudioError::BackendNotAvailable(
            "No supported audio backend found. Please install PulseAudio (pactl) or ALSA (amixer).".into()
        ))
    }

    fn is_pulseaudio_available() -> bool {
        Command::new("pactl")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn is_alsa_available() -> bool {
        Command::new("amixer")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// Get the current audio backend
    pub fn backend(&self) -> LinuxAudioBackend {
        self.backend
    }
}

impl AudioController for LinuxAudioController {
    fn get_volume(&self) -> AudioResult<VolumeInfo> {
        match self.backend {
            LinuxAudioBackend::PulseAudio => get_volume_pulseaudio(),
            LinuxAudioBackend::Alsa => get_volume_alsa(),
        }
    }

    fn set_volume(&self, level: u8) -> AudioResult<()> {
        let level = level.min(100);
        match self.backend {
            LinuxAudioBackend::PulseAudio => set_volume_pulseaudio(level),
            LinuxAudioBackend::Alsa => set_volume_alsa(level),
        }
    }

    fn increase_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_add(amount).min(100);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn decrease_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_sub(amount);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn mute(&self) -> AudioResult<()> {
        match self.backend {
            LinuxAudioBackend::PulseAudio => set_mute_pulseaudio(true),
            LinuxAudioBackend::Alsa => set_mute_alsa(true),
        }
    }

    fn unmute(&self) -> AudioResult<()> {
        match self.backend {
            LinuxAudioBackend::PulseAudio => set_mute_pulseaudio(false),
            LinuxAudioBackend::Alsa => set_mute_alsa(false),
        }
    }

    fn toggle_mute(&self) -> AudioResult<bool> {
        let info = self.get_volume()?;
        if info.is_muted {
            self.unmute()?;
            Ok(false)
        } else {
            self.mute()?;
            Ok(true)
        }
    }

    fn backend_name(&self) -> &str {
        match self.backend {
            LinuxAudioBackend::PulseAudio => "pulseaudio",
            LinuxAudioBackend::Alsa => "alsa",
        }
    }
}

// ============================================================================
// PulseAudio Implementation
// ============================================================================

/// Dedicated PulseAudio controller for direct access.
#[derive(Debug, Clone, Copy)]
pub struct PulseAudioController;

impl PulseAudioController {
    /// Create a new PulseAudio controller.
    ///
    /// # Errors
    ///
    /// Returns an error if PulseAudio is not available.
    pub fn new() -> AudioResult<Self> {
        if LinuxAudioController::is_pulseaudio_available() {
            Ok(Self)
        } else {
            Err(AudioError::BackendNotAvailable("PulseAudio (pactl) not found".into()))
        }
    }
}

impl AudioController for PulseAudioController {
    fn get_volume(&self) -> AudioResult<VolumeInfo> {
        get_volume_pulseaudio()
    }

    fn set_volume(&self, level: u8) -> AudioResult<()> {
        set_volume_pulseaudio(level.min(100))
    }

    fn increase_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_add(amount).min(100);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn decrease_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_sub(amount);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn mute(&self) -> AudioResult<()> {
        set_mute_pulseaudio(true)
    }

    fn unmute(&self) -> AudioResult<()> {
        set_mute_pulseaudio(false)
    }

    fn toggle_mute(&self) -> AudioResult<bool> {
        let info = self.get_volume()?;
        if info.is_muted {
            self.unmute()?;
            Ok(false)
        } else {
            self.mute()?;
            Ok(true)
        }
    }

    fn backend_name(&self) -> &str {
        "pulseaudio"
    }
}

fn get_volume_pulseaudio() -> AudioResult<VolumeInfo> {
    let output = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute pactl: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "pactl get-sink-volume failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let level = parse_pulseaudio_volume(&stdout)?;

    // Check mute status
    let mute_output = Command::new("pactl")
        .args(["get-sink-mute", "@DEFAULT_SINK@"])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute pactl: {}", e)))?;

    let is_muted = if mute_output.status.success() {
        let mute_stdout = String::from_utf8_lossy(&mute_output.stdout);
        mute_stdout.contains("yes")
    } else {
        false
    };

    Ok(VolumeInfo { level, is_muted })
}

fn set_volume_pulseaudio(level: u8) -> AudioResult<()> {
    let output = Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", level)])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute pactl: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "pactl set-sink-volume failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    debug!(level, "Set PulseAudio volume");
    Ok(())
}

fn set_mute_pulseaudio(mute: bool) -> AudioResult<()> {
    let mute_arg = if mute { "1" } else { "0" };
    let output = Command::new("pactl")
        .args(["set-sink-mute", "@DEFAULT_SINK@", mute_arg])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute pactl: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "pactl set-sink-mute failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    debug!(mute, "Set PulseAudio mute state");
    Ok(())
}

/// Parse PulseAudio volume output to extract percentage
pub fn parse_pulseaudio_volume(output: &str) -> AudioResult<u8> {
    // Look for pattern like "100%" or "50%"
    for part in output.split_whitespace() {
        if let Some(percent_str) = part.strip_suffix('%')
            && let Ok(vol) = percent_str.parse::<u8>()
        {
            return Ok(vol.min(100));
        }
    }
    Err(AudioError::ParseError(format!(
        "Could not parse PulseAudio volume from output: {}",
        output
    )))
}

// ============================================================================
// ALSA Implementation
// ============================================================================

/// Dedicated ALSA controller for direct access.
#[derive(Debug, Clone, Copy)]
pub struct AlsaController;

impl AlsaController {
    /// Create a new ALSA controller.
    ///
    /// # Errors
    ///
    /// Returns an error if ALSA is not available.
    pub fn new() -> AudioResult<Self> {
        if LinuxAudioController::is_alsa_available() {
            Ok(Self)
        } else {
            Err(AudioError::BackendNotAvailable("ALSA (amixer) not found".into()))
        }
    }
}

impl AudioController for AlsaController {
    fn get_volume(&self) -> AudioResult<VolumeInfo> {
        get_volume_alsa()
    }

    fn set_volume(&self, level: u8) -> AudioResult<()> {
        set_volume_alsa(level.min(100))
    }

    fn increase_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_add(amount).min(100);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn decrease_volume(&self, amount: u8) -> AudioResult<u8> {
        let current = self.get_volume()?.level;
        let new_volume = current.saturating_sub(amount);
        self.set_volume(new_volume)?;
        Ok(new_volume)
    }

    fn mute(&self) -> AudioResult<()> {
        set_mute_alsa(true)
    }

    fn unmute(&self) -> AudioResult<()> {
        set_mute_alsa(false)
    }

    fn toggle_mute(&self) -> AudioResult<bool> {
        let info = self.get_volume()?;
        if info.is_muted {
            self.unmute()?;
            Ok(false)
        } else {
            self.mute()?;
            Ok(true)
        }
    }

    fn backend_name(&self) -> &str {
        "alsa"
    }
}

fn get_volume_alsa() -> AudioResult<VolumeInfo> {
    let output = Command::new("amixer")
        .args(["get", "Master"])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute amixer: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "amixer get Master failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let level = parse_alsa_volume(&stdout)?;
    let is_muted = stdout.contains("[off]");

    Ok(VolumeInfo { level, is_muted })
}

fn set_volume_alsa(level: u8) -> AudioResult<()> {
    let output = Command::new("amixer")
        .args(["set", "Master", &format!("{}%", level)])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute amixer: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "amixer set Master failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    debug!(level, "Set ALSA volume");
    Ok(())
}

fn set_mute_alsa(mute: bool) -> AudioResult<()> {
    let mute_arg = if mute { "mute" } else { "unmute" };
    let output = Command::new("amixer")
        .args(["set", "Master", mute_arg])
        .output()
        .map_err(|e| AudioError::CommandFailed(format!("Failed to execute amixer: {}", e)))?;

    if !output.status.success() {
        return Err(AudioError::CommandFailed(format!(
            "amixer set Master {} failed: {}",
            mute_arg,
            String::from_utf8_lossy(&output.stderr)
        )));
    }

    debug!(mute, "Set ALSA mute state");
    Ok(())
}

/// Parse ALSA volume output to extract percentage
pub fn parse_alsa_volume(output: &str) -> AudioResult<u8> {
    // Look for pattern like "[100%]" or "[50%]"
    for line in output.lines() {
        if let Some(start) = line.find('[')
            && let Some(end) = line[start..].find('%')
        {
            let vol_str = &line[start + 1..start + end];
            if let Ok(vol) = vol_str.parse::<u8>() {
                return Ok(vol.min(100));
            }
        }
    }
    Err(AudioError::ParseError(format!(
        "Could not parse ALSA volume from output: {}",
        output
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // Volume Parsing Tests
    // ========================================================================

    #[test]
    fn test_parse_pulseaudio_volume_100() {
        let output = "Volume: front-left: 65536 / 100% / 0.00 dB,   front-right: 65536 / 100% / 0.00 dB";
        assert_eq!(parse_pulseaudio_volume(output).unwrap(), 100);
    }

    #[test]
    fn test_parse_pulseaudio_volume_50() {
        let output = "Volume: front-left: 32768 / 50% / -18.06 dB,   front-right: 32768 / 50% / -18.06 dB";
        assert_eq!(parse_pulseaudio_volume(output).unwrap(), 50);
    }

    #[test]
    fn test_parse_pulseaudio_volume_0() {
        let output = "Volume: front-left: 0 / 0% / -inf dB,   front-right: 0 / 0% / -inf dB";
        assert_eq!(parse_pulseaudio_volume(output).unwrap(), 0);
    }

    #[test]
    fn test_parse_pulseaudio_volume_invalid() {
        let output = "Invalid output with no percentage";
        assert!(parse_pulseaudio_volume(output).is_err());
    }

    #[test]
    fn test_parse_pulseaudio_volume_clamping() {
        // Test that values over 100 are clamped
        let output = "Volume: front-left: 85000 / 130% / 5.00 dB";
        let result = parse_pulseaudio_volume(output);
        assert!(result.is_ok());
        assert!(result.unwrap() <= 100);
    }

    #[test]
    fn test_parse_alsa_volume_100() {
        let output = r#"Simple mixer control 'Master',0
  Capabilities: pvolume pswitch pswitch-joined
  Playback channels: Front Left - Front Right
  Limits: Playback 0 - 65536
  Mono:
  Front Left: Playback 65536 [100%] [on]
  Front Right: Playback 65536 [100%] [on]"#;
        assert_eq!(parse_alsa_volume(output).unwrap(), 100);
    }

    #[test]
    fn test_parse_alsa_volume_50() {
        let output = r#"Simple mixer control 'Master',0
  Capabilities: pvolume pswitch pswitch-joined
  Front Left: Playback 32768 [50%] [on]
  Front Right: Playback 32768 [50%] [on]"#;
        assert_eq!(parse_alsa_volume(output).unwrap(), 50);
    }

    #[test]
    fn test_parse_alsa_volume_0() {
        let output = r#"Simple mixer control 'Master',0
  Front Left: Playback 0 [0%] [off]"#;
        assert_eq!(parse_alsa_volume(output).unwrap(), 0);
    }

    #[test]
    fn test_parse_alsa_volume_invalid() {
        let output = "Invalid output with no percentage";
        assert!(parse_alsa_volume(output).is_err());
    }

    // ========================================================================
    // Backend Detection Tests
    // ========================================================================

    #[test]
    fn test_linux_audio_backend_display() {
        assert_eq!(LinuxAudioBackend::PulseAudio.to_string(), "pulseaudio");
        assert_eq!(LinuxAudioBackend::Alsa.to_string(), "alsa");
    }

    #[test]
    fn test_linux_audio_controller_with_backend() {
        let ctrl = LinuxAudioController::with_backend(LinuxAudioBackend::PulseAudio);
        assert_eq!(ctrl.backend(), LinuxAudioBackend::PulseAudio);
        assert_eq!(ctrl.backend_name(), "pulseaudio");

        let ctrl = LinuxAudioController::with_backend(LinuxAudioBackend::Alsa);
        assert_eq!(ctrl.backend(), LinuxAudioBackend::Alsa);
        assert_eq!(ctrl.backend_name(), "alsa");
    }

    // ========================================================================
    // Integration Tests (require actual audio backend)
    // ========================================================================

    #[cfg(feature = "integration_tests")]
    mod integration {
        use super::*;

        #[test]
        fn test_linux_audio_controller_new() {
            // This will fail if no audio backend is available
            let result = LinuxAudioController::new();
            if result.is_ok() {
                let ctrl = result.unwrap();
                println!("Using backend: {}", ctrl.backend_name());
            }
        }

        #[test]
        fn test_get_volume() {
            if let Ok(ctrl) = LinuxAudioController::new() {
                let result = ctrl.get_volume();
                assert!(result.is_ok());
                let info = result.unwrap();
                assert!(info.level <= 100);
            }
        }

        #[test]
        fn test_volume_adjustment() {
            if let Ok(ctrl) = LinuxAudioController::new() {
                let original = ctrl.get_volume().map(|v| v.level).unwrap_or(50);

                // Test set_volume
                let _ = ctrl.set_volume(50);
                assert_eq!(ctrl.get_volume().unwrap().level, 50);

                // Test increase
                let new_vol = ctrl.increase_volume(5).unwrap();
                assert_eq!(new_vol, 55);

                // Test decrease
                let new_vol = ctrl.decrease_volume(10).unwrap();
                assert_eq!(new_vol, 45);

                // Restore original volume
                let _ = ctrl.set_volume(original);
            }
        }
    }
}
