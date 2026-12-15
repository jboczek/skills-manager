use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::constants::*;
use crate::domain::Scope;
use crate::inventory::AgentTarget;
use anyhow::Context;
use directories::{BaseDirs, ProjectDirs};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillsConfig {
    #[serde(rename = "import_dir")]
    pub central_dir: String,
    #[serde(default, rename = "additional_scan_dirs")]
    pub scan_parent_dirs: Vec<String>,
    #[serde(default = "default_max_scan_depth")]
    pub max_scan_depth: u32,
}

fn default_max_scan_depth() -> u32 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentConfig {
    pub display_name: String,
    #[serde(rename = "agent_skills_dir")]
    pub global_dir: String,
    #[serde(default, skip_serializing)]
    pub project_dir: Option<String>,
    pub enabled: bool,
    #[serde(default, rename = "shared_skills_dir_ids")]
    pub shared_target_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SharedTargetConfig {
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_dir: Option<String>,
    #[serde(default, skip_serializing)]
    pub project_dir: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub skills: SkillsConfig,
    pub agents: BTreeMap<String, AgentConfig>,
    pub shared_targets: BTreeMap<String, SharedTargetConfig>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ConfigOverrides {
    skills: SkillsOverrides,
    agents: BTreeMap<String, AgentOverrides>,
    shared_targets: BTreeMap<String, SharedTargetOverrides>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct SkillsOverrides {
    #[serde(rename = "import_dir")]
    central_dir: Option<String>,
    #[serde(rename = "additional_scan_dirs")]
    scan_parent_dirs: Option<Vec<String>>,
    max_scan_depth: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct AgentOverrides {
    display_name: Option<String>,
    #[serde(rename = "agent_skills_dir")]
    global_dir: Option<String>,
    project_dir: Option<String>,
    enabled: Option<bool>,
    #[serde(rename = "shared_skills_dir_ids")]
    shared_target_ids: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct SharedTargetOverrides {
    display_name: Option<String>,
    global_dir: Option<String>,
    project_dir: Option<String>,
    enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalContext {
    pub central_dir: PathBuf,
    pub scan_parent_dirs: Vec<PathBuf>,
    pub max_scan_depth: usize,
    pub agents: Vec<AgentTarget>,
    pub diagnostics: Vec<String>,
}

impl Config {
    pub fn default_config() -> Self {
        let agents = AGENT_CATALOG
            .iter()
            .map(|definition| {
                (
                    definition.id.to_string(),
                    AgentConfig {
                        display_name: definition.display_name.to_string(),
                        global_dir: definition.global_dir.to_string(),
                        project_dir: None,
                        enabled: definition.enabled_by_default,
                        shared_target_ids: definition
                            .shared_target_ids
                            .iter()
                            .map(|target_id| (*target_id).to_string())
                            .collect(),
                    },
                )
            })
            .collect();

        let mut shared_targets = BTreeMap::new();
        shared_targets.insert(
            SHARED_TARGET_AGENTS.to_string(),
            SharedTargetConfig {
                display_name: SHARED_TARGET_DISPLAY_NAME.to_string(),
                global_dir: Some(SHARED_TARGET_GLOBAL_DIR.to_string()),
                project_dir: None,
                enabled: true,
            },
        );

        Self {
            skills: SkillsConfig {
                central_dir: DEFAULT_SKILLS_CENTRAL_DIR.to_string(),
                scan_parent_dirs: vec![],
                max_scan_depth: 10,
            },
            agents,
            shared_targets,
        }
    }

    pub fn default_path() -> Option<PathBuf> {
        if let Some(path) =
            std::env::var_os("SKILLS_MANAGER_CONFIG").filter(|path| !path.is_empty())
        {
            return Some(PathBuf::from(path));
        }
        ProjectDirs::from("dev", "github", "skills-manager")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Parse config from a TOML string without filesystem access (useful in tests).
    pub fn parse(content: &str) -> anyhow::Result<Self> {
        let value: toml::Value =
            toml::from_str(content).map_err(|e| anyhow::anyhow!("config parse error: {e}"))?;
        if let Some(skills) = value.get("skills").and_then(toml::Value::as_table) {
            for old in ["central_dir", "scan_parent_dirs"] {
                if skills.contains_key(old) {
                    anyhow::bail!(
                        "obsolete configuration property skills.{old}; update your configuration"
                    );
                }
            }
        }
        if let Some(agents) = value.get("agents").and_then(toml::Value::as_table) {
            for (id, agent) in agents {
                if let Some(agent) = agent.as_table() {
                    for old in ["global_dir", "shared_target_ids"] {
                        if agent.contains_key(old) {
                            anyhow::bail!(
                                "obsolete configuration property agents.{id}.{old}; update your configuration"
                            );
                        }
                    }
                }
            }
        }
        let overrides: ConfigOverrides =
            toml::from_str(content).map_err(|e| anyhow::anyhow!("config parse error: {e}"))?;
        overrides.resolve(value.get("agents").is_some())
    }

    pub fn load_from(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config file: {}", path.display()))?;
        Self::parse(&content)
            .map_err(|e| anyhow::anyhow!("failed to parse {}: {}", path.display(), e))
    }

    pub fn to_toml(&self) -> anyhow::Result<String> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn resolve_global_context(&self) -> anyhow::Result<GlobalContext> {
        let diagnostics = Vec::new();
        let mut path_errors = Vec::new();

        let central_dir = resolve_active_path(
            "skills.import_dir",
            &self.skills.central_dir,
            &mut path_errors,
        );
        let scan_parent_dirs = self
            .skills
            .scan_parent_dirs
            .iter()
            .enumerate()
            .map(|(index, path)| {
                resolve_active_path(
                    &format!("skills.additional_scan_dirs[{index}]"),
                    path,
                    &mut path_errors,
                )
            })
            .collect::<Vec<_>>();
        let shared_target_paths = self
            .shared_targets
            .iter()
            .filter(|(_, target)| target.enabled)
            .filter_map(|(target_id, target)| {
                target.global_dir.as_deref().map(|path| {
                    (
                        target_id.clone(),
                        resolve_active_path(
                            &format!("shared_targets.{target_id}.global_dir"),
                            path,
                            &mut path_errors,
                        ),
                    )
                })
            })
            .collect::<BTreeMap<_, _>>();

        let agents = self
            .agents
            .iter()
            .map(|(agent_id, agent)| {
                let global_dir = resolve_active_path(
                    &format!("agents.{agent_id}.agent_skills_dir"),
                    &agent.global_dir,
                    &mut path_errors,
                );
                let shared_target_dirs = agent
                    .shared_target_ids
                    .iter()
                    .filter_map(|target_id| shared_target_paths.get(target_id))
                    .cloned()
                    .map(|path| (path, Scope::Global))
                    .collect();

                AgentTarget {
                    agent_id: agent_id.clone(),
                    display_name: agent.display_name.clone(),
                    global_dir: Some(global_dir),
                    shared_target_dirs,
                    enabled: agent.enabled,
                }
            })
            .collect();

        if !path_errors.is_empty() {
            let details = diagnostics
                .iter()
                .chain(path_errors.iter())
                .map(|message| format!("- {message}"))
                .collect::<Vec<_>>()
                .join("\n");
            anyhow::bail!("configuration validation failed:\n{details}");
        }

        Ok(GlobalContext {
            central_dir,
            scan_parent_dirs,
            max_scan_depth: self.skills.max_scan_depth as usize,
            agents,
            diagnostics,
        })
    }

    /// Write this config to `path`, creating parent directories as needed.
    /// Fails if the file already exists (use `create_new` semantics).
    pub fn write_new(&self, path: &Path) -> anyhow::Result<WriteOutcome> {
        Self::write_new_contents(path, &self.to_toml()?)
    }

    /// Write the small user-editable starter, or clear the file when forced for first-run setup.
    pub fn write_starter(path: &Path, force: bool) -> anyhow::Result<WriteOutcome> {
        if force {
            ensure_parent(path)?;
            std::fs::write(path, b"")
                .with_context(|| format!("failed to replace config: {}", path.display()))?;
            return Ok(WriteOutcome::Replaced);
        }
        Self::write_new_contents(path, &Self::starter_toml())
    }

    fn starter_toml() -> String {
        let defaults = Self::default_config();
        let central_dir = toml::Value::String(defaults.skills.central_dir).to_string();
        format!(
            "# Omitted fields inherit defaults; omitted agents are disabled when agents are listed.\n# See https://github.com/jboczek/skills-manager/blob/main/docs/features/configuration.md for all overrides.\n\n[skills]\nimport_dir = {central_dir}\nadditional_scan_dirs = []\n\n[agents.claude]\nenabled = {}\n\n[agents.codex]\nenabled = {}\n",
            defaults.agents["claude"].enabled, defaults.agents["codex"].enabled
        )
    }

    pub(crate) fn write_new_contents(path: &Path, contents: &str) -> anyhow::Result<WriteOutcome> {
        ensure_parent(path)?;
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(mut file) => {
                file.write_all(contents.as_bytes())
                    .with_context(|| format!("failed to write config: {}", path.display()))?;
                Ok(WriteOutcome::Created)
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Ok(WriteOutcome::AlreadyExists)
            }
            Err(e) => {
                Err(e).with_context(|| format!("failed to create config: {}", path.display()))
            }
        }
    }

    fn apply_legacy_defaults(&mut self) {
        let Some(agents_target) = self.shared_targets.get_mut(SHARED_TARGET_AGENTS) else {
            return;
        };

        if agents_target.global_dir.is_none() && agents_target.project_dir.is_some() {
            agents_target.global_dir = Some(SHARED_TARGET_GLOBAL_DIR.to_string());
        }
    }
}

impl ConfigOverrides {
    fn resolve(self, explicit_agents: bool) -> anyhow::Result<Config> {
        if self.shared_targets.contains_key("agents")
            || self.agents.values().any(|agent| {
                agent
                    .shared_target_ids
                    .as_ref()
                    .is_some_and(|ids| ids.iter().any(|id| id == "agents"))
            })
        {
            anyhow::bail!(
                "shared target ID `agents` has changed to `.agents`; update your configuration"
            );
        }
        let mut config = Config::default_config();
        if explicit_agents {
            for (id, agent) in &mut config.agents {
                if !self.agents.contains_key(id) {
                    agent.enabled = false;
                }
            }
        }

        if let Some(central_dir) = self.skills.central_dir {
            config.skills.central_dir = central_dir;
        }
        if let Some(scan_parent_dirs) = self.skills.scan_parent_dirs {
            config.skills.scan_parent_dirs = scan_parent_dirs;
        }
        if let Some(max_scan_depth) = self.skills.max_scan_depth {
            config.skills.max_scan_depth = max_scan_depth;
        }

        for (id, overrides) in self.agents {
            if let Some(agent) = config.agents.get_mut(&id) {
                apply_agent_overrides(agent, overrides);
            } else {
                let display_name = overrides
                    .display_name
                    .with_context(|| format!("custom agent `{id}` requires `display_name`"))?;
                let global_dir = overrides
                    .global_dir
                    .with_context(|| format!("custom agent `{id}` requires `agent_skills_dir`"))?;
                config.agents.insert(
                    id,
                    AgentConfig {
                        display_name,
                        global_dir,
                        project_dir: overrides.project_dir,
                        enabled: overrides.enabled.unwrap_or(false),
                        shared_target_ids: overrides.shared_target_ids.unwrap_or_default(),
                    },
                );
            }
        }

        for (id, overrides) in self.shared_targets {
            if let Some(target) = config.shared_targets.get_mut(&id) {
                if let Some(display_name) = overrides.display_name {
                    target.display_name = display_name;
                }
                if let Some(global_dir) = overrides.global_dir {
                    target.global_dir = Some(global_dir);
                }
                if let Some(project_dir) = overrides.project_dir {
                    target.project_dir = Some(project_dir);
                }
                if let Some(enabled) = overrides.enabled {
                    target.enabled = enabled;
                }
            } else {
                let display_name = overrides.display_name.with_context(|| {
                    format!("custom shared target `{id}` requires `display_name`")
                })?;
                config.shared_targets.insert(
                    id,
                    SharedTargetConfig {
                        display_name,
                        global_dir: overrides.global_dir,
                        project_dir: overrides.project_dir,
                        enabled: overrides.enabled.unwrap_or(false),
                    },
                );
            }
        }

        config.apply_legacy_defaults();
        Ok(config)
    }
}

fn apply_agent_overrides(agent: &mut AgentConfig, overrides: AgentOverrides) {
    if let Some(display_name) = overrides.display_name {
        agent.display_name = display_name;
    }
    if let Some(global_dir) = overrides.global_dir {
        agent.global_dir = global_dir;
    }
    if let Some(project_dir) = overrides.project_dir {
        agent.project_dir = Some(project_dir);
    }
    if let Some(enabled) = overrides.enabled {
        agent.enabled = enabled;
    }
    if let Some(shared_target_ids) = overrides.shared_target_ids {
        agent.shared_target_ids = shared_target_ids;
    }
}

fn ensure_parent(path: &Path) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create config directory: {}", parent.display()))?;
    }
    Ok(())
}

fn resolve_active_path(field: &str, raw_path: &str, errors: &mut Vec<String>) -> PathBuf {
    let path = expand_tilde(raw_path);
    if !path.is_absolute() {
        errors.push(format!(
            "{field} must be absolute after leading-tilde expansion; rejected value: {raw_path}"
        ));
    }
    path
}

pub enum WriteOutcome {
    Created,
    AlreadyExists,
    Replaced,
}

/// Expand a leading `~` or `~/` to the user's home directory.
/// Only expands when `~` appears at the very start of the string.
/// A `~` in the middle of a path is left as-is.
pub fn expand_tilde(s: &str) -> PathBuf {
    if s == "~" {
        return home_dir();
    }
    if let Some(rest) = s.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(s)
}

fn home_dir() -> PathBuf {
    BaseDirs::new()
        .map(|b| b.home_dir().to_path_buf())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_configuration_names_and_shared_directory_id_are_used() {
        let config = Config::parse(
            r#"
[skills]
import_dir = "/tmp/imports"
additional_scan_dirs = ["/tmp/sources"]
[agents.codex]
agent_skills_dir = "/tmp/codex"
shared_skills_dir_ids = [".agents"]
[shared_targets.".agents"]
enabled = false
"#,
        )
        .unwrap();
        assert_eq!(config.skills.central_dir, "/tmp/imports");
        assert_eq!(config.skills.scan_parent_dirs, vec!["/tmp/sources"]);
        assert_eq!(config.agents["codex"].global_dir, "/tmp/codex");
        assert_eq!(config.agents["codex"].shared_target_ids, vec![".agents"]);
        assert!(!config.shared_targets[".agents"].enabled);
        let output = config.to_toml().unwrap();
        assert!(output.contains("import_dir ="));
        assert!(output.contains("agent_skills_dir ="));
    }

    #[test]
    fn obsolete_configuration_names_and_shared_id_are_rejected() {
        for input in [
            "[skills]\ncentral_dir = '/tmp/skills'",
            "[skills]\nscan_parent_dirs = []",
            "[agents.codex]\nglobal_dir = '/tmp/skills'",
            "[agents.codex]\nshared_target_ids = []",
            "[agents.codex]\nshared_skills_dir_ids = ['agents']",
            "[shared_targets.agents]\nenabled = false",
        ] {
            assert!(Config::parse(input).is_err(), "accepted {input}");
        }
    }

    const EXAMPLE_TOML: &str = r#"
[skills]
import_dir = "~/skills"
additional_scan_dirs = []
max_scan_depth = 10

[agents.claude]
display_name = "Claude"
agent_skills_dir = "~/.claude/skills"
enabled = true
shared_skills_dir_ids = []

[agents.codex]
display_name = "Codex"
agent_skills_dir = "~/.codex/skills"
project_dir = ".codex/skills"
enabled = true
shared_skills_dir_ids = [".agents"]

[agents.copilot]
display_name = "Copilot"
agent_skills_dir = "~/.copilot/skills"
project_dir = ".copilot/skills"
enabled = true
shared_skills_dir_ids = [".agents"]

[shared_targets.".agents"]
display_name = ".agents"
project_dir = ".agents"
enabled = true

[preferences]
default_connection = "symlink"
confirm_physical_delete = true
"#;

    #[test]
    fn default_config_has_expected_agents() {
        let cfg = Config::default_config();
        assert!(cfg.agents.contains_key("claude"));
        assert!(cfg.agents.contains_key("codex"));
        assert!(cfg.agents.contains_key("copilot"));
        assert_eq!(cfg.agents.len(), 27);
        assert!(cfg.agents["claude"].enabled);
        assert!(cfg.agents["codex"].enabled);
        assert!(
            cfg.agents
                .iter()
                .all(|(id, agent)| { agent.enabled == matches!(id.as_str(), "claude" | "codex") })
        );
    }

    #[test]
    fn default_config_has_skills_section() {
        let cfg = Config::default_config();
        assert_eq!(cfg.skills.central_dir, "~/skills");
        assert!(cfg.skills.scan_parent_dirs.is_empty());
        assert_eq!(cfg.skills.max_scan_depth, 10);
    }

    #[test]
    fn shared_targets_are_not_in_agents() {
        let cfg = Config::default_config();
        assert!(!cfg.agents.contains_key(".agents"));
        assert!(cfg.shared_targets.contains_key(".agents"));
        assert_eq!(
            cfg.shared_targets[".agents"].global_dir.as_deref(),
            Some("~/.agents/skills")
        );
        assert!(cfg.shared_targets[".agents"].project_dir.is_none());
    }

    #[test]
    fn parse_valid_toml() {
        let cfg = Config::parse(EXAMPLE_TOML).expect("valid TOML should parse");
        assert_eq!(cfg.skills.central_dir, "~/skills");
        assert_eq!(cfg.agents["claude"].display_name, "Claude");
        assert_eq!(
            cfg.agents["codex"].project_dir,
            Some(".codex/skills".to_string())
        );
        assert_eq!(cfg.agents["copilot"].shared_target_ids, vec![".agents"]);
        assert!(cfg.agents["copilot"].enabled);
        assert_eq!(
            cfg.shared_targets[".agents"].global_dir.as_deref(),
            Some("~/.agents/skills")
        );
        assert_eq!(
            cfg.shared_targets[".agents"].project_dir.as_deref(),
            Some(".agents")
        );
        assert_eq!(cfg.agents.len(), AGENT_CATALOG.len());
    }

    #[test]
    fn sparse_overrides_inherit_defaults_and_replace_lists() {
        let config = Config::parse(
            r#"
[skills]
additional_scan_dirs = ["~/extra-sources"]

[agents.codex]
enabled = false
shared_skills_dir_ids = []

[agents.claude]
display_name = "Claude Local"
"#,
        )
        .expect("sparse config should inherit omitted fields");
        let defaults = Config::default_config();

        assert_eq!(config.skills.central_dir, defaults.skills.central_dir);
        assert_eq!(config.skills.scan_parent_dirs, vec!["~/extra-sources"]);
        assert_eq!(config.skills.max_scan_depth, defaults.skills.max_scan_depth);
        assert_eq!(config.agents.len(), defaults.agents.len());
        assert_eq!(config.agents["claude"].display_name, "Claude Local");
        assert_eq!(
            config.agents["claude"].global_dir,
            defaults.agents["claude"].global_dir
        );
        assert_eq!(
            config.agents["claude"].shared_target_ids,
            defaults.agents["claude"].shared_target_ids
        );
        assert!(!config.agents["codex"].enabled);
        assert!(config.agents["codex"].shared_target_ids.is_empty());
        assert_eq!(config.agents["copilot"], defaults.agents["copilot"]);
    }

    #[test]
    fn sparse_shared_target_overrides_inherit_catalog_defaults() {
        let config = Config::parse(
            r#"
[shared_targets.".agents"]
enabled = false
"#,
        )
        .expect("partial shared target should inherit omitted fields");

        assert_eq!(
            config.shared_targets[".agents"].display_name,
            SHARED_TARGET_DISPLAY_NAME
        );
        assert_eq!(
            config.shared_targets[".agents"].global_dir.as_deref(),
            Some(SHARED_TARGET_GLOBAL_DIR)
        );
        assert!(!config.shared_targets[".agents"].enabled);
    }

    #[test]
    fn custom_agents_require_display_name_and_global_dir() {
        assert!(
            Config::parse(
                r#"[agents.custom]
display_name = "Custom"
"#
            )
            .is_err()
        );
        assert!(
            Config::parse(
                r#"[agents.custom]
agent_skills_dir = "~/.custom/skills"
"#
            )
            .is_err()
        );

        let config = Config::parse(
            r#"[agents.custom]
display_name = "Custom"
agent_skills_dir = "~/.custom/skills"
"#,
        )
        .expect("custom global agent should not need guessed fields");
        let custom = &config.agents["custom"];
        assert_eq!(custom.display_name, "Custom");
        assert_eq!(custom.global_dir, "~/.custom/skills");
        assert!(!custom.enabled);
        assert!(custom.shared_target_ids.is_empty());
        assert!(custom.project_dir.is_none());
    }

    #[test]
    fn parse_invalid_toml_returns_error() {
        let result = Config::parse("not valid toml [[[");
        assert!(result.is_err());
    }

    #[test]
    fn parse_missing_skills_section_inherits_defaults() {
        let toml = r#"
[preferences]
default_connection = "symlink"
confirm_physical_delete = true
"#;
        let config = Config::parse(toml).expect("missing sections inherit defaults");
        assert_eq!(config.skills.central_dir, DEFAULT_SKILLS_CENTRAL_DIR);
        assert_eq!(config.agents.len(), AGENT_CATALOG.len());
    }

    #[test]
    fn to_toml_roundtrip() {
        let original = Config::default_config();
        let toml_str = original.to_toml().expect("serialization succeeds");
        let parsed = Config::parse(&toml_str).expect("re-parsing succeeds");
        assert_eq!(original, parsed);
    }

    #[test]
    fn expand_tilde_leading_slash() {
        let result = expand_tilde("~/skills");
        let home = home_dir();
        assert_eq!(result, home.join("skills"));
    }

    #[test]
    fn expand_tilde_bare() {
        let result = expand_tilde("~");
        assert_eq!(result, home_dir());
    }

    #[test]
    fn expand_tilde_in_middle_not_expanded() {
        let result = expand_tilde("path/~/file");
        assert_eq!(result, PathBuf::from("path/~/file"));
    }

    #[test]
    fn expand_tilde_absolute_path_unchanged() {
        let result = expand_tilde("/absolute/path");
        assert_eq!(result, PathBuf::from("/absolute/path"));
    }

    #[test]
    fn agent_map_parsed_with_all_fields() {
        let cfg = Config::parse(EXAMPLE_TOML).unwrap();
        let claude = &cfg.agents["claude"];
        assert_eq!(claude.global_dir, "~/.claude/skills");
        assert!(claude.project_dir.is_none());
        assert!(claude.enabled);
        assert!(claude.shared_target_ids.is_empty());

        let codex = &cfg.agents["codex"];
        assert_eq!(codex.shared_target_ids, vec![".agents"]);
    }

    #[test]
    fn write_new_creates_file_and_write_new_again_returns_already_exists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let cfg = Config::default_config();

        let outcome = cfg.write_new(&path).unwrap();
        assert!(matches!(outcome, WriteOutcome::Created));
        assert!(path.exists());

        let outcome2 = cfg.write_new(&path).unwrap();
        assert!(matches!(outcome2, WriteOutcome::AlreadyExists));
    }

    #[test]
    fn write_new_creates_parent_directories() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("dirs").join("config.toml");
        let cfg = Config::default_config();
        cfg.write_new(&path).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn load_from_returns_error_with_path_context() {
        let result = Config::load_from(Path::new("/nonexistent/path/config.toml"));
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("/nonexistent/path/config.toml"),
            "error should mention the path: {msg}"
        );
    }

    #[test]
    fn resolve_global_context_expands_tilde_paths() {
        let config = Config::default_config();

        let context = config
            .resolve_global_context()
            .expect("default config should resolve");

        assert_eq!(context.central_dir, home_dir().join("skills"));
        assert!(
            context
                .agents
                .iter()
                .filter_map(|agent| agent.global_dir.as_ref())
                .all(|path| path.is_absolute())
        );
        assert!(
            context
                .agents
                .iter()
                .flat_map(|agent| agent.shared_target_dirs.iter())
                .all(|(path, _)| path.is_absolute())
        );
    }

    #[test]
    fn resolve_global_context_rejects_relative_active_path() {
        let mut config = Config::default_config();
        config.skills.central_dir = "relative/skills".to_string();

        let error = config
            .resolve_global_context()
            .expect_err("relative path should fail");
        let message = error.to_string();

        assert!(message.contains("skills.import_dir"));
        assert!(message.contains("relative/skills"));
    }

    #[test]
    fn resolve_global_context_rejects_relative_enabled_shared_target() {
        let mut config = Config::default_config();
        config.shared_targets.insert(
            "unused".to_string(),
            SharedTargetConfig {
                display_name: "Unused".to_string(),
                global_dir: Some("relative/shared".to_string()),
                project_dir: None,
                enabled: true,
            },
        );

        let error = config
            .resolve_global_context()
            .expect_err("relative enabled shared target should fail");
        let message = error.to_string();

        assert!(message.contains("shared_targets.unused.global_dir"));
        assert!(message.contains("relative/shared"));
    }

    #[test]
    fn resolve_global_context_ignores_legacy_project_dirs_without_diagnostics() {
        let config = Config::parse(EXAMPLE_TOML).expect("legacy config should parse");

        let context = config
            .resolve_global_context()
            .expect("legacy project paths should not block global config");

        assert!(context.diagnostics.is_empty());
        assert!(
            context
                .agents
                .iter()
                .flat_map(|agent| agent.shared_target_dirs.iter())
                .all(|(_, scope)| *scope == crate::domain::Scope::Global)
        );
    }

    #[test]
    fn serialization_omits_legacy_project_dirs() {
        let config = Config::parse(EXAMPLE_TOML).expect("legacy config should parse");

        let serialized = config.to_toml().expect("config should serialize");

        assert!(!serialized.contains("project_dir"));
    }

    #[test]
    fn serialization_omits_unused_preferences() {
        let config = Config::parse(EXAMPLE_TOML).expect("legacy config should parse");

        let serialized = config.to_toml().expect("config should serialize");

        assert!(!serialized.contains("[preferences]"));
        assert!(!serialized.contains("default_connection"));
        assert!(!serialized.contains("confirm_physical_delete"));
    }
}
