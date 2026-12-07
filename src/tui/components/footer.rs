use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;

use crate::tui::app::{App, Mode};
use crate::tui::theme::Theme;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let hint = match app.mode {
        Mode::Home => "/ commands   ? help   q quit".to_string(),
        Mode::List => {
            let actions = "arrows browse/expand   tab filter   space check   i import   f fix   x remove   r refresh   u update   esc back   q quit";
            crate::tui::components::table::agent_page_indicator(
                area.width,
                &app.global_context.agents,
                app.agent_column_page,
            )
            .map(|indicator| format!("[/] {indicator}   {actions}"))
            .unwrap_or_else(|| actions.to_string())
        }
        Mode::Fix => "up/down scroll   enter confirm   esc cancel".to_string(),
        Mode::SourceAdd | Mode::Import | Mode::Remove => "enter confirm   esc cancel".to_string(),
        Mode::RepositoryUpdate => "arrows scroll   enter confirm   esc cancel".to_string(),
        Mode::Help => "esc back".to_string(),
        Mode::Config => "esc back   q quit".to_string(),
        Mode::Quit => "quitting...".to_string(),
    };

    frame.render_widget(Paragraph::new(hint).style(Theme::muted()), area);
}
