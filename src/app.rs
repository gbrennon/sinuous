//! Application Module
//!
//! This module contains the main application logic and event loop.
//!
//! # Architecture
//!
//! The application follows a **Clean Architecture** approach where:
//! - The core application logic is independent of external frameworks
//! - External concerns (UI, audio, Sonos) are injected as dependencies
//!
//! # Design Patterns
//!
//! - **Dependency Injection**: Audio controller and theme are injected
//! - **Observer Pattern**: Event-driven architecture with channels
//! - **State Machine**: Application state transitions (Connecting → Ready)

use std::sync::Arc;
use std::{net::Ipv4Addr, str::FromStr};

use anyhow::{Result, anyhow};
use clap::ArgMatches;
use crossterm::event::{Event, EventStream};
use futures::TryStreamExt;
use ratatui::DefaultTerminal;
use tokio::{select, sync::mpsc};
use tracing::{debug, info, warn};

use crate::audio::{AudioController, create_audio_controller, create_noop_controller};
use crate::config::Config;
use crate::theme::{Theme, ThemeName, get_theme};
use crate::{Action, State, Update, input, sonos, view};

/// Application mode determining which features are enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    /// Full mode with Sonos speaker control
    Full,
    /// Standalone mode for local audio control only
    Standalone,
}

/// Main application struct.
///
/// # Architecture: Application Service (DDD)
///
/// The App struct acts as an **Application Service** in DDD terms,
/// coordinating between the domain logic and infrastructure concerns.
pub struct App {
    provided_ips: Vec<Ipv4Addr>,
    provided_names: Vec<String>,
    audio_controller: Box<dyn AudioController>,
    theme: Arc<dyn Theme>,
    mode: AppMode,
}

impl App {
    /// Create a new application instance from command line arguments.
    ///
    /// # Arguments
    ///
    /// * `args` - Parsed command line arguments
    pub fn new(args: ArgMatches) -> Self {
        // Parse device arguments
        let mut provided_ips: Vec<Ipv4Addr> = Vec::new();
        let mut provided_names: Vec<String> = Vec::new();

        if let Some(provided_device) = args.get_one::<String>("device") {
            for e in provided_device.split(',') {
                if let Ok(ip) = Ipv4Addr::from_str(e) {
                    provided_ips.push(ip);
                } else {
                    provided_names.push(e.to_string());
                }
            }
        }

        // Load config file
        let config = Config::load().unwrap_or_else(|e| {
            warn!("Failed to load config: {}. Using defaults.", e);
            Config::default()
        });

        // Parse theme argument - config file custom theme takes precedence if --theme=custom
        let theme_arg = args.get_one::<String>("theme").map(|s| s.as_str());
        let theme: Arc<dyn Theme> = if theme_arg == Some("custom") {
            // Use custom theme from config file
            if let Some(custom_theme) = config.custom_theme() {
                info!("Using custom theme from config: {}", custom_theme.name());
                Arc::new(custom_theme)
            } else {
                warn!("Custom theme requested but not found in config. Using default.");
                Arc::from(get_theme(ThemeName::Default))
            }
        } else {
            // Use named theme
            let theme_name = theme_arg
                .and_then(|s| s.parse::<ThemeName>().ok())
                .unwrap_or(ThemeName::Default);
            Arc::from(get_theme(theme_name))
        };
        info!("Using theme: {}", theme.name());

        // Check for standalone mode
        let standalone = args.get_flag("standalone");
        let mode = if standalone {
            AppMode::Standalone
        } else {
            AppMode::Full
        };
        info!("Running in {:?} mode", mode);

        // Initialize audio controller
        let audio_controller: Box<dyn AudioController> = match create_audio_controller() {
            Ok(ctrl) => {
                debug!("Audio controller initialized: {}", ctrl.backend_name());
                ctrl
            }
            Err(e) => {
                warn!("Failed to initialize audio controller: {}. Audio control will be disabled.", e);
                create_noop_controller()
            }
        };

        App {
            provided_ips,
            provided_names,
            audio_controller,
            theme,
            mode,
        }
    }

    /// Run the application main loop.
    ///
    /// # Arguments
    ///
    /// * `terminal` - The ratatui terminal to render to
    pub async fn run(self, terminal: &mut DefaultTerminal) -> Result<()> {
        match self.mode {
            AppMode::Full => self.run_full_mode(terminal).await,
            AppMode::Standalone => self.run_standalone_mode(terminal).await,
        }
    }

    /// Run in full mode with Sonos support.
    async fn run_full_mode(self, terminal: &mut DefaultTerminal) -> Result<()> {
        let mut state = State::Connecting;

        // Channel used to send SpeakerState updates from SonosService to the UI
        let (update_tx, mut update_rx) = mpsc::channel(2);
        // Channel to send commands from the UI to SonosService
        let (cmd_tx, cmd_rx) = mpsc::channel(2);

        // Background service handling all the Sonos stuff
        let sonos = sonos::SonosService::new(update_tx, cmd_rx);
        sonos.start((self.provided_ips, self.provided_names));

        let mut events = EventStream::new();

        debug!("Starting main loop (full mode)...");
        loop {
            select! {
                event = events.try_next() => {
                    let event = event?.ok_or_else(|| anyhow!("Failed to receive keyboard input"))?;
                    if let Event::Key(key) = event {
                        if input::should_quit(&event) {
                            break;
                        }
                        if let State::Ready(ref speaker_state) = state {
                            let cmd = view::handle_input(&key, speaker_state);

                            // Handle audio commands locally
                            match &cmd {
                                Action::LinuxVolUp(amount) => {
                                    match self.audio_controller.increase_volume(*amount) {
                                        Ok(vol) => debug!("System volume increased to {}%", vol),
                                        Err(e) => warn!("Failed to increase system volume: {}", e),
                                    }
                                }
                                Action::LinuxVolDown(amount) => {
                                    match self.audio_controller.decrease_volume(*amount) {
                                        Ok(vol) => debug!("System volume decreased to {}%", vol),
                                        Err(e) => warn!("Failed to decrease system volume: {}", e),
                                    }
                                }
                                _ => {
                                    // Send other commands to Sonos service
                                    cmd_tx.send(cmd).await?;
                                }
                            }
                        }
                    }
                }
                update = update_rx.recv() => match update {
                    Some(Update::NewState(speaker_state)) => state = State::Ready(speaker_state),
                    Some(_) => {},
                    None => {
                        // channel was closed for some reason...
                        warn!("Update channel was closed: exiting main loop");
                        break;
                    }
                }
            }
            if let State::Ready(ref speaker_state) = state {
                terminal.draw(|f| view::render_ui(f, speaker_state, self.theme.as_ref()))?;
            }
        }

        Ok(())
    }

    /// Run in standalone mode for local audio control only.
    async fn run_standalone_mode(self, terminal: &mut DefaultTerminal) -> Result<()> {
        use crate::view::render_standalone_ui;

        let mut events = EventStream::new();
        let mut volume = self.audio_controller.get_volume()
            .map(|v| v.level)
            .unwrap_or(50);
        let mut muted = self.audio_controller.get_volume()
            .map(|v| v.is_muted)
            .unwrap_or(false);

        debug!("Starting main loop (standalone mode)...");

        // Initial render
        terminal.draw(|f| render_standalone_ui(f, volume, muted, self.audio_controller.backend_name(), self.theme.as_ref()))?;

        loop {
            select! {
                event = events.try_next() => {
                    let event = event?.ok_or_else(|| anyhow!("Failed to receive keyboard input"))?;
                    if let Event::Key(key) = event {
                        if input::should_quit(&event) {
                            break;
                        }

                        use crossterm::event::KeyCode;

                        match key.code {
                            KeyCode::Char(']') | KeyCode::Char('}') | KeyCode::Up => {
                                match self.audio_controller.increase_volume(5) {
                                    Ok(vol) => {
                                        volume = vol;
                                        debug!("Volume increased to {}%", vol);
                                    }
                                    Err(e) => warn!("Failed to increase volume: {}", e),
                                }
                            }
                            KeyCode::Char('[') | KeyCode::Char('{') | KeyCode::Down => {
                                match self.audio_controller.decrease_volume(5) {
                                    Ok(vol) => {
                                        volume = vol;
                                        debug!("Volume decreased to {}%", vol);
                                    }
                                    Err(e) => warn!("Failed to decrease volume: {}", e),
                                }
                            }
                            KeyCode::Char('m') => {
                                match self.audio_controller.toggle_mute() {
                                    Ok(is_muted) => {
                                        muted = is_muted;
                                        debug!("Mute toggled: {}", is_muted);
                                    }
                                    Err(e) => warn!("Failed to toggle mute: {}", e),
                                }
                            }
                            KeyCode::Char('0') => {
                                if let Err(e) = self.audio_controller.set_volume(0) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 0;
                                }
                            }
                            KeyCode::Char('1') => {
                                if let Err(e) = self.audio_controller.set_volume(10) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 10;
                                }
                            }
                            KeyCode::Char('2') => {
                                if let Err(e) = self.audio_controller.set_volume(20) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 20;
                                }
                            }
                            KeyCode::Char('3') => {
                                if let Err(e) = self.audio_controller.set_volume(30) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 30;
                                }
                            }
                            KeyCode::Char('4') => {
                                if let Err(e) = self.audio_controller.set_volume(40) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 40;
                                }
                            }
                            KeyCode::Char('5') => {
                                if let Err(e) = self.audio_controller.set_volume(50) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 50;
                                }
                            }
                            KeyCode::Char('6') => {
                                if let Err(e) = self.audio_controller.set_volume(60) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 60;
                                }
                            }
                            KeyCode::Char('7') => {
                                if let Err(e) = self.audio_controller.set_volume(70) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 70;
                                }
                            }
                            KeyCode::Char('8') => {
                                if let Err(e) = self.audio_controller.set_volume(80) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 80;
                                }
                            }
                            KeyCode::Char('9') => {
                                if let Err(e) = self.audio_controller.set_volume(90) {
                                    warn!("Failed to set volume: {}", e);
                                } else {
                                    volume = 90;
                                }
                            }
                            _ => {}
                        }

                        terminal.draw(|f| render_standalone_ui(f, volume, muted, self.audio_controller.backend_name(), self.theme.as_ref()))?;
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_mode_debug() {
        assert_eq!(format!("{:?}", AppMode::Full), "Full");
        assert_eq!(format!("{:?}", AppMode::Standalone), "Standalone");
    }

    #[test]
    fn test_app_mode_equality() {
        assert_eq!(AppMode::Full, AppMode::Full);
        assert_eq!(AppMode::Standalone, AppMode::Standalone);
        assert_ne!(AppMode::Full, AppMode::Standalone);
    }
}
