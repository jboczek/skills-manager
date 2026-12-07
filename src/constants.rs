//! Centralized constants for agent IDs, names, and other well-known strings.
//! This is the single source of truth for magic strings used throughout the application.

// Agent IDs
pub const AGENT_ID_CLAUDE: &str = "claude";
pub const AGENT_ID_CODEX: &str = "codex";
pub const AGENT_ID_COPILOT: &str = "copilot";

// Agent Display Names
pub const AGENT_NAME_CLAUDE: &str = "Claude";
pub const AGENT_NAME_CODEX: &str = "Codex";
pub const AGENT_NAME_COPILOT: &str = "Copilot";

// Agent Configuration Paths
pub const AGENT_GLOBAL_DIR_CLAUDE: &str = "~/.claude/skills";
pub const AGENT_GLOBAL_DIR_CODEX: &str = "~/.codex/skills";
pub const AGENT_GLOBAL_DIR_COPILOT: &str = "~/.copilot/skills";

pub const AGENT_PROJECT_DIR_CLAUDE: &str = ".claude/skills";
pub const AGENT_PROJECT_DIR_CODEX: &str = ".codex/skills";
pub const AGENT_PROJECT_DIR_COPILOT: &str = ".copilot/skills";

// Shared Targets
pub const SHARED_TARGET_AGENTS: &str = ".agents";
pub const SHARED_TARGET_DISPLAY_NAME: &str = ".agents";
pub const SHARED_TARGET_GLOBAL_DIR: &str = "~/.agents/skills";
pub const SHARED_TARGET_PROJECT_DIR: &str = ".agents/skills";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentCatalogEntry {
    pub id: &'static str,
    pub display_name: &'static str,
    pub global_dir: &'static str,
    pub project_dirs: &'static [&'static str],
    pub shared_target_ids: &'static [&'static str],
    pub enabled_by_default: bool,
}

/// Verified built-in harness paths. Project-local paths are fixed conventions;
/// custom config agents do not inherit them.
pub const AGENT_CATALOG: &[AgentCatalogEntry] = &[
    AgentCatalogEntry {
        id: AGENT_ID_CLAUDE,
        display_name: "Claude",
        global_dir: "~/.claude/skills",
        project_dirs: &[".claude/skills"],
        shared_target_ids: &[],
        enabled_by_default: true,
    },
    AgentCatalogEntry {
        id: AGENT_ID_CODEX,
        display_name: "Codex",
        global_dir: "~/.codex/skills",
        project_dirs: &[".codex/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: true,
    },
    AgentCatalogEntry {
        id: AGENT_ID_COPILOT,
        display_name: "Copilot",
        global_dir: "~/.copilot/skills",
        project_dirs: &[
            ".github/skills",
            ".copilot/skills",
            SHARED_TARGET_PROJECT_DIR,
        ],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "gemini",
        display_name: "Gemini CLI",
        global_dir: "~/.gemini/skills",
        project_dirs: &[".gemini/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "cursor",
        display_name: "Cursor",
        global_dir: "~/.cursor/skills",
        project_dirs: &[".cursor/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "opencode",
        display_name: "OpenCode",
        global_dir: "~/.config/opencode/skills",
        project_dirs: &[".opencode/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "cline",
        display_name: "Cline",
        global_dir: "~/.cline/skills",
        project_dirs: &[".cline/skills", ".clinerules/skills"],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "droid",
        display_name: "Droid",
        global_dir: "~/.factory/skills",
        project_dirs: &[".factory/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "amp",
        display_name: "Amp",
        global_dir: "~/.config/agents/skills",
        project_dirs: &[SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "grok",
        display_name: "Grok",
        global_dir: "~/.grok/skills",
        project_dirs: &[".grok/skills"],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "letta",
        display_name: "Letta",
        global_dir: "~/.letta/skills",
        project_dirs: &[SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "qodercli",
        display_name: "Qoder CLI",
        global_dir: "~/.qoder/skills",
        project_dirs: &[".qoder/skills"],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "qwen",
        display_name: "Qwen Code",
        global_dir: "~/.qwen/skills",
        project_dirs: &[".qwen/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "agy",
        display_name: "Antigravity",
        global_dir: "~/.gemini/config/skills",
        project_dirs: &[SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "maki",
        display_name: "Maki",
        global_dir: "~/.config/maki/skills",
        project_dirs: &[".maki/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "commandcode",
        display_name: "Command Code",
        global_dir: "~/.commandcode/skills",
        project_dirs: &[".commandcode/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "crush",
        display_name: "Crush",
        global_dir: "~/.config/crush/skills",
        project_dirs: &[".crush/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "hermes",
        display_name: "Hermes",
        global_dir: "~/.hermes/skills",
        project_dirs: &[".hermes/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "kilo",
        display_name: "Kilo",
        global_dir: "~/.kilo/skills",
        project_dirs: &[".kilo/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "devin",
        display_name: "Devin",
        global_dir: "~/.config/devin/skills",
        project_dirs: &[
            ".devin/skills",
            ".windsurf/skills",
            SHARED_TARGET_PROJECT_DIR,
        ],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "mastracode",
        display_name: "Mastra Code",
        global_dir: "~/.mastracode/skills",
        project_dirs: &[".mastracode/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "pi",
        display_name: "Pi",
        global_dir: "~/.pi/agent/skills",
        project_dirs: &[".pi/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "omp",
        display_name: "Oh My Pi",
        global_dir: "~/.omp/agent/skills",
        project_dirs: &[".omp/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "kiro",
        display_name: "Kiro",
        global_dir: "~/.kiro/skills",
        project_dirs: &[".kiro/skills"],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "kimi",
        display_name: "Kimi Code",
        global_dir: "~/.kimi-code/skills",
        project_dirs: &[".kimi-code/skills", SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "muse",
        display_name: "Muse Code",
        global_dir: "~/.config/muse/skills",
        project_dirs: &[SHARED_TARGET_PROJECT_DIR],
        shared_target_ids: &[SHARED_TARGET_AGENTS],
        enabled_by_default: false,
    },
    AgentCatalogEntry {
        id: "prime",
        display_name: "Prime Agent",
        global_dir: "~/.prime/agent/skills",
        project_dirs: &[".prime/agent/skills"],
        shared_target_ids: &[],
        enabled_by_default: false,
    },
];

// Default Skills Configuration
pub const DEFAULT_SKILLS_CENTRAL_DIR: &str = "~/skills";

/// A mapping of agent IDs to their display names for easy lookup.
pub const AGENT_COLUMNS: [(&str, &str); 3] = [
    (AGENT_ID_CLAUDE, AGENT_NAME_CLAUDE),
    (AGENT_ID_CODEX, AGENT_NAME_CODEX),
    (AGENT_ID_COPILOT, AGENT_NAME_COPILOT),
];

/// List of all known agent IDs.
pub const ALL_AGENT_IDS: &[&str] = &[AGENT_ID_CLAUDE, AGENT_ID_CODEX, AGENT_ID_COPILOT];
