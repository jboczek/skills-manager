pub mod app;
pub mod components;
pub mod events;
pub mod layout;
mod setup;
pub mod source_table;
pub mod theme;
pub mod unified_list;

#[cfg(test)]
mod mod_tests;

fn configure_mouse_capture<W: std::io::Write>(
    output: &mut W,
    enabled: bool,
) -> std::io::Result<()> {
    use crossterm::event::{DisableMouseCapture, EnableMouseCapture};

    if enabled {
        crossterm::execute!(output, EnableMouseCapture)
    } else {
        crossterm::execute!(output, DisableMouseCapture)
    }
}

#[derive(Default)]
struct TerminalCleanup {
    raw_mode_enabled: bool,
    alternate_screen_enabled: bool,
    mouse_capture_enabled: bool,
}

impl Drop for TerminalCleanup {
    fn drop(&mut self) {
        use crossterm::execute;
        use crossterm::terminal::{LeaveAlternateScreen, disable_raw_mode};
        use std::io;

        if self.mouse_capture_enabled {
            let mut stdout = io::stdout();
            let _ = configure_mouse_capture(&mut stdout, false);
        }
        if self.raw_mode_enabled {
            let _ = disable_raw_mode();
        }
        if self.alternate_screen_enabled {
            let mut stdout = io::stdout();
            let _ = execute!(stdout, LeaveAlternateScreen);
        }
    }
}

fn cleanup_terminal<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    cleanup: &mut TerminalCleanup,
) -> anyhow::Result<()> {
    use crossterm::{
        execute,
        terminal::{LeaveAlternateScreen, disable_raw_mode},
    };
    use std::io;

    if cleanup.mouse_capture_enabled {
        let mut stdout = io::stdout();
        configure_mouse_capture(&mut stdout, false)?;
        cleanup.mouse_capture_enabled = false;
    }
    if cleanup.raw_mode_enabled {
        disable_raw_mode()?;
        cleanup.raw_mode_enabled = false;
    }
    if cleanup.alternate_screen_enabled {
        let mut stdout = io::stdout();
        execute!(stdout, LeaveAlternateScreen)?;
        cleanup.alternate_screen_enabled = false;
    }
    terminal
        .show_cursor()
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    Ok(())
}

fn restore_terminal<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    cleanup: &mut TerminalCleanup,
) -> anyhow::Result<()> {
    use crossterm::{
        execute,
        terminal::{EnterAlternateScreen, enable_raw_mode},
    };
    use std::io;

    if !cleanup.raw_mode_enabled {
        enable_raw_mode()?;
        cleanup.raw_mode_enabled = true;
    }
    if !cleanup.alternate_screen_enabled {
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        cleanup.alternate_screen_enabled = true;
    }
    if !cleanup.mouse_capture_enabled {
        let mut stdout = io::stdout();
        configure_mouse_capture(&mut stdout, true)?;
        cleanup.mouse_capture_enabled = true;
    }
    terminal
        .clear()
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    Ok(())
}

pub fn run() -> anyhow::Result<()> {
    use crossterm::{
        execute,
        terminal::{EnterAlternateScreen, enable_raw_mode},
    };
    use ratatui::Terminal;
    use ratatui::backend::CrosstermBackend;
    use std::io;
    use std::io::IsTerminal;

    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Ok(());
    }

    let config_path = crate::config::Config::default_path();
    let startup = setup::startup_config(config_path.as_deref(), true)?;

    enable_raw_mode()?;
    let mut cleanup = TerminalCleanup {
        raw_mode_enabled: true,
        alternate_screen_enabled: false,
        mouse_capture_enabled: false,
    };

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    cleanup.alternate_screen_enabled = true;
    cleanup.mouse_capture_enabled = true;
    configure_mouse_capture(&mut stdout, true)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = (|| -> anyhow::Result<Option<bool>> {
        let config = match startup {
            setup::StartupConfig::Ready(config) => config,
            setup::StartupConfig::Setup { path, file_state } => {
                let Some(config) = run_setup(&mut terminal, &path, &file_state)? else {
                    return Ok(None);
                };
                config
            }
        };

        let mut app = app::App::new(config)?;
        app.start_initial_load();
        event_loop(
            &mut terminal,
            &mut cleanup,
            &mut app,
            config_path.as_deref(),
        )?;
        Ok(Some(app.restart_requested()))
    })();
    let cleanup_result = cleanup_terminal(&mut terminal, &mut cleanup);

    let restart_requested = match (result, cleanup_result) {
        (Err(error), _) => return Err(error),
        (Ok(_), Err(error)) => return Err(error),
        (Ok(restart_requested), Ok(())) => restart_requested,
    };
    if restart_requested == Some(true) {
        crate::update::restart()?;
    }
    Ok(())
}

fn run_setup<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    path: &std::path::Path,
    file_state: &setup::ConfigFileState,
) -> anyhow::Result<Option<crate::config::Config>> {
    use crossterm::event::{self, Event};

    let mut form = setup::SetupForm::new();
    loop {
        terminal
            .draw(|frame| form.render(frame))
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        let area = terminal
            .size()
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        if event::poll(std::time::Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
        {
            let visible_agent_rows = form.visible_agent_rows(area.width, area.height);
            match setup::setup_key(&mut form, key, visible_agent_rows, path, file_state) {
                Ok(setup::SetupProgress::Continue) => {}
                Ok(setup::SetupProgress::Cancelled) => return Ok(None),
                Ok(setup::SetupProgress::Saved(config)) => return Ok(Some(config)),
                Err(error) => form.set_error(error.to_string()),
            }
        }
    }
}

fn event_loop<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    cleanup: &mut TerminalCleanup,
    app: &mut app::App,
    config_path: Option<&std::path::Path>,
) -> anyhow::Result<()> {
    loop {
        terminal
            .draw(|frame| draw(frame, app))
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;

        app.poll_initial_load();
        app.poll_repository_update_load();

        if app.pending_load.is_some() {
            if let Err(error) = app.execute_pending_load() {
                app.loading = false;
                app.error_message = Some(error.to_string());
            }
            continue;
        }

        if crossterm::event::poll(std::time::Duration::from_millis(50))? {
            match crossterm::event::read()? {
                crossterm::event::Event::Key(key) => {
                    if events::handle_key(app, key)? {
                        break;
                    }
                    open_config_if_requested(terminal, cleanup, app, config_path)?;
                }
                crossterm::event::Event::Resize(width, height) => {
                    let layout = layout::AppLayout::compute(ratatui::layout::Rect {
                        x: 0,
                        y: 0,
                        width,
                        height,
                    });
                    app.sync_active_table(events::table_height_for_main(layout.main.height));
                }
                _ => {}
            }
        }

        if app.mode == app::Mode::Quit {
            break;
        }
    }
    Ok(())
}

fn open_config_if_requested<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    cleanup: &mut TerminalCleanup,
    app: &mut app::App,
    config_path: Option<&std::path::Path>,
) -> anyhow::Result<()> {
    if !std::mem::take(&mut app.pending_config_edit) {
        return Ok(());
    }
    let Some(path) = config_path else {
        app.error_message = Some("cannot determine config file path".to_string());
        return Ok(());
    };

    cleanup_terminal(terminal, cleanup)?;
    let result = crate::commands::config::open_saved_config(path);
    restore_terminal(terminal, cleanup)?;
    match result {
        Ok(()) => app.info_message = Some(format!("Opened config: {}", path.display())),
        Err(error) => app.error_message = Some(error.to_string()),
    }
    Ok(())
}

fn draw(frame: &mut ratatui::Frame, app: &app::App) {
    use layout::AppLayout;

    let layout = AppLayout::compute(frame.area());

    frame.render_widget(
        ratatui::widgets::Block::default().style(theme::Theme::default_style()),
        frame.area(),
    );

    components::header::render(frame, layout.header, app);
    components::status::render(frame, layout.status, app);
    components::main_panel::render(frame, layout.main, app);
    components::prompt::render(frame, layout.prompt, app);
    components::footer::render(frame, layout.footer, app);
}
