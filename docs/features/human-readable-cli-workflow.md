# Human-readable CLI Workflow

The human-readable CLI workflow gives direct commands for inspecting and changing globally configured skill exposure state while the TUI remains the primary product experience.

Run:

```bash
skills-manager list
skills-manager scan
skills-manager import repo-a/code-review --to claude,codex
skills-manager remove repo-a/code-review --from claude
skills-manager config edit
skills-manager config init --force
skills-manager config show
skills-manager config show --user
skills-manager config show --effective
skills-manager config show --defaults
skills-manager doctor
```

## Read-only Commands

`skills-manager scan` reads configured skill source roots and prints discovered `SKILL.md` directories. It does not mutate disk.

`skills-manager list` rebuilds inventory from configured global targets and
fixed project-local targets inside scanned repositories. It prints only real
exposures, with effective availability for configured enabled agents, actual
source path, scope, and connection type. Agent columns use configured display
names. Source-only scan results do not create list rows. Fresh defaults enable
Claude and Codex; see the [harness catalog](harness-catalog.md) for all
built-in locations and sources.

## Configuration Commands

`skills-manager config init` writes the exact minimal starter and leaves an existing file unchanged. `config init --force` replaces the selected config with an empty file, including when the current TOML is invalid, so the next interactive launch starts setup. `config show` prints saved TOML exactly as stored; `config show --user` is an explicit alias. `config show --effective` validates and prints resolved TOML after sparse user values are combined with code defaults; when no config exists, it prints code defaults without creating a file. `config show --defaults` prints current code defaults whether or not a file exists. Plain `show` and `--user` print a `config init` hint when no config exists. View flags are mutually exclusive. Ignored legacy `project_dir` values are omitted from effective output. See the [configuration property reference](configuration.md).

`skills-manager config edit` opens the saved file through its OS association,
then falls back to non-empty `VISUAL` and `EDITOR` commands. It preserves the
file as stored, including invalid TOML; missing files show a `config init`
hint and directory targets fail. `config --config PATH edit` applies to that
path. Editor argv parsing follows the host platform, and the config path is
passed as one absolute argument without resolving symlinks.

## Diagnostics

`skills-manager doctor` validates the global context, checks source directories, checks global target directory writability, and verifies local Git CLI availability. Output is compact status lines with affected paths so failures are actionable.

## Import Flow

`skills-manager import <skill> --to <agents>` selects a discovered skill from the current scan results. The `--to` value is a comma-separated list of configured agent ids such as `claude,codex`. If `--to` is omitted, the command targets all enabled agents.

Before applying anything, import renders a plan showing the source path, target path, and connection type. It only applies after `Apply this plan? [y/N]` is confirmed. After applying, it rescans and prints the resulting inventory.

Imports use symlink exposures. Existing target paths are skipped instead of overwritten. Every plan target comes from validated global agent configuration; relative target paths fail before planning.

## Remove Flow

`skills-manager remove <skill> --from <agents>` selects an existing exposure from the current inventory. The `--from` value is a comma-separated list of configured agent ids. If `--from` is omitted, the command removes matching exposures from all agents.

Before applying anything, remove renders a plan. Symlink plans detach the link without deleting source content. Physical-copy plans warn that the target directory will be permanently deleted. Physical-copy deletion requires the normal `Apply this plan? [y/N]` confirmation and a second exact `yes` confirmation before applying.

After applying, remove rescans and prints the resulting inventory.

Project-local target directories contribute read-only inventory rows but never contribute changes to removal plans. Selecting one prints a read-only message and exits successfully without prompting or mutating disk. Legacy `project_dir` values remain ignored; local rows come from fixed conventions inside scanned repositories.

## Ambiguous Identifiers

Skill identifiers can be exact, such as `repo-a/code-review`, or name-only, such as `code-review`. If a name-only identifier matches multiple skills, interactive mutation commands print numbered options such as `(1)` and `(2)` with path or origin context.

Non-interactive ambiguous mutation commands fail instead of guessing. Users should rerun with a more specific identifier.

## Boundaries

The CLI is intentionally human-readable. It does not provide stable JSON output or arbitrary project targeting. Skill import, removal, and repository acquisition require confirmation; configuration commands can write without a confirmation prompt.
