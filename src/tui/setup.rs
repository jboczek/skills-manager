use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::config::{Config, WriteOutcome};
use crate::constants::{AGENT_CATALOG, DEFAULT_SKILLS_CENTRAL_DIR};
use crate::tui::theme::Theme;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ConfigFileState {
    Missing,
    Blank(Vec<u8>),
}

pub(super) enum StartupConfig {
    Ready(Config),
    Setup {
        path: PathBuf,
        file_state: ConfigFileState,
    },
}

pub(super) fn startup_config(
    path: Option<&Path>,
    interactive: bool,
) -> anyhow::Result<StartupConfig> {
    if !interactive {
        return Ok(StartupConfig::Ready(Config::default_config()));
    }
    let Some(path) = path else {
        return Ok(StartupConfig::Ready(Config::default_config()));
    };

    match std::fs::read(path) {
        Ok(contents) if contents.iter().all(u8::is_ascii_whitespace) => Ok(StartupConfig::Setup {
            path: path.to_path_buf(),
            file_state: ConfigFileState::Blank(contents),
        }),
        Ok(_) => Ok(StartupConfig::Ready(Config::load_from(path)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(StartupConfig::Setup {
            path: path.to_path_buf(),
            file_state: ConfigFileState::Missing,
        }),
        Err(error) => {
            Err(error).with_context(|| format!("failed to read config file: {}", path.display()))
        }
    }
}

pub(super) fn save_config(
    path: &Path,
    file_state: &ConfigFileState,
    config: &Config,
) -> anyhow::Result<()> {
    config.resolve_global_context()?;
    #[derive(serde::Serialize)]
    struct SetupConfig<'a> {
        skills: &'a crate::config::SkillsConfig,
        agents: std::collections::BTreeMap<&'a str, EnabledAgent>,
    }
    #[derive(serde::Serialize)]
    struct EnabledAgent {
        enabled: bool,
    }
    let contents = toml::to_string_pretty(&SetupConfig {
        skills: &config.skills,
        agents: config
            .agents
            .iter()
            .filter(|(_, agent)| agent.enabled)
            .map(|(id, _)| (id.as_str(), EnabledAgent { enabled: true }))
            .collect(),
    })?;

    match file_state {
        ConfigFileState::Missing => match Config::write_new_contents(path, &contents)? {
            WriteOutcome::Created => Ok(()),
            WriteOutcome::AlreadyExists => {
                bail!("a config file appeared while setup was open; it was left unchanged")
            }
            WriteOutcome::Replaced => unreachable!("write_new never replaces a file"),
        },
        ConfigFileState::Blank(expected) => {
            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)
                .with_context(|| {
                    format!("failed to open config file for setup: {}", path.display())
                })?;
            let mut current = Vec::new();
            file.read_to_end(&mut current)
                .with_context(|| format!("failed to read config file: {}", path.display()))?;
            if &current != expected {
                bail!("config changed while setup was open; the newer file was left unchanged")
            }

            file.set_len(0).with_context(|| {
                format!("failed to replace blank config file: {}", path.display())
            })?;
            file.seek(SeekFrom::Start(0))
                .with_context(|| format!("failed to write config file: {}", path.display()))?;
            file.write_all(contents.as_bytes())
                .with_context(|| format!("failed to write config file: {}", path.display()))?;
            file.flush()
                .with_context(|| format!("failed to write config file: {}", path.display()))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SetupStep {
    ImportedSkillsFolder,
    ExtraFolders,
    Agents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SetupAction {
    Continue,
    Cancel,
    Finish,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum SetupProgress {
    Continue,
    Cancelled,
    Saved(Config),
}

pub(super) fn setup_key(
    form: &mut SetupForm,
    key: KeyEvent,
    visible_agent_rows: usize,
    path: &Path,
    file_state: &ConfigFileState,
) -> anyhow::Result<SetupProgress> {
    match form.handle_key(key, visible_agent_rows) {
        SetupAction::Continue => Ok(SetupProgress::Continue),
        SetupAction::Cancel => Ok(SetupProgress::Cancelled),
        SetupAction::Finish => {
            let config = form.config()?;
            save_config(path, file_state, &config)?;
            Ok(SetupProgress::Saved(config))
        }
    }
}

pub(super) struct SetupForm {
    step: SetupStep,
    central_dir: String,
    scan_parent_dirs: String,
    central_cursor: usize,
    scan_cursor: usize,
    enabled_agents: Vec<bool>,
    selected_agent: usize,
    agent_scroll: usize,
    error: Option<String>,
}

impl SetupForm {
    pub(super) fn new() -> Self {
        Self {
            step: SetupStep::ImportedSkillsFolder,
            central_dir: DEFAULT_SKILLS_CENTRAL_DIR.to_string(),
            scan_parent_dirs: String::new(),
            central_cursor: DEFAULT_SKILLS_CENTRAL_DIR.len(),
            scan_cursor: 0,
            enabled_agents: vec![false; AGENT_CATALOG.len()],
            selected_agent: 0,
            agent_scroll: 0,
            error: None,
        }
    }

    pub(super) fn handle_key(&mut self, key: KeyEvent, visible_agent_rows: usize) -> SetupAction {
        if key.kind == KeyEventKind::Release {
            return SetupAction::Continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return SetupAction::Cancel;
        }
        if key.code == KeyCode::Esc {
            return SetupAction::Cancel;
        }

        match (self.step, key.code) {
            (SetupStep::ExtraFolders, KeyCode::BackTab) => {
                self.step = SetupStep::ImportedSkillsFolder;
                self.error = None;
            }
            (SetupStep::Agents, KeyCode::BackTab) => {
                self.step = SetupStep::ExtraFolders;
                self.error = None;
            }
            (SetupStep::ImportedSkillsFolder, KeyCode::Enter) => {
                self.advance_to(SetupStep::ExtraFolders);
            }
            (SetupStep::ExtraFolders, KeyCode::Enter) => {
                self.advance_to(SetupStep::Agents);
            }
            (SetupStep::Agents, KeyCode::Enter) => match self.config() {
                Ok(_) => return SetupAction::Finish,
                Err(error) => self.error = Some(error.to_string()),
            },
            (SetupStep::ImportedSkillsFolder | SetupStep::ExtraFolders, code) => {
                let (input, cursor) = if self.step == SetupStep::ImportedSkillsFolder {
                    (&mut self.central_dir, &mut self.central_cursor)
                } else {
                    (&mut self.scan_parent_dirs, &mut self.scan_cursor)
                };
                match code {
                    KeyCode::Left => {
                        *cursor = input[..*cursor].char_indices().last().map_or(0, |(i, _)| i)
                    }
                    KeyCode::Right => {
                        if let Some(ch) = input[*cursor..].chars().next() {
                            *cursor += ch.len_utf8();
                        }
                    }
                    KeyCode::Home => *cursor = 0,
                    KeyCode::End => *cursor = input.len(),
                    KeyCode::Backspace if *cursor > 0 => {
                        let previous = input[..*cursor].char_indices().last().unwrap().0;
                        input.drain(previous..*cursor);
                        *cursor = previous;
                    }
                    KeyCode::Delete if *cursor < input.len() => {
                        let end = *cursor + input[*cursor..].chars().next().unwrap().len_utf8();
                        input.drain(*cursor..end);
                    }
                    KeyCode::Char(ch)
                        if !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                    {
                        input.insert(*cursor, ch);
                        *cursor += ch.len_utf8();
                    }
                    _ => {}
                }
                self.error = None;
            }
            (SetupStep::Agents, KeyCode::Up) => {
                self.selected_agent = self.selected_agent.saturating_sub(1);
                self.keep_agent_visible(visible_agent_rows);
            }
            (SetupStep::Agents, KeyCode::Down) => {
                self.selected_agent = (self.selected_agent + 1).min(AGENT_CATALOG.len() - 1);
                self.keep_agent_visible(visible_agent_rows);
            }
            (SetupStep::Agents, KeyCode::Char(' ')) => {
                self.enabled_agents[self.selected_agent] =
                    !self.enabled_agents[self.selected_agent];
                self.error = None;
            }
            _ => {}
        }

        SetupAction::Continue
    }

    fn advance_to(&mut self, next_step: SetupStep) {
        match self.config_without_agent_requirement() {
            Ok(_) => {
                self.step = next_step;
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn config_without_agent_requirement(&self) -> anyhow::Result<Config> {
        let mut config = Config::default_config();
        config.skills.central_dir = self.central_dir.clone();
        config.skills.scan_parent_dirs = self
            .scan_parent_dirs
            .split(',')
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect();
        for (index, agent) in AGENT_CATALOG.iter().enumerate() {
            config
                .agents
                .get_mut(agent.id)
                .expect("default config includes every catalog agent")
                .enabled = self.enabled_agents[index];
        }
        config.resolve_global_context()?;
        Ok(config)
    }

    pub(super) fn config(&self) -> anyhow::Result<Config> {
        if !self.enabled_agents.iter().any(|enabled| *enabled) {
            bail!("select at least one agent to continue")
        }
        self.config_without_agent_requirement()
    }

    #[cfg(test)]
    pub(super) fn checked_agent_ids(&self) -> Vec<&'static str> {
        AGENT_CATALOG
            .iter()
            .zip(&self.enabled_agents)
            .filter_map(|(agent, enabled)| enabled.then_some(agent.id))
            .collect()
    }

    pub(super) fn set_error(&mut self, error: String) {
        self.error = Some(error);
    }

    fn keep_agent_visible(&mut self, visible_rows: usize) {
        let visible_rows = visible_rows.max(1);
        if self.selected_agent < self.agent_scroll {
            self.agent_scroll = self.selected_agent;
        } else if self.selected_agent >= self.agent_scroll + visible_rows {
            self.agent_scroll = self.selected_agent + 1 - visible_rows;
        }
    }

    pub(super) fn visible_agent_rows(&self, width: u16, height: u16) -> usize {
        let line_count = Paragraph::new(self.header_lines(width, height))
            .wrap(Wrap { trim: false })
            .line_count(width);
        (height as usize).saturating_sub(line_count + 1).max(1)
    }

    pub(super) fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        if area.height == 0 || area.width == 0 {
            return;
        }
        frame.render_widget(Block::default().style(Theme::default_style()), area);

        let header_lines = self.header_lines(area.width, area.height);
        let header = Paragraph::new(header_lines)
            .wrap(Wrap { trim: false })
            .style(Theme::default_style());
        let header_height = header
            .line_count(area.width)
            .min(area.height.saturating_sub(1) as usize) as u16;
        frame.render_widget(
            header,
            Rect {
                height: header_height,
                ..area
            },
        );

        if self.step == SetupStep::Agents {
            let rows = self.visible_agent_rows(area.width, area.height);
            let start = self.agent_window_start(rows);
            let agent_lines = AGENT_CATALOG
                .iter()
                .enumerate()
                .skip(start)
                .take(rows)
                .map(|(index, agent)| {
                    let checked = if self.enabled_agents[index] { "x" } else { " " };
                    let line = format!("[{}] {}", checked, agent.display_name);
                    if index == self.selected_agent {
                        Line::styled(format!("> {line}"), Theme::selected())
                    } else {
                        Line::styled(format!("  {line}"), Theme::default_style())
                    }
                })
                .collect::<Vec<_>>();
            let list_y = area.y + header_height;
            let footer_y = area.y + area.height - 1;
            frame.render_widget(
                Paragraph::new(agent_lines).style(Theme::default_style()),
                Rect {
                    x: area.x,
                    y: list_y,
                    width: area.width,
                    height: footer_y.saturating_sub(list_y),
                },
            );
        }

        let footer = match self.step {
            SetupStep::ImportedSkillsFolder => "Enter Continue  Esc/Ctrl-C Cancel",
            SetupStep::ExtraFolders => "Shift-Tab Back  Enter Continue  Esc/Ctrl-C Cancel",
            SetupStep::Agents => {
                "Up/Down Move  Space Toggle  Shift-Tab Back  Enter Save / Finish  Esc/Ctrl-C"
            }
        };
        frame.render_widget(
            Paragraph::new(footer).style(Theme::muted()),
            Rect {
                y: area.y + area.height - 1,
                height: 1,
                ..area
            },
        );
    }

    fn header_lines(&self, width: u16, height: u16) -> Vec<Line<'static>> {
        let mut lines = match self.step {
            SetupStep::ImportedSkillsFolder => vec![
                Line::styled(
                    "First-run setup — Step 1 of 3: Imported skills folder",
                    Theme::header(),
                ),
                Line::styled(
                    "Where should skills you import from the Internet be stored?",
                    Theme::default_style(),
                ),
                Line::styled(
                    "This folder holds the skill repositories you choose to import.",
                    Theme::muted(),
                ),
                self.input_line(&self.central_dir, self.central_cursor, width),
            ],
            SetupStep::ExtraFolders => vec![
                Line::styled(
                    "First-run setup — Step 2 of 3: Extra repository folders",
                    Theme::header(),
                ),
                Line::styled(
                    "Optional folders that contain repositories, such as ~/git or ~/projects.",
                    Theme::default_style(),
                ),
                Line::styled(
                    "Separate paths with commas. Leave blank to skip this extra scan.",
                    Theme::muted(),
                ),
                Line::styled(
                    "Your imported skills folder and enabled agent folders are still scanned.",
                    Theme::muted(),
                ),
                self.input_line(&self.scan_parent_dirs, self.scan_cursor, width),
            ],
            SetupStep::Agents => {
                let full = self.agent_header_lines(width, false);
                let full_height = Paragraph::new(full.clone())
                    .wrap(Wrap { trim: false })
                    .line_count(width);
                if full_height + 2 <= height as usize {
                    full
                } else {
                    self.agent_header_lines(width, true)
                }
            }
        };
        if self.step != SetupStep::Agents
            && let Some(error) = &self.error
        {
            append_setup_error(&mut lines, error, width, false);
        }
        lines
    }

    fn agent_header_lines(&self, width: u16, compact: bool) -> Vec<Line<'static>> {
        let roots = self.scan_roots();
        let roots = if roots.is_empty() {
            "(none)".to_string()
        } else {
            roots.join(", ")
        };
        let mut lines = vec![
            Line::styled(
                "First-run setup — Step 3 of 3: Choose agent applications",
                Theme::header(),
            ),
            Line::styled(
                "Space checks or unchecks; choose at least one, then Enter to Save / Finish.",
                Theme::default_style(),
            ),
            Line::styled(
                if compact {
                    summary_line("Imported skills folder: ", &self.central_dir, width)
                } else {
                    format!("Imported skills folder: {}", self.central_dir)
                },
                Theme::muted(),
            ),
            Line::styled(
                if compact {
                    summary_line("Extra repository folders: ", &roots, width)
                } else {
                    format!("Extra repository folders: {roots}")
                },
                Theme::muted(),
            ),
            Line::styled(
                format!(
                    "Selected agents: {}",
                    self.enabled_agents
                        .iter()
                        .filter(|selected| **selected)
                        .count()
                ),
                Theme::muted(),
            ),
        ];
        if let Some(error) = &self.error {
            append_setup_error(&mut lines, error, width, compact);
        }
        lines
    }

    fn input_line(&self, input: &str, cursor: usize, width: u16) -> Line<'static> {
        let before = visible_input_tail(&input[..cursor], width);
        let mut after = input[cursor..].chars();
        let under_cursor = after.next();
        let remaining = (width as usize).saturating_sub(3 + before.chars().count());
        Line::from(vec![
            Span::styled("> ", Theme::accent2()),
            Span::styled(before, Theme::default_style()),
            Span::styled(
                under_cursor.map_or_else(|| "▏".to_string(), |ch| ch.to_string()),
                if under_cursor.is_some() {
                    Theme::selected()
                } else {
                    Theme::accent()
                },
            ),
            Span::styled(
                after.take(remaining).collect::<String>(),
                Theme::default_style(),
            ),
        ])
    }

    fn agent_window_start(&self, visible_rows: usize) -> usize {
        let rows = visible_rows.max(1);
        let max_start = AGENT_CATALOG.len().saturating_sub(rows);
        let mut start = self.agent_scroll.min(max_start);
        if self.selected_agent < start {
            start = self.selected_agent;
        } else if self.selected_agent >= start + rows {
            start = self.selected_agent + 1 - rows;
        }
        start.min(max_start)
    }

    fn scan_roots(&self) -> Vec<String> {
        self.scan_parent_dirs
            .split(',')
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect()
    }
}

fn visible_input_tail(input: &str, width: u16) -> String {
    let available = (width as usize).saturating_sub(3);
    let characters = input.chars().collect::<Vec<_>>();
    if characters.len() <= available {
        input.to_string()
    } else {
        let tail = available.saturating_sub(1);
        format!(
            "…{}",
            characters[characters.len().saturating_sub(tail)..]
                .iter()
                .collect::<String>()
        )
    }
}

fn summary_line(label: &str, value: &str, width: u16) -> String {
    let available = (width as usize).saturating_sub(label.chars().count());
    format!("{label}{}", truncate_middle(value, available))
}

fn truncate_middle(value: &str, max_chars: usize) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    if characters.len() <= max_chars {
        return value.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    if max_chars == 1 {
        return "…".to_string();
    }

    let prefix_len = (max_chars - 1) / 2;
    let suffix_len = max_chars - prefix_len - 1;
    format!(
        "{}…{}",
        characters[..prefix_len].iter().collect::<String>(),
        characters[characters.len() - suffix_len..]
            .iter()
            .collect::<String>()
    )
}

fn append_setup_error(lines: &mut Vec<Line<'static>>, error: &str, width: u16, compact: bool) {
    if compact {
        let error = error.split_whitespace().collect::<Vec<_>>().join(" ");
        lines.push(Line::styled(
            summary_line("Setup error: ", &error, width),
            Theme::error(),
        ));
    } else {
        for (index, detail) in error.lines().enumerate() {
            let prefix = if index == 0 { "Setup error: " } else { "  " };
            lines.push(Line::styled(format!("{prefix}{detail}"), Theme::error()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend};
    use std::fs;
    use tempfile::TempDir;

    use crate::config::Config;
    use crate::constants::AGENT_CATALOG;

    use super::{
        ConfigFileState, SetupAction, SetupForm, SetupProgress, SetupStep, StartupConfig,
        save_config, setup_key, startup_config,
    };

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn key_with_kind(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
        let mut event = key(code);
        event.kind = kind;
        event
    }

    fn press(form: &mut SetupForm, code: KeyCode) -> SetupAction {
        form.handle_key(key(code), 8)
    }

    fn enter_agents(form: &mut SetupForm) {
        assert_eq!(press(form, KeyCode::Enter), SetupAction::Continue);
        assert_eq!(form.step, SetupStep::ExtraFolders);
        assert_eq!(press(form, KeyCode::Enter), SetupAction::Continue);
        assert_eq!(form.step, SetupStep::Agents);
    }

    fn type_text(form: &mut SetupForm, value: &str) {
        for character in value.chars() {
            form.handle_key(key(KeyCode::Char(character)), 8);
        }
    }

    fn config_enabled_ids(config: &Config) -> Vec<&'static str> {
        AGENT_CATALOG
            .iter()
            .filter(|agent| config.agents[agent.id].enabled)
            .map(|agent| agent.id)
            .collect()
    }

    #[test]
    fn missing_and_whitespace_only_configs_start_setup_without_creating_paths() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("not-created/config.toml");

        let startup = startup_config(Some(&path), true).expect("missing config is setup");
        assert!(matches!(startup, StartupConfig::Setup { .. }));
        assert!(!path.parent().unwrap().exists());

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b" \n\t").unwrap();
        let startup = startup_config(Some(&path), true).expect("blank config is setup");
        match startup {
            StartupConfig::Setup { file_state, .. } => {
                assert_eq!(file_state, ConfigFileState::Blank(b" \n\t".to_vec()));
            }
            StartupConfig::Ready(_) => panic!("blank config should start setup"),
        }
    }

    #[test]
    fn force_reset_starts_setup_on_the_next_interactive_launch() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("config.toml");
        fs::write(&path, b"invalid TOML [[[\n").unwrap();

        Config::write_starter(&path, true).expect("force init resets config");

        assert_eq!(fs::read(&path).unwrap(), b"");
        match startup_config(Some(&path), true).expect("empty config is setup") {
            StartupConfig::Setup { file_state, .. } => {
                assert_eq!(file_state, ConfigFileState::Blank(Vec::new()));
            }
            StartupConfig::Ready(_) => panic!("empty reset config should start setup"),
        }
    }

    #[test]
    fn existing_nonempty_config_uses_normal_parse_behavior() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("config.toml");
        let expected = Config::default_config();
        fs::write(&path, expected.to_toml().unwrap()).unwrap();

        match startup_config(Some(&path), true).unwrap() {
            StartupConfig::Ready(config) => assert_eq!(config, expected),
            StartupConfig::Setup { .. } => panic!("nonempty config should load normally"),
        }

        fs::write(&path, "not valid TOML [[[ ").unwrap();
        assert!(startup_config(Some(&path), true).is_err());
    }

    #[test]
    fn noninteractive_startup_does_not_read_or_create_config() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("missing/config.toml");
        let startup = startup_config(Some(&path), false).unwrap();
        assert!(matches!(startup, StartupConfig::Ready(_)));
        assert!(!path.parent().unwrap().exists());
    }

    #[test]
    fn all_catalog_agents_start_unchecked_and_zero_checks_cannot_finish() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        assert_eq!(form.checked_agent_ids(), Vec::<&str>::new());

        press(&mut form, KeyCode::Down);
        assert_eq!(form.selected_agent, 1);
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);
        assert_eq!(form.step, SetupStep::Agents);
        assert_eq!(form.checked_agent_ids(), Vec::<&str>::new());
    }

    #[test]
    fn one_checked_agent_is_saved_without_using_the_unchecked_cursor() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        for _ in 0..2 {
            press(&mut form, KeyCode::Down);
        }
        press(&mut form, KeyCode::Char(' '));
        press(&mut form, KeyCode::Down);

        assert_eq!(form.selected_agent, 3);
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Finish);
        let config = form.config().expect("one selected agent is valid");
        assert_eq!(config_enabled_ids(&config), vec![AGENT_CATALOG[2].id]);
    }

    #[test]
    fn multiple_checked_agents_are_saved_without_using_the_unchecked_cursor() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        for _ in 0..1 {
            press(&mut form, KeyCode::Down);
        }
        press(&mut form, KeyCode::Char(' '));
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Char(' '));
        press(&mut form, KeyCode::Down);

        assert_eq!(form.selected_agent, 4);
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Finish);
        let config = form.config().expect("multiple selected agents are valid");
        assert_eq!(
            config_enabled_ids(&config),
            vec![AGENT_CATALOG[1].id, AGENT_CATALOG[3].id]
        );
    }

    #[test]
    fn path_editing_and_back_navigation_keep_values() {
        let mut form = SetupForm::new();
        for _ in 0.."~/skills".chars().count() {
            press(&mut form, KeyCode::Backspace);
        }
        let folder = if cfg!(windows) {
            "C:/browser skills"
        } else {
            "/tmp/browser skills"
        };
        type_text(&mut form, folder);
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);
        type_text(&mut form, "~/git, ~/projects");
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);

        assert_eq!(press(&mut form, KeyCode::BackTab), SetupAction::Continue);
        assert_eq!(form.step, SetupStep::ExtraFolders);
        assert_eq!(form.scan_parent_dirs, "~/git, ~/projects");
        assert_eq!(press(&mut form, KeyCode::BackTab), SetupAction::Continue);
        assert_eq!(form.step, SetupStep::ImportedSkillsFolder);
        assert_eq!(form.central_dir, folder);
    }

    #[test]
    fn path_fields_support_editing_at_the_cursor() {
        let mut form = SetupForm::new();
        press(&mut form, KeyCode::Left);
        press(&mut form, KeyCode::Char('é'));
        press(&mut form, KeyCode::Delete);
        assert_eq!(form.central_dir, "~/skillé");
        press(&mut form, KeyCode::Enter);
        type_text(&mut form, "~/gит");
        press(&mut form, KeyCode::Left);
        press(&mut form, KeyCode::Left);
        press(&mut form, KeyCode::Backspace);
        press(&mut form, KeyCode::Char('x'));
        assert_eq!(form.scan_parent_dirs, "~/xит");
        press(&mut form, KeyCode::BackTab);
        press(&mut form, KeyCode::Right);
        press(&mut form, KeyCode::Char('!'));
        assert_eq!(form.central_dir, "~/skillé!");
    }

    #[test]
    fn cursor_does_not_insert_a_gap_in_the_displayed_path() {
        let mut form = SetupForm::new();
        press(&mut form, KeyCode::Left);
        let line = form.input_line(&form.central_dir, form.central_cursor, 80);
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        assert_eq!(text, "> ~/skills");
        assert_eq!(line.spans[2].content, "s");
        assert_eq!(line.spans[2].style, super::Theme::selected());
    }

    #[test]
    fn repeat_events_are_applied_and_release_events_are_ignored() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        assert_eq!(
            form.handle_key(key_with_kind(KeyCode::Down, KeyEventKind::Repeat), 2),
            SetupAction::Continue
        );
        assert_eq!(form.selected_agent, 1);
        form.handle_key(key_with_kind(KeyCode::Down, KeyEventKind::Release), 2);
        assert_eq!(form.selected_agent, 1);
        form.handle_key(key_with_kind(KeyCode::Char(' '), KeyEventKind::Repeat), 2);
        assert!(form.enabled_agents[1]);
        form.handle_key(key_with_kind(KeyCode::Char(' '), KeyEventKind::Release), 2);
        assert!(form.enabled_agents[1]);
    }

    #[test]
    fn exact_paths_empty_scan_roots_and_agent_choices_round_trip() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("config/config.toml");
        let mut form = SetupForm::new();
        for _ in 0.."~/skills".chars().count() {
            press(&mut form, KeyCode::Backspace);
        }
        let folder = if cfg!(windows) {
            "C:/browser skills"
        } else {
            "/tmp/browser skills"
        };
        type_text(&mut form, folder);
        press(&mut form, KeyCode::Enter);
        press(&mut form, KeyCode::Enter);
        press(&mut form, KeyCode::Char(' '));

        let expected = form.config().unwrap();
        assert_eq!(expected.skills.central_dir, folder);
        assert!(expected.skills.scan_parent_dirs.is_empty());
        assert_eq!(config_enabled_ids(&expected), vec![AGENT_CATALOG[0].id]);

        save_config(&path, &ConfigFileState::Missing, &expected).unwrap();
        let saved_toml = fs::read_to_string(&path).unwrap();
        assert!(saved_toml.contains("additional_scan_dirs = []"));
        assert_eq!(Config::load_from(&path).unwrap(), expected);
    }

    #[test]
    fn setup_saves_only_enabled_agents_with_default_details() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("config.toml");
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Char(' '));
        let expected = form.config().unwrap();
        save_config(&path, &ConfigFileState::Missing, &expected).unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        let value: toml::Value = toml::from_str(&saved).unwrap();
        let agents = value["agents"].as_table().unwrap();
        assert_eq!(agents.len(), 1);
        assert_eq!(agents["copilot"].as_table().unwrap().len(), 1);
        assert_eq!(agents["copilot"]["enabled"].as_bool(), Some(true));
        assert_eq!(Config::load_from(&path).unwrap(), expected);
    }

    #[test]
    fn cancel_on_every_step_keeps_config_bytes_and_creates_no_setup_directories() {
        let temp = TempDir::new().unwrap();
        let missing = temp.path().join("new/config/config.toml");
        for step in 0..3 {
            let mut form = SetupForm::new();
            if step >= 1 {
                press(&mut form, KeyCode::Enter);
            }
            if step >= 2 {
                press(&mut form, KeyCode::Enter);
            }
            if step == 2 {
                press(&mut form, KeyCode::Char(' '));
            }
            assert_eq!(press(&mut form, KeyCode::Esc), SetupAction::Cancel);
            assert!(!missing.parent().unwrap().exists());
        }

        let blank = temp.path().join("blank/config.toml");
        fs::create_dir_all(blank.parent().unwrap()).unwrap();
        fs::write(&blank, b" \n").unwrap();
        let before = fs::read(&blank).unwrap();
        let mut form = SetupForm::new();
        assert_eq!(press(&mut form, KeyCode::Char('c')), SetupAction::Continue);
        assert_eq!(
            form.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL), 8),
            SetupAction::Cancel
        );
        assert_eq!(fs::read(&blank).unwrap(), before);
    }

    #[test]
    fn live_setup_key_dispatch_cancels_without_saving_or_creating_directories() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("new/config/config.toml");
        let startup = startup_config(Some(&path), true).unwrap();
        let StartupConfig::Setup { file_state, .. } = startup else {
            panic!("missing config must start setup");
        };
        let mut form = SetupForm::new();

        assert_eq!(
            setup_key(&mut form, key(KeyCode::Esc), 8, &path, &file_state,).unwrap(),
            SetupProgress::Cancelled
        );
        assert!(!path.exists());
        assert!(!path.parent().unwrap().exists());

        let blank = temp.path().join("existing/blank.toml");
        fs::create_dir_all(blank.parent().unwrap()).unwrap();
        fs::write(&blank, b" \n\t").unwrap();
        let before = fs::read(&blank).unwrap();
        let startup = startup_config(Some(&blank), true).unwrap();
        let StartupConfig::Setup { file_state, .. } = startup else {
            panic!("whitespace-only config must start setup");
        };
        let mut form = SetupForm::new();
        assert_eq!(
            setup_key(
                &mut form,
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                8,
                &blank,
                &file_state,
            )
            .unwrap(),
            SetupProgress::Cancelled
        );
        assert_eq!(fs::read(&blank).unwrap(), before);
    }

    #[test]
    fn invalid_paths_are_reported_in_the_form_and_empty_selection_is_required() {
        let mut form = SetupForm::new();
        for _ in 0.."~/skills".chars().count() {
            press(&mut form, KeyCode::Backspace);
        }
        type_text(&mut form, "relative/path");
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);
        assert!(form.error.as_deref().unwrap().contains("must be absolute"));
        assert_eq!(form.step, SetupStep::ImportedSkillsFolder);
    }

    #[test]
    fn invalid_imported_skills_folder_error_is_visible() {
        let mut form = SetupForm::new();
        for _ in 0.."~/skills".chars().count() {
            press(&mut form, KeyCode::Backspace);
        }
        type_text(&mut form, "relative/path");
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);

        let backend = TestBackend::new(80, 12);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("Setup error:"));
        assert!(rendered.contains("skills.import_dir"));
        assert!(rendered.contains("must be absolute"));
    }

    #[test]
    fn invalid_extra_repository_folder_error_is_visible() {
        let mut form = SetupForm::new();
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);
        type_text(&mut form, "relative/path");
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);

        let backend = TestBackend::new(80, 12);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("Setup error:"));
        assert!(rendered.contains("skills.additional_scan_dirs[0]"));
        assert!(rendered.contains("must be absolute"));
    }

    #[test]
    fn save_preserves_a_meaningful_concurrent_edit_and_missing_file_race() {
        let temp = TempDir::new().unwrap();
        let config = Config::default_config();

        let blank_path = temp.path().join("blank.toml");
        fs::write(&blank_path, b" \n").unwrap();
        fs::write(&blank_path, b"[skills]\ncentral_dir = '~/changed'\n").unwrap();
        assert!(
            save_config(
                &blank_path,
                &ConfigFileState::Blank(b" \n".to_vec()),
                &config
            )
            .is_err()
        );
        assert_eq!(
            fs::read(&blank_path).unwrap(),
            b"[skills]\ncentral_dir = '~/changed'\n"
        );

        let missing_path = temp.path().join("appeared.toml");
        fs::write(&missing_path, b"concurrent config").unwrap();
        assert!(save_config(&missing_path, &ConfigFileState::Missing, &config).is_err());
        assert_eq!(fs::read(&missing_path).unwrap(), b"concurrent config");
    }

    #[test]
    fn save_failure_is_reported_without_replacing_the_blocking_file() {
        let temp = TempDir::new().unwrap();
        let parent = temp.path().join("not-a-directory");
        fs::write(&parent, b"keep").unwrap();
        let path = parent.join("config.toml");
        assert!(save_config(&path, &ConfigFileState::Missing, &Config::default_config()).is_err());
        assert_eq!(fs::read(parent).unwrap(), b"keep");
    }

    #[test]
    fn short_terminal_renders_scrolled_harness_rows() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        let visible_rows = form.visible_agent_rows(60, 8);
        for _ in 0..AGENT_CATALOG.len() - 1 {
            form.handle_key(key(KeyCode::Down), visible_rows);
        }
        assert!(form.agent_scroll > 0);

        let backend = TestBackend::new(60, 8);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains(AGENT_CATALOG.last().unwrap().display_name));
    }

    #[test]
    fn eighty_column_setup_keeps_wrapped_text_and_the_editable_tail_visible() {
        let mut form = SetupForm::new();
        for _ in 0.."~/skills".chars().count() {
            press(&mut form, KeyCode::Backspace);
        }
        type_text(
            &mut form,
            "/tmp/a-very-long-browser-skills-folder-name-that-keeps-going-until-it-exceeds-eighty-columns-and-shows-the-editable-tail",
        );

        let backend = TestBackend::new(80, 8);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("editable-tail"));
        assert!(rendered.contains("▏"));
    }

    #[test]
    fn eighty_column_agent_view_keeps_validation_errors_readable() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);

        let backend = TestBackend::new(80, 10);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("Setup error: select at least one agent"));
    }

    #[test]
    fn resizing_the_agent_list_keeps_the_selected_row_visible() {
        let mut form = SetupForm::new();
        enter_agents(&mut form);
        let tall_rows = form.visible_agent_rows(80, 24);
        for _ in 0..15 {
            form.handle_key(key(KeyCode::Down), tall_rows);
        }

        let backend = TestBackend::new(80, 8);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains(AGENT_CATALOG[form.selected_agent].display_name));
        assert!(rendered.contains("Enter Save / Finish"));
    }

    #[test]
    fn resize_to_eighty_by_eight_keeps_long_path_summary_error_and_agent_row_visible() {
        let mut form = SetupForm::new();
        form.central_dir = format!("~/browser/{}", "imported-skills/".repeat(6));
        form.scan_parent_dirs = format!("~/projects/{}", "repository-folder/".repeat(6));
        enter_agents(&mut form);

        let tall_rows = form.visible_agent_rows(80, 24);
        for _ in 0..12 {
            form.handle_key(key(KeyCode::Down), tall_rows);
        }
        assert_eq!(press(&mut form, KeyCode::Enter), SetupAction::Continue);
        assert!(form.header_lines(80, 24).iter().any(|line| {
            line.spans
                .iter()
                .any(|span| span.content.contains(&form.central_dir))
        }));

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();
        terminal.backend_mut().resize(80, 8);
        terminal
            .resize(ratatui::layout::Rect::new(0, 0, 80, 8))
            .unwrap();
        terminal.draw(|frame| form.render(frame)).unwrap();

        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("Setup error: select at least one agent"));
        assert!(rendered.contains(AGENT_CATALOG[form.selected_agent].display_name));
    }
}
