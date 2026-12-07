use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "skills-manager",
    version,
    about = "Terminal-first skill exposure manager",
    subcommand_required = false,
    arg_required_else_help = false
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Commands {
    List,
    Scan,
    /// Import a Git repository into the managed source directory.
    ImportRepo(ImportRepoArgs),
    Import(ImportArgs),
    Remove(RemoveArgs),
    Config(ConfigArgs),
    Doctor,
}

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct ImportRepoArgs {
    /// Git repository URL.
    pub git_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct ImportArgs {
    /// Skill identifier (e.g. repo-a/code-review)
    pub skill: String,
    /// Target agents, comma-separated (e.g. claude,codex). If omitted, import to all enabled agents.
    #[arg(long, value_name = "AGENTS")]
    pub to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct RemoveArgs {
    /// Skill identifier (e.g. repo-a/code-review)
    pub skill: String,
    /// Source agents, comma-separated (e.g. claude). If omitted, remove from all agents.
    #[arg(long, value_name = "AGENTS")]
    pub from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct ConfigArgs {
    /// Override the config file path.
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub subcommand: ConfigSubcommand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum ConfigSubcommand {
    /// Initialize the user config (preserves an existing file unless forced).
    Init {
        /// Reset the config to empty so the next interactive launch starts setup.
        #[arg(long)]
        force: bool,
    },
    /// Print the resolved config file path.
    Path,
    /// Open the saved config in its associated application or configured editor.
    Edit,
    /// Print saved config by default, or choose an effective or defaults view.
    Show {
        /// Print the saved TOML exactly as stored (same as the default view).
        #[arg(long, conflicts_with_all = ["effective", "defaults"])]
        user: bool,
        /// Print validated resolved settings, including inherited defaults.
        #[arg(long, conflicts_with_all = ["user", "defaults"])]
        effective: bool,
        /// Print the current bundled defaults from code.
        #[arg(long, conflicts_with_all = ["user", "effective"])]
        defaults: bool,
    },
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Cli;

    #[test]
    fn parses_import_repo_command_and_requires_an_address() {
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "import-repo",
                "https://example.com/org/skills.git",
            ])
            .is_ok()
        );
        assert!(Cli::try_parse_from(["skills-manager", "import-repo",]).is_err());
    }

    #[test]
    fn source_add_is_not_a_cli_alias() {
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "source",
                "add",
                "https://example.com/org/skills.git",
            ])
            .is_err()
        );
    }

    #[test]
    fn config_flags_are_limited_to_init_and_show_views() {
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "init",
                "--force",
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--effective",
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--user",
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--defaults",
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--user",
                "--defaults",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--user",
                "--effective",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--effective",
                "--defaults",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config.toml",
                "show",
                "--force",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "skills-manager",
                "config",
                "--config",
                "/tmp/config with spaces.toml",
                "edit",
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from(["skills-manager", "config", "--config=-name.toml", "edit"])
                .is_ok()
        );
    }
}
