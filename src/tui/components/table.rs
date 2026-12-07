use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};

use crate::domain::{ConnectionKind, InventoryRow, Scope};
use crate::inventory::AgentTarget;
use crate::tui::source_table::{SourceTable, SourceTableRow};
use crate::tui::theme::Theme;
use crate::tui::unified_list::UnifiedListRow;

const MAX_VISIBLE_AGENT_COLUMNS: usize = 4;
const MIN_SKILL_COLUMN_WIDTH: u16 = 18;
const MAX_SKILL_COLUMN_WIDTH: u16 = 57;
const MIN_SOURCE_COLUMN_WIDTH: u16 = 12;
const MAX_SOURCE_COLUMN_WIDTH: u16 = 24;
const MIN_AGENT_COLUMN_WIDTH: u16 = 8;
const MAX_AGENT_COLUMN_WIDTH: u16 = 18;
const LIST_SCOPE_COLUMN_WIDTH: u16 = 13;
const LIST_CONNECTION_COLUMN_WIDTH: u16 = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentColumnLayout {
    pub agent_indices: Vec<usize>,
    pub agent_widths: Vec<u16>,
    pub skill_width: u16,
    pub source_width: u16,
    pub page: usize,
    pub page_count: usize,
}

pub fn agent_column_layout(
    terminal_width: u16,
    agents: &[AgentTarget],
    requested_page: usize,
) -> AgentColumnLayout {
    let enabled_indices = agents
        .iter()
        .enumerate()
        .filter_map(|(index, agent)| agent.enabled.then_some(index))
        .collect::<Vec<_>>();
    let max_count = enabled_indices.len().min(MAX_VISIBLE_AGENT_COLUMNS);
    let inner_width = terminal_width.saturating_sub(2);
    let fixed_width = MIN_SKILL_COLUMN_WIDTH
        + MIN_SOURCE_COLUMN_WIDTH
        + LIST_SCOPE_COLUMN_WIDTH
        + LIST_CONNECTION_COLUMN_WIDTH;
    let count = (1..=max_count)
        .rev()
        .find(|count| {
            fixed_width + MAX_AGENT_COLUMN_WIDTH * *count as u16 + (*count + 3) as u16
                <= inner_width
        })
        .or_else(|| {
            let one_agent_minimum = 6
                + 6
                + LIST_SCOPE_COLUMN_WIDTH
                + LIST_CONNECTION_COLUMN_WIDTH
                + MIN_AGENT_COLUMN_WIDTH
                + 4;
            (max_count > 0 && inner_width >= one_agent_minimum).then_some(1)
        })
        .unwrap_or(0);
    let page_count = if count == 0 {
        0
    } else {
        enabled_indices.len().div_ceil(count)
    };
    let page = requested_page.min(page_count.saturating_sub(1));
    let start = page * count;
    let agent_indices = enabled_indices
        .iter()
        .skip(start)
        .take(count)
        .copied()
        .collect::<Vec<_>>();
    let agent_widths = agent_indices
        .iter()
        .map(|index| {
            Line::from(agents[*index].display_name.as_str())
                .width()
                .clamp(
                    usize::from(MIN_AGENT_COLUMN_WIDTH),
                    usize::from(MAX_AGENT_COLUMN_WIDTH),
                ) as u16
        })
        .collect::<Vec<_>>();

    let gaps = (agent_indices.len() + 3) as u16;
    let fixed_without_skill_source = LIST_SCOPE_COLUMN_WIDTH
        + LIST_CONNECTION_COLUMN_WIDTH
        + gaps
        + agent_widths.iter().sum::<u16>();
    let skill_source_width = inner_width.saturating_sub(fixed_without_skill_source);
    let (skill_width, source_width) =
        if skill_source_width >= MIN_SKILL_COLUMN_WIDTH + MIN_SOURCE_COLUMN_WIDTH {
            let skill = (skill_source_width - MIN_SOURCE_COLUMN_WIDTH).min(MAX_SKILL_COLUMN_WIDTH);
            let source = (skill_source_width - skill).min(MAX_SOURCE_COLUMN_WIDTH);
            (skill, source)
        } else {
            let skill = skill_source_width.saturating_sub(6);
            let source = skill_source_width.saturating_sub(skill);
            (skill, source)
        };

    AgentColumnLayout {
        agent_indices,
        agent_widths,
        skill_width,
        source_width,
        page,
        page_count,
    }
}

pub fn agent_page_indicator(
    terminal_width: u16,
    agents: &[AgentTarget],
    requested_page: usize,
) -> Option<String> {
    let layout = agent_column_layout(terminal_width, agents, requested_page);
    if layout.page_count <= 1 || layout.agent_indices.is_empty() {
        return None;
    }
    let enabled_count = agents.iter().filter(|agent| agent.enabled).count();
    let first = agents[..layout.agent_indices[0]]
        .iter()
        .filter(|agent| agent.enabled)
        .count()
        + 1;
    let last = (first + layout.agent_indices.len() - 1).min(enabled_count);
    let range = if first == last {
        first.to_string()
    } else {
        format!("{first}-{last}")
    };
    Some(format!("agents {range}/{enabled_count}"))
}

fn fit_agent_header(display_name: &str, width: u16) -> String {
    let width = usize::from(width);
    if Line::from(display_name).width() <= width {
        return display_name.to_string();
    }
    let mut shortened = String::new();
    for character in display_name.chars() {
        if Line::from(format!("{shortened}{character}…")).width() > width {
            break;
        }
        shortened.push(character);
    }
    shortened.push('…');
    shortened
}

/// Render inventory rows as a table in the given area.
pub fn render_inventory_table(
    frame: &mut Frame,
    area: Rect,
    rows: &[InventoryRow],
    source_table: &SourceTable,
) {
    let rows = rows
        .iter()
        .cloned()
        .map(UnifiedListRow::Exposed)
        .collect::<Vec<_>>();
    render_unified_inventory_table(frame, area, &rows, source_table, &[], &[], 0);
}

pub fn render_unified_inventory_table(
    frame: &mut Frame,
    area: Rect,
    rows: &[UnifiedListRow],
    source_table: &SourceTable,
    catalog: &[crate::scanner::ScanResult],
    agents: &[AgentTarget],
    agent_page: usize,
) {
    if rows.is_empty() {
        render_empty(frame, area, " Inventory ", "No skills found.");
        return;
    }

    let column_layout = agent_column_layout(area.width, agents, agent_page);
    let page_indicator = agent_page_indicator(area.width, agents, agent_page);
    let title = page_indicator
        .map(|indicator| format!(" Inventory · {indicator} "))
        .unwrap_or_else(|| " Inventory ".to_string());
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Theme::border())
        .title(title)
        .title_style(Theme::header())
        .style(Theme::default_style());
    let inner = block.inner(area);
    let visible_rows = usize::from(inner.height.saturating_sub(1)).max(1);
    let projected_rows = source_table.visible_rows();
    let (start, end) = source_table.viewport_indices(visible_rows);

    let display_rows = projected_rows[start..end]
        .iter()
        .enumerate()
        .filter_map(|(offset, projected_row)| {
            let index = start + offset;
            let selected = source_table.selected_index() == Some(index);
            if let SourceTableRow::Group {
                key,
                name,
                context,
                count,
                expanded,
                ..
            } = projected_row
            {
                let broken = source_table
                    .groups()
                    .iter()
                    .find(|group| &group.key == key)
                    .is_some_and(|group| {
                        group.items.iter().any(|item| match rows.get(item.item) {
                            Some(UnifiedListRow::Exposed(row)) => row.is_broken(),
                            _ => false,
                        })
                    });
                let label = group_cell_label(*expanded, name, context);
                let label = if broken {
                    Line::from(vec![
                        Span::styled("! ", Style::default().fg(Color::Red)),
                        Span::raw(label),
                    ])
                } else {
                    Line::from(label)
                };
                let mut cells = vec![Cell::from(label), Cell::from(skill_count_label(*count))];
                cells.extend((0..column_layout.agent_indices.len() + 2).map(|_| Cell::from("")));
                return Some(
                    Row::new(cells)
                        .height(projected_row.rendered_height() as u16)
                        .style(row_style(selected)),
                );
            }

            let SourceTableRow::Item {
                item,
                skill_name,
                display_path,
                checked,
                ..
            } = projected_row
            else {
                return None;
            };
            let table_row = match rows.get(*item)? {
                UnifiedListRow::Exposed(row) => {
                    let connections = row
                        .exposures
                        .iter()
                        .map(|exposure| connection_label(exposure.connection))
                        .collect::<Vec<_>>()
                        .join(",");
                    let exposure_mark = |agent_id: &str| {
                        if row.exposures.iter().any(|exposure| {
                            exposure.agent_id.0 == agent_id
                                && exposure.connection != ConnectionKind::Broken
                        }) {
                            "✓"
                        } else {
                            "-"
                        }
                    };
                    let check = if *checked { "[x]" } else { "[ ]" };
                    let mut cells = vec![
                        Cell::from(format!("  {check} {skill_name}")),
                        Cell::from(display_path.clone()),
                    ];
                    cells.extend(
                        column_layout
                            .agent_indices
                            .iter()
                            .map(|index| Cell::from(exposure_mark(&agents[*index].agent_id))),
                    );
                    cells.extend([
                        Cell::from(scope_label(row.scope)),
                        Cell::from(if row.is_broken() {
                            crate::broken::connection_label(row, catalog).to_string()
                        } else if connections.is_empty() {
                            "-".to_string()
                        } else {
                            connections
                        }),
                    ]);
                    Row::new(cells)
                }
                UnifiedListRow::Discovered(_) => {
                    let check = if *checked { "[x]" } else { "[ ]" };
                    let mut cells = vec![
                        Cell::from(format!("  {check} {skill_name}")),
                        Cell::from(display_path.clone()),
                    ];
                    cells.extend(column_layout.agent_indices.iter().map(|_| Cell::from("-")));
                    cells.extend([Cell::from("-"), Cell::from("not exposed")]);
                    Row::new(cells)
                }
            };
            let broken =
                matches!(rows.get(*item), Some(UnifiedListRow::Exposed(r)) if r.is_broken());
            Some(if broken {
                table_row.style(row_style(selected).fg(Color::Red))
            } else if selected {
                table_row.style(Theme::selected())
            } else {
                table_row.style(Theme::default_style())
            })
        })
        .collect::<Vec<_>>();

    let mut constraints = vec![
        Constraint::Length(column_layout.skill_width),
        Constraint::Length(column_layout.source_width),
    ];
    constraints.extend(
        column_layout
            .agent_widths
            .iter()
            .copied()
            .map(Constraint::Length),
    );
    constraints.extend([
        Constraint::Length(LIST_SCOPE_COLUMN_WIDTH),
        Constraint::Min(LIST_CONNECTION_COLUMN_WIDTH),
    ]);
    let mut headers = vec!["SKILL".to_string(), "SOURCE".to_string()];
    headers.extend(
        column_layout
            .agent_indices
            .iter()
            .enumerate()
            .map(|(index, agent)| {
                fit_agent_header(
                    &agents[*agent].display_name,
                    column_layout.agent_widths[index],
                )
            }),
    );
    headers.extend(["SCOPE".to_string(), "CONNECTION".to_string()]);

    let table = Table::new(display_rows, constraints)
        .header(Row::new(headers).style(Theme::header()))
        .block(block)
        .column_spacing(1)
        .style(Theme::default_style());

    frame.render_widget(table, area);

    let notice_x = inner
        .x
        .saturating_add(column_layout.skill_width)
        .saturating_add(1)
        .saturating_add(column_layout.source_width)
        .saturating_add(1);
    let notice_width = inner.x.saturating_add(inner.width).saturating_sub(notice_x);
    let mut row_y = inner.y.saturating_add(1);
    for projected_row in &projected_rows[start..end] {
        if matches!(
            projected_row,
            SourceTableRow::Group {
                repository_update: Some(_),
                ..
            }
        ) && notice_width > 0
        {
            frame.render_widget(
                Paragraph::new(repository_update_label()).style(Theme::success()),
                Rect {
                    x: notice_x,
                    y: row_y,
                    width: notice_width,
                    height: 1,
                },
            );
        }
        row_y = row_y.saturating_add(projected_row.rendered_height() as u16);
    }
}

fn render_empty(frame: &mut Frame, area: Rect, title: &str, message: &str) {
    frame.render_widget(
        Paragraph::new(message)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Theme::border())
                    .title(title)
                    .title_style(Theme::header())
                    .style(Theme::default_style()),
            )
            .style(Theme::muted()),
        area,
    );
}

fn group_label(expanded: bool, name: &str, context: &str) -> String {
    let marker = if expanded { "v" } else { ">" };
    if context.is_empty() || context == name {
        format!("{marker} {name}")
    } else {
        format!("{marker} {name} · {context}")
    }
}

fn group_cell_label(expanded: bool, name: &str, context: &str) -> String {
    group_label(expanded, name, context)
}

fn repository_update_label() -> &'static str {
    "An update is available. Press U."
}

fn skill_count_label(count: usize) -> String {
    if count == 1 {
        "1 skill".to_string()
    } else {
        format!("{count} skills")
    }
}

fn scope_label(scope: Scope) -> &'static str {
    match scope {
        Scope::Global => "global",
        Scope::ProjectLocal => "project-local",
    }
}

fn connection_label(connection: ConnectionKind) -> &'static str {
    match connection {
        ConnectionKind::Broken => "broken",
        ConnectionKind::Symlink => "symlink",
        ConnectionKind::PhysicalCopy => "copy",
        ConnectionKind::Missing => "missing",
        ConnectionKind::Unknown => "unknown",
    }
}

fn row_style(selected: bool) -> ratatui::style::Style {
    if selected {
        Theme::selected()
    } else {
        Theme::default_style()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::domain::{AgentId, SkillExposure, SkillId, SkillSource};
    use crate::git::{RepositoryCommit, RepositoryUpdate};
    use crate::inventory::AgentTarget;
    use crate::scanner::{ScanResult, SourceKind};
    use crate::tui::source_table::SourceGroupItem;
    use crate::tui::unified_list::UnifiedListRow;

    fn rendered_lines(terminal: &Terminal<TestBackend>) -> Vec<String> {
        let buffer = terminal.backend().buffer();
        (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect()
    }

    fn test_agent(id: &str, display_name: &str) -> AgentTarget {
        AgentTarget {
            agent_id: id.to_string(),
            display_name: display_name.to_string(),
            global_dir: None,
            shared_target_dirs: vec![],
            enabled: true,
        }
    }

    fn test_inventory_row(agent_id: &str) -> InventoryRow {
        InventoryRow {
            skill_id: SkillId {
                namespace: "repo".to_string(),
                name: "skill".to_string(),
            },
            source: SkillSource {
                repo_name: Some("repo".to_string()),
                repo_path: Some(PathBuf::from("/repo")),
                remote_url: None,
            },
            scope: Scope::Global,
            exposures: vec![SkillExposure {
                agent_id: AgentId(agent_id.to_string()),
                path: PathBuf::from("/skills/skill"),
                connection: ConnectionKind::Symlink,
            }],
            disambiguation_index: None,
        }
    }

    fn render_agents(width: u16, agents: &[AgentTarget], page: usize) -> Vec<String> {
        let layout = agent_column_layout(width, agents, page);
        let agent_id = layout
            .agent_indices
            .first()
            .map(|index| agents[*index].agent_id.as_str())
            .unwrap_or("none");
        let rows = vec![UnifiedListRow::Exposed(test_inventory_row(agent_id))];
        let mut source_table = SourceTable::new(vec![SourceGroupItem {
            item: 0,
            skill_name: "skill".to_string(),
            skill_path: PathBuf::from("/repo/skill"),
            repo_name: Some("repo".to_string()),
            repo_path: Some(PathBuf::from("/repo")),
            relative_path: Some(PathBuf::from("skill")),
            allow_repository_update: true,
        }]);
        source_table.move_right(10);
        source_table.move_right(10);
        let mut terminal = Terminal::new(TestBackend::new(width, 8)).unwrap();
        terminal
            .draw(|frame| {
                render_unified_inventory_table(
                    frame,
                    frame.area(),
                    &rows,
                    &source_table,
                    &[],
                    agents,
                    page,
                )
            })
            .unwrap();
        rendered_lines(&terminal)
    }

    #[test]
    fn responsive_agent_columns_handle_zero_one_four_and_five_agents() {
        let zero = agent_column_layout(80, &[], 0);
        assert!(zero.agent_indices.is_empty());
        assert_eq!(zero.page_count, 0);

        let one = vec![test_agent("one", "One")];
        assert_eq!(agent_column_layout(80, &one, 0).agent_indices, vec![0]);

        let four = (0..4)
            .map(|index| test_agent(&format!("agent-{index}"), &format!("Agent {index}")))
            .collect::<Vec<_>>();
        assert_eq!(agent_column_layout(140, &four, 0).agent_indices.len(), 4);

        let five = (0..5)
            .map(|index| {
                test_agent(
                    &format!("agent-{index}"),
                    &format!("A long harness name {index}"),
                )
            })
            .collect::<Vec<_>>();
        let narrow = agent_column_layout(80, &five, 0);
        assert_eq!(narrow.agent_indices.len(), 1);
        assert_eq!(narrow.page_count, 5);
        assert_eq!(narrow.agent_widths[0], MAX_AGENT_COLUMN_WIDTH);
        assert_eq!(agent_column_layout(140, &five, 0).agent_indices.len(), 4);
        assert_eq!(agent_column_layout(80, &five, 4).agent_indices, vec![4]);
        assert_eq!(agent_column_layout(140, &five, 1).agent_indices, vec![4]);
        assert_eq!(
            agent_page_indicator(140, &five, 1).as_deref(),
            Some("agents 5/5")
        );

        let mut with_disabled_gaps = Vec::new();
        for index in 0..5 {
            with_disabled_gaps.push(test_agent(
                &format!("enabled-{index}"),
                &format!("Enabled {index}"),
            ));
            let mut disabled = test_agent("disabled", "Disabled");
            disabled.enabled = false;
            with_disabled_gaps.push(disabled);
        }
        assert_eq!(
            agent_page_indicator(80, &with_disabled_gaps, 4).as_deref(),
            Some("agents 5/5")
        );
        assert_eq!(
            agent_page_indicator(140, &with_disabled_gaps, 1).as_deref(),
            Some("agents 5/5")
        );
    }

    #[test]
    fn responsive_agent_columns_render_long_names_marks_and_page_indicator_without_overlap() {
        let agents = (0..5)
            .map(|index| {
                test_agent(
                    &format!("agent-{index}"),
                    &format!("A long harness name {index}"),
                )
            })
            .collect::<Vec<_>>();

        let narrow_lines = render_agents(80, &agents, 4);
        let narrow = narrow_lines.join("\n");
        assert!(narrow.contains("agents 5/5"), "{narrow}");
        assert!(narrow.contains("global"), "{narrow}");
        assert!(narrow.contains("symlink"), "{narrow}");
        let header = narrow_lines
            .iter()
            .find(|line| line.contains("A long harness"))
            .expect("harness header renders");
        let row = narrow_lines
            .iter()
            .find(|line| line.contains("[ ] skill"))
            .expect("inventory row renders");
        assert_eq!(header.find("A long harness"), row.find('✓'), "{narrow}");

        let wide_lines = render_agents(140, &agents, 1);
        let wide = wide_lines.join("\n");
        assert!(wide.contains("agents 5/5"), "{wide}");
        assert!(wide.contains("A long harness na…"), "{wide}");
        let wide_header = wide_lines
            .iter()
            .find(|line| line.contains("A long harness na…"))
            .expect("bounded harness header renders");
        let wide_row = wide_lines
            .iter()
            .find(|line| line.contains("[ ] skill"))
            .expect("inventory row renders");
        assert_eq!(wide_header.find("A long harness na…"), wide_row.find('✓'));
    }

    #[test]
    fn zero_agent_table_omits_harness_columns() {
        let lines = render_agents(80, &[], 0);
        let output = lines.join("\n");
        assert!(output.contains("SKILL"), "{output}");
        assert!(output.contains("SOURCE"), "{output}");
        assert!(output.contains("CONNECTION"), "{output}");
        assert!(!output.contains("CLAUDE"), "{output}");
        assert!(!output.contains("agents 1/"), "{output}");
    }

    #[test]
    fn unicode_agent_names_are_sized_in_terminal_cells() {
        let agents = vec![test_agent("wide", "界界界界界界界界界界")];
        let layout = agent_column_layout(80, &agents, 0);
        assert_eq!(layout.agent_widths, vec![MAX_AGENT_COLUMN_WIDTH]);
        assert!(
            Line::from(agents[0].display_name.as_str()).width()
                > usize::from(layout.agent_widths[0])
        );
        assert!(
            Line::from(fit_agent_header(
                &agents[0].display_name,
                layout.agent_widths[0]
            ))
            .width()
                <= usize::from(layout.agent_widths[0])
        );
    }

    #[test]
    fn group_rows_include_marker_context_and_count() {
        assert_eq!(
            group_label(false, "skills", "pgit/skills"),
            "> skills · pgit/skills"
        );
        assert_eq!(
            group_label(true, "skills", "pgit/skills"),
            "v skills · pgit/skills"
        );
        assert_eq!(skill_count_label(1), "1 skill");
        assert_eq!(skill_count_label(2), "2 skills");
    }

    #[test]
    fn row_style_marks_selected_row() {
        assert_eq!(row_style(true), Theme::selected());
        assert_eq!(row_style(false), Theme::default_style());
    }

    #[test]
    fn repository_update_label_explains_the_u_action() {
        assert_eq!(
            repository_update_label(),
            "An update is available. Press U."
        );
    }

    #[test]
    fn list_table_renders_full_project_local_scope_label() {
        let rows = vec![InventoryRow {
            skill_id: SkillId {
                namespace: "project".to_string(),
                name: "adx-intake".to_string(),
            },
            source: SkillSource {
                repo_name: Some("project".to_string()),
                repo_path: Some(PathBuf::from("/workspace/project")),
                remote_url: None,
            },
            scope: Scope::ProjectLocal,
            exposures: vec![SkillExposure {
                agent_id: AgentId("codex".to_string()),
                path: PathBuf::from("/workspace/project/.agents/skills/adx-intake"),
                connection: ConnectionKind::PhysicalCopy,
            }],
            disambiguation_index: None,
        }];
        let mut source_table = SourceTable::new(vec![SourceGroupItem {
            item: 0,
            skill_name: "project/adx-intake".to_string(),
            skill_path: PathBuf::from("/workspace/project/.agents/skills/adx-intake"),
            repo_name: Some("project".to_string()),
            repo_path: Some(PathBuf::from("/workspace/project")),
            relative_path: Some(PathBuf::from(".agents/skills/adx-intake")),
            allow_repository_update: false,
        }]);
        source_table.move_right(10);
        let backend = TestBackend::new(140, 6);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| render_inventory_table(frame, frame.area(), &rows, &source_table))
            .unwrap();

        let output = rendered_lines(&terminal).join("\n");
        assert!(output.contains("project-local"), "{output}");
    }

    #[test]
    fn inventory_table_renders_all_headers_and_discovery_only_values() {
        let skill_path = PathBuf::from("/workspace/repository/discovered");
        let rows = vec![UnifiedListRow::Discovered(ScanResult {
            skill_id: "repository/discovered".to_string(),
            skill_path: skill_path.clone(),
            skill_relative_path: Some(PathBuf::from("discovered")),
            repo_name: Some("repository".to_string()),
            repo_path: Some(PathBuf::from("/workspace/repository")),
            remote_url: None,
            source_kind: SourceKind::CentralDir,
            disambiguation_index: None,
        })];
        let mut source_table = SourceTable::new(vec![SourceGroupItem {
            item: 0,
            skill_name: "discovered".to_string(),
            skill_path,
            repo_name: Some("repository".to_string()),
            repo_path: Some(PathBuf::from("/workspace/repository")),
            relative_path: Some(PathBuf::from("discovered")),
            allow_repository_update: true,
        }]);
        source_table.move_right(10);
        let agents = vec![test_agent("custom", "Custom Harness")];
        let backend = TestBackend::new(140, 6);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| {
                render_unified_inventory_table(
                    frame,
                    frame.area(),
                    &rows,
                    &source_table,
                    &[],
                    &agents,
                    0,
                )
            })
            .unwrap();

        let output = rendered_lines(&terminal).join("\n");
        for header in ["SKILL", "SOURCE", "Custom Harness", "SCOPE", "CONNECTION"] {
            assert!(output.contains(header), "{output}");
        }
        assert!(output.contains("not exposed"), "{output}");
        assert!(output.contains("[ ] discovered"), "{output}");
    }

    #[test]
    fn inventory_table_renders_repository_update_notice_on_group_row() {
        let rows = vec![UnifiedListRow::Discovered(ScanResult {
            skill_id: "repository/discovered".to_string(),
            skill_path: PathBuf::from("/workspace/repository/discovered"),
            skill_relative_path: Some(PathBuf::from("discovered")),
            repo_name: Some("repository".to_string()),
            repo_path: Some(PathBuf::from("/workspace/repository")),
            remote_url: Some("https://example.com/repository.git".to_string()),
            source_kind: SourceKind::CentralDir,
            disambiguation_index: None,
        })];
        let mut source_table = SourceTable::new(vec![SourceGroupItem {
            item: 0,
            skill_name: "discovered".to_string(),
            skill_path: PathBuf::from("/workspace/repository/discovered"),
            repo_name: Some("repository".to_string()),
            repo_path: Some(PathBuf::from("/workspace/repository")),
            relative_path: Some(PathBuf::from("discovered")),
            allow_repository_update: true,
        }]);
        source_table.set_repository_updates(&[RepositoryUpdate {
            repo_path: PathBuf::from("/workspace/repository"),
            commits: vec![RepositoryCommit {
                id: "abc1234".to_string(),
                subject: "Add a skill".to_string(),
            }],
        }]);
        assert!(source_table.groups()[0].repository_update.is_some());
        let backend = TestBackend::new(140, 8);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| {
                render_unified_inventory_table(
                    frame,
                    frame.area(),
                    &rows,
                    &source_table,
                    &[],
                    &[],
                    0,
                )
            })
            .unwrap();

        let output = rendered_lines(&terminal).join("\n");
        assert!(
            output.contains("An update is available. Press U."),
            "{output}"
        );

        let notice_line = rendered_lines(&terminal)
            .into_iter()
            .find(|line| line.contains("An update is available. Press U."))
            .expect("update notice is rendered");
        assert!(notice_line.contains("> repository"), "{notice_line}");
        assert!(notice_line.contains("1 skill"), "{notice_line}");

        let buffer = terminal.backend().buffer();
        let notice_x = (0..buffer.area.width)
            .find(|&x| buffer[(x, 2)].symbol() == "A")
            .expect("notice begins on the group row");
        assert_eq!(buffer[(notice_x, 2)].fg, Theme::SUCCESS);
    }

    #[test]
    fn inventory_table_renders_the_selected_later_update_group_in_the_viewport() {
        let rows = vec![
            UnifiedListRow::Discovered(ScanResult {
                skill_id: "first/discovered".to_string(),
                skill_path: PathBuf::from("/workspace/first/discovered"),
                skill_relative_path: Some(PathBuf::from("discovered")),
                repo_name: Some("first".to_string()),
                repo_path: Some(PathBuf::from("/workspace/first")),
                remote_url: Some("https://example.com/first.git".to_string()),
                source_kind: SourceKind::CentralDir,
                disambiguation_index: None,
            }),
            UnifiedListRow::Discovered(ScanResult {
                skill_id: "second/discovered".to_string(),
                skill_path: PathBuf::from("/workspace/second/discovered"),
                skill_relative_path: Some(PathBuf::from("discovered")),
                repo_name: Some("second".to_string()),
                repo_path: Some(PathBuf::from("/workspace/second")),
                remote_url: Some("https://example.com/second.git".to_string()),
                source_kind: SourceKind::CentralDir,
                disambiguation_index: None,
            }),
        ];
        let mut source_table = SourceTable::new(vec![
            SourceGroupItem {
                item: 0,
                skill_name: "first".to_string(),
                skill_path: PathBuf::from("/workspace/first/discovered"),
                repo_name: Some("first".to_string()),
                repo_path: Some(PathBuf::from("/workspace/first")),
                relative_path: Some(PathBuf::from("discovered")),
                allow_repository_update: true,
            },
            SourceGroupItem {
                item: 1,
                skill_name: "second".to_string(),
                skill_path: PathBuf::from("/workspace/second/discovered"),
                repo_name: Some("second".to_string()),
                repo_path: Some(PathBuf::from("/workspace/second")),
                relative_path: Some(PathBuf::from("discovered")),
                allow_repository_update: true,
            },
        ]);
        source_table.set_repository_updates(&[
            RepositoryUpdate {
                repo_path: PathBuf::from("/workspace/first"),
                commits: vec![RepositoryCommit {
                    id: "first123".to_string(),
                    subject: "First update".to_string(),
                }],
            },
            RepositoryUpdate {
                repo_path: PathBuf::from("/workspace/second"),
                commits: vec![RepositoryCommit {
                    id: "second12".to_string(),
                    subject: "Second update".to_string(),
                }],
            },
        ]);
        source_table.move_down(3);
        let backend = TestBackend::new(140, 8);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| {
                render_unified_inventory_table(
                    frame,
                    frame.area(),
                    &rows,
                    &source_table,
                    &[],
                    &[],
                    0,
                )
            })
            .unwrap();

        let output = rendered_lines(&terminal).join("\n");
        assert!(output.contains("> second"), "{output}");
        assert!(
            output.contains("An update is available. Press U."),
            "{output}"
        );
    }
}
