use std::fs;
use std::path::PathBuf;

use crate::domain::{ConnectionKind, InventoryRow, Scope};
use crate::inventory::{self, AgentTarget};

pub fn render_inventory(rows: &[InventoryRow], configured_agents: &[AgentTarget]) -> String {
    if rows.is_empty() {
        return "No skills found.".to_string();
    }

    let agents = configured_agents
        .iter()
        .filter(|agent| agent.enabled)
        .collect::<Vec<_>>();

    let skill_width = rows
        .iter()
        .map(|row| skill_display(row).len())
        .max()
        .unwrap_or(24)
        .max(24);
    let source_width = rows
        .iter()
        .map(|row| source_display(row).len())
        .max()
        .unwrap_or(14)
        .max(14);
    let scope_width = rows
        .iter()
        .map(|row| scope_display(row).len())
        .max()
        .unwrap_or(8)
        .max(8);
    let connection_width = rows
        .iter()
        .map(|row| connection_display(row).len())
        .max()
        .unwrap_or(10)
        .max(10);

    let mut widths = vec![skill_width, source_width];
    widths.extend(agents.iter().map(|agent| agent.display_name.len().max(7)));
    widths.extend([scope_width, connection_width]);

    let mut header = vec!["SKILL".to_string(), "SOURCE".to_string()];
    header.extend(agents.iter().map(|agent| agent.display_name.clone()));
    header.extend(["SCOPE".to_string(), "CONNECTION".to_string()]);

    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(format_columns(&header, &widths));

    for row in rows {
        let mut values = vec![skill_display(row), source_display(row)];
        values.extend(
            agents
                .iter()
                .map(|agent| exposure_mark(row, &agent.agent_id).to_string()),
        );
        values.extend([
            scope_display(row).to_string(),
            connection_display(row).to_string(),
        ]);
        lines.push(format_columns(&values, &widths));
    }

    lines.join("\n")
}

fn format_columns(values: &[String], widths: &[usize]) -> String {
    values
        .iter()
        .zip(widths)
        .map(|(value, width)| format!("{value:<width$}"))
        .collect::<Vec<_>>()
        .join("  ")
}

fn skill_display(row: &InventoryRow) -> String {
    match row.disambiguation_index {
        Some(index) => format!("({index}) {}", row.skill_id),
        None => row.skill_id.to_string(),
    }
}

fn source_display(row: &InventoryRow) -> String {
    let source = source_path(row)
        .map(|path| path.display().to_string())
        .or_else(|| {
            row.source
                .repo_path
                .as_ref()
                .map(|path| path.display().to_string())
        })
        .or_else(|| row.source.repo_name.clone())
        .unwrap_or_else(|| "unknown".to_string());

    if row.scope == Scope::ProjectLocal
        && let Some(project_root) = row
            .exposures
            .first()
            .and_then(|exposure| inventory::project_root_from_exposure_path(&exposure.path))
        && !source.starts_with(&project_root.display().to_string())
    {
        return format!("{source} (project: {})", project_root.display());
    }

    source
}

fn exposure_mark(row: &InventoryRow, agent_id: &str) -> &'static str {
    if row.exposures.iter().any(|exposure| {
        exposure.agent_id.0 == agent_id && exposure.connection != ConnectionKind::Broken
    }) {
        "✓"
    } else {
        "-"
    }
}

fn scope_display(row: &InventoryRow) -> &'static str {
    if row.exposures.is_empty() {
        "unknown"
    } else {
        match row.scope {
            Scope::Global => "global",
            Scope::ProjectLocal => "project-local",
        }
    }
}

fn connection_display(row: &InventoryRow) -> &'static str {
    match primary_connection(row) {
        Some(ConnectionKind::Broken) => "broken",
        Some(ConnectionKind::Symlink) => "symlink",
        Some(ConnectionKind::PhysicalCopy) => "physical",
        Some(ConnectionKind::Missing) => "missing",
        Some(ConnectionKind::Unknown) | None => "unknown",
    }
}

fn primary_connection(row: &InventoryRow) -> Option<ConnectionKind> {
    row.exposures
        .iter()
        .map(|exposure| exposure.connection)
        .max_by_key(|connection| match connection {
            ConnectionKind::Broken => 5,
            ConnectionKind::Symlink => 4,
            ConnectionKind::PhysicalCopy => 3,
            ConnectionKind::Missing => 2,
            ConnectionKind::Unknown => 1,
        })
}

fn source_path(row: &InventoryRow) -> Option<PathBuf> {
    let exposure = row.exposures.first()?;
    if exposure.connection == ConnectionKind::Symlink {
        return fs::canonicalize(&exposure.path)
            .ok()
            .or_else(|| Some(exposure.path.clone()));
    }
    Some(exposure.path.clone())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::constants::{AGENT_ID_CODEX, AGENT_ID_COPILOT};
    use crate::domain::{AgentId, SkillExposure, SkillId, SkillSource};
    use crate::inventory::AgentTarget;

    use super::*;

    #[test]
    fn duplicate_rows_include_source_path_context() {
        let rows = vec![
            InventoryRow {
                skill_id: SkillId {
                    namespace: "repo-a".to_string(),
                    name: "docs".to_string(),
                },
                source: SkillSource {
                    repo_name: Some("repo-a".to_string()),
                    repo_path: Some(PathBuf::from("/tmp/repo-a-one")),
                    remote_url: None,
                },
                scope: Scope::ProjectLocal,
                exposures: vec![SkillExposure {
                    agent_id: AgentId(AGENT_ID_CODEX.to_string()),
                    path: PathBuf::from("/tmp/repo-a-one/docs"),
                    connection: ConnectionKind::Symlink,
                }],
                disambiguation_index: Some(1),
            },
            InventoryRow {
                skill_id: SkillId {
                    namespace: "repo-a".to_string(),
                    name: "docs".to_string(),
                },
                source: SkillSource {
                    repo_name: Some("repo-a".to_string()),
                    repo_path: Some(PathBuf::from("/tmp/repo-a-two")),
                    remote_url: None,
                },
                scope: Scope::ProjectLocal,
                exposures: vec![SkillExposure {
                    agent_id: AgentId(AGENT_ID_COPILOT.to_string()),
                    path: PathBuf::from("/tmp/repo-a-two/docs"),
                    connection: ConnectionKind::Symlink,
                }],
                disambiguation_index: Some(2),
            },
        ];

        let output = render_inventory(&rows, &[]);

        assert!(output.contains("(1) repo-a/docs"), "{output}");
        assert!(output.contains("/tmp/repo-a-one"), "{output}");
        assert!(output.contains("(2) repo-a/docs"), "{output}");
        assert!(output.contains("/tmp/repo-a-two"), "{output}");
    }

    #[test]
    fn project_local_physical_source_includes_project_path() {
        let rows = vec![InventoryRow {
            skill_id: SkillId {
                namespace: "analystloop".to_string(),
                name: "adx-intake".to_string(),
            },
            source: SkillSource {
                repo_name: Some("analystloop".to_string()),
                repo_path: Some(PathBuf::from("/Users/alice/pgit/analystloop")),
                remote_url: None,
            },
            scope: Scope::ProjectLocal,
            exposures: vec![
                SkillExposure {
                    agent_id: AgentId(AGENT_ID_CODEX.to_string()),
                    path: PathBuf::from("/Users/alice/pgit/analystloop/.agents/skills/adx-intake"),
                    connection: ConnectionKind::PhysicalCopy,
                },
                SkillExposure {
                    agent_id: AgentId(AGENT_ID_COPILOT.to_string()),
                    path: PathBuf::from("/Users/alice/pgit/analystloop/.agents/skills/adx-intake"),
                    connection: ConnectionKind::PhysicalCopy,
                },
            ],
            disambiguation_index: None,
        }];

        let output = render_inventory(&rows, &[]);

        assert!(
            output.contains("/Users/alice/pgit/analystloop/.agents/skills/adx-intake"),
            "{output}"
        );
        assert!(output.contains("project-local"), "{output}");
    }

    #[test]
    fn configured_agents_render_by_display_name_and_match_exposure_id() {
        let row = InventoryRow {
            skill_id: SkillId {
                namespace: "repo".to_string(),
                name: "skill".to_string(),
            },
            source: SkillSource {
                repo_name: Some("repo".to_string()),
                repo_path: None,
                remote_url: None,
            },
            scope: Scope::Global,
            exposures: vec![SkillExposure {
                agent_id: AgentId("some_new_agent".to_string()),
                path: PathBuf::from("/target/skill"),
                connection: ConnectionKind::Symlink,
            }],
            disambiguation_index: None,
        };
        let agents = vec![AgentTarget {
            agent_id: "some_new_agent".to_string(),
            display_name: "Some New Agent".to_string(),
            global_dir: None,
            shared_target_dirs: vec![],
            enabled: true,
        }];

        let output = render_inventory(&[row], &agents);
        let mut lines = output.lines();
        let header = lines.next().unwrap();
        let row = lines.next().unwrap();
        assert_eq!(header.find("Some New Agent"), row.find('✓'), "{output}");
        assert!(!output.contains("CLAUDE"), "{output}");
    }
}
