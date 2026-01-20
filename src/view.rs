//! View Module - UI Rendering
//!
//! This module handles all UI rendering using ratatui.
//!
//! # Architecture
//!
//! The view layer follows the **Model-View-Controller (MVC)** pattern
//! and the **Humble Object** pattern, keeping rendering logic simple
//! and easily testable.
//!
//! # Design Patterns
//!
//! - **Strategy Pattern**: Theme is injected for different visual styles
//! - **Composite Pattern**: UI is composed of smaller widgets

use clap::crate_version;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{
        Constraint,
        HorizontalAlignment::{Center, Right},
        Layout, Rect,
    },
    style::Modifier,
    symbols::line::VERTICAL,
    text::{Line, Span},
    widgets::{Block, BorderType::Rounded, Gauge, List, ListItem, ListState, Paragraph, Tabs},
};

use crate::theme::Theme;
use crate::{Action, Direction, ViewMode, sonos::SpeakerState};

/// Render the main UI with Sonos controls.
pub fn render_ui(frame: &mut Frame, state: &SpeakerState, theme: &dyn Theme) {
    let [title, tabs, playbar, view_tabs, content] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(frame.area());

    // Title line
    render_title_bar(state, frame, title, theme);

    // Group tabs
    render_tabs(state, frame, tabs, theme);

    // playbar
    render_playbar(state, frame, playbar, theme);

    // View tabs
    render_view_tabs(state, frame, view_tabs, theme);

    // Main content area (switches based on current view)
    match state.current_view {
        ViewMode::Queue => render_queue(state, frame, content, theme),
        ViewMode::Favorites => render_favorites(state, frame, content, theme),
    }
}

/// Render the standalone UI for local audio control only.
pub fn render_standalone_ui(
    frame: &mut Frame,
    volume: u8,
    muted: bool,
    backend: &str,
    theme: &dyn Theme,
) {
    let [title, content, help] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(5),
    ])
    .areas(frame.area());

    // Title
    let title_text = format!(" Sinuous {} - Standalone Mode ", crate_version!());
    let title_block = Block::bordered()
        .border_type(Rounded)
        .title(title_text)
        .title_style(theme.title_style().add_modifier(Modifier::BOLD));
    frame.render_widget(title_block, title);

    // Main content - Volume display
    let [_padding, volume_area, _padding2] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(5),
        Constraint::Min(1),
    ])
    .areas(content);

    let [_left, center, _right] = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(60),
        Constraint::Min(1),
    ])
    .areas(volume_area);

    // Volume gauge
    let volume_label = if muted {
        format!("MUTED ({}%)", volume)
    } else {
        format!("{}%", volume)
    };

    let gauge_style = if muted {
        theme.dimmed_style()
    } else {
        theme.gauge_style()
    };

    let volume_gauge = Gauge::default()
        .block(
            Block::bordered()
                .border_type(Rounded)
                .title(format!(" Volume ({}) ", backend))
                .title_style(theme.volume_style()),
        )
        .gauge_style(gauge_style)
        .use_unicode(true)
        .ratio(f64::from(volume) / 100.0)
        .label(volume_label);

    frame.render_widget(volume_gauge, center);

    // Help text
    let help_lines = vec![
        Line::from(vec![
            Span::styled("↑ ] } ", theme.highlight_style()),
            Span::raw("Volume Up  "),
            Span::styled("↓ [ { ", theme.highlight_style()),
            Span::raw("Volume Down  "),
            Span::styled("m ", theme.highlight_style()),
            Span::raw("Toggle Mute"),
        ]),
        Line::from(vec![
            Span::styled("0-9 ", theme.highlight_style()),
            Span::raw("Set Volume (0=0%, 1=10%, ..., 9=90%)  "),
            Span::styled("q ", theme.highlight_style()),
            Span::raw("Quit"),
        ]),
    ];

    let help_paragraph = Paragraph::new(help_lines)
        .block(
            Block::bordered()
                .border_type(Rounded)
                .title(" Controls ")
                .title_style(theme.dimmed_style()),
        )
        .alignment(Center);

    frame.render_widget(help_paragraph, help);
}

pub fn handle_input(input: &KeyEvent, state: &SpeakerState) -> Action {
    match input.code {
        // View switching
        KeyCode::Char('1') => Action::SwitchView(ViewMode::Queue),
        KeyCode::Char('2') => Action::SwitchView(ViewMode::Favorites),

        // Favorites navigation (only when in Favorites view)
        KeyCode::Up | KeyCode::Char('k') if matches!(state.current_view, ViewMode::Favorites) => {
            Action::NavigateFavorites(Direction::Up)
        }
        KeyCode::Down | KeyCode::Char('j') if matches!(state.current_view, ViewMode::Favorites) => {
            Action::NavigateFavorites(Direction::Down)
        }
        KeyCode::Enter if matches!(state.current_view, ViewMode::Favorites) => {
            Action::PlayFavorite(state.selected_favorite)
        }

        // Playback controls (work in any view)
        KeyCode::Char(' ') => {
            if state.is_playing {
                Action::Pause
            } else {
                Action::Play
            }
        }
        KeyCode::Char('n') => Action::Next,
        KeyCode::Char('p') => Action::Prev,
        KeyCode::Char('[') => Action::VolAdjust(-2),
        KeyCode::Char(']') => Action::VolAdjust(2),
        // System volume control (Shift+[ and Shift+])
        KeyCode::Char('{') => Action::LinuxVolDown(5),
        KeyCode::Char('}') => Action::LinuxVolUp(5),

        // Group switching
        KeyCode::Tab => {
            if input.modifiers.contains(KeyModifiers::SHIFT) {
                Action::PrevSpeaker
            } else {
                Action::NextSpeaker
            }
        }

        _ => Action::Nop,
    }
}

fn render_title_bar(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    let [title_area, volume_area] =
        Layout::horizontal([Constraint::Min(1), Constraint::Length(8)]).areas(area);

    let header = vec![Line::from(vec![
        Span::styled(
            format!("Sinuous {}", crate_version!()),
            theme.title_style().add_modifier(Modifier::BOLD),
        ),
        Span::styled(" -- Playing on ", theme.text_style()),
        Span::styled(state.group_name(), theme.active_style()),
    ])];
    let title = Paragraph::new(header);
    frame.render_widget(title, title_area);

    let vol_text = format!("🔊: {:2} ", state.current_volume);
    let vol = Paragraph::new(vol_text)
        .style(theme.volume_style())
        .alignment(Right);
    frame.render_widget(vol, volume_area);
}

fn render_tabs(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    let tabs = Tabs::new(state.group_names.iter().cloned())
        .block(
            Block::bordered()
                .border_type(Rounded)
                .title(" Groups ")
                .border_style(theme.border_style()),
        )
        .highlight_style(theme.active_style())
        .select(state.selected_group)
        .divider(VERTICAL);

    frame.render_widget(tabs, area);
}

fn render_view_tabs(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    let view_names = vec!["1 Queue", "2 Favorites"];
    let selected = match state.current_view {
        ViewMode::Queue => 0,
        ViewMode::Favorites => 1,
    };

    let tabs = Tabs::new(view_names)
        .highlight_style(theme.tab_selected_style().add_modifier(Modifier::BOLD))
        .style(theme.tab_style())
        .select(selected)
        .divider(VERTICAL);

    frame.render_widget(tabs, area);
}

fn render_queue(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    // Select the currently playing track in the queue (if any)
    let mut list_state = ListState::default();
    let selection = state.now_playing.as_ref().and_then(|track| {
        state
            .queue
            .iter()
            .position(|t| t.uri() == track.track().uri())
    });
    list_state.select(selection);

    let items = state.queue.iter().map(|t| {
        let s = format!(
            "{} - {} - {} ({})",
            t.creator().unwrap_or("Unknown"),
            t.album().unwrap_or("Unknown"),
            t.title(),
            format_duration(t.duration().unwrap_or(0))
        );
        ListItem::new(s)
    });
    let list = List::new(items)
        .highlight_style(theme.highlight_style())
        .highlight_symbol("⏵")
        .block(
            Block::bordered()
                .title_top(" Queue ")
                .title_bottom(
                    Line::from(" SPACE play/pause • n next • p prev • [ ] Sonos vol • { } system vol ")
                        .centered()
                        .style(theme.dimmed_style()),
                )
                .border_type(Rounded)
                .border_style(theme.border_style()),
        );

    frame.render_stateful_widget(list, area, &mut list_state);
}

fn render_playbar(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    let (np, label, ratio) = if let Some(track) = &state.now_playing {
        let percent = if track.duration() != 0 {
            f64::clamp(
                f64::from(track.elapsed()) / f64::from(track.duration()),
                0.0,
                1.0,
            )
        } else {
            0.0
        };
        let label = format!(
            "{} / {}",
            format_duration(track.elapsed()),
            format_duration(track.duration())
        );
        let title = format!(
            " {} - {} - {} ",
            track.track().creator().unwrap_or("Unknown"),
            track.track().album().unwrap_or("Unknown"),
            track.track().title()
        );
        (title, label, percent)
    } else {
        (
            " Nothing currently playing ".to_owned(),
            "0:00 / 0:00".to_owned(),
            0.0,
        )
    };

    // Border around the whole playbar section
    let block = Block::bordered()
        .border_type(Rounded)
        .title(np)
        .border_style(theme.border_style());
    // The inner area is where the gauge and control buttons will be rendered
    let playbar_area = block.inner(area);

    // split the inner area into 2 columns for the buttons and the gauge
    let [symbol_area, bar_area] =
        Layout::horizontal([Constraint::Length(3), Constraint::Min(1)]).areas(playbar_area);

    let media_symbol = if state.is_playing { "⏵" } else { "⏸" };
    let symbol = Paragraph::new(media_symbol)
        .style(theme.active_style())
        .alignment(Center);

    let playbar = Gauge::default()
        .use_unicode(true)
        .gauge_style(theme.gauge_style().add_modifier(Modifier::ITALIC))
        .label(label)
        .ratio(ratio);

    // render all the widgets
    frame.render_widget(block, area);
    frame.render_widget(symbol, symbol_area);
    frame.render_widget(playbar, bar_area);
}

fn render_favorites(state: &SpeakerState, frame: &mut Frame, area: Rect, theme: &dyn Theme) {
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected_favorite));

    let items = state.favorites.iter().map(|fav| {
        let s = format!("{} - {}", fav.title, fav.description);
        ListItem::new(s)
    });

    let list = List::new(items)
        .highlight_style(theme.tab_selected_style().add_modifier(Modifier::BOLD))
        .highlight_symbol("⏵ ")
        .block(
            Block::bordered()
                .title_top(" Favorite Playlists ")
                .title_bottom(
                    Line::from(" ↑↓ Navigate • ENTER to play ")
                        .centered()
                        .style(theme.dimmed_style()),
                )
                .border_type(Rounded)
                .border_style(theme.border_style()),
        );

    frame.render_stateful_widget(list, area, &mut list_state);
}

fn format_duration(secs: u32) -> String {
    let minutes = secs / 60;
    let seconds = secs % 60;

    format!("{minutes}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(30), "0:30");
        assert_eq!(format_duration(60), "1:00");
        assert_eq!(format_duration(90), "1:30");
        assert_eq!(format_duration(3661), "61:01");
    }

    #[test]
    fn test_format_duration_padding() {
        assert_eq!(format_duration(5), "0:05");
        assert_eq!(format_duration(65), "1:05");
    }
}
