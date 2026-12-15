# Skills Manager

Discover and manage AI coding skills across your agents from the terminal.
The built-in catalog covers 27 agents, including Claude Code, Codex, GitHub
Copilot, Gemini CLI, Cursor, and OpenCode; you can also configure custom agents.

See which skills are available to each agent, add skills from Git repositories,
and repair broken skill links. Review filesystem changes before applying them.
A skill is a directory containing a `SKILL.md` file with instructions for an agent.

<p align="center">
  <img src="docs/assets/skills-manager-inventory.png" width="960" alt="Skills Manager inventory showing skills grouped by repository and their availability to each agent">
</p>

[Installation](#installation) · [Quick start](#quick-start) ·
[Common tasks](#common-tasks) · [CLI usage](#cli-usage) ·
[Configuration](#configuration) · [Documentation](#documentation)

## What you can do

- Find skills in configured source directories and repositories.
- See global and project-local agent availability in one grouped inventory.
- Manage skills across your enabled agents without tracking their folders by hand.
- Add Git repositories and make selected skills available to agents.
- Update source repositories and repair broken global skill links.
- Use an interactive terminal interface or CLI commands.
- View estimated global skill discovery-metadata tokens per agent.

Project-local skills are visible but read-only. Import, removal, and repair
require a plan review and confirmation. Removing a symlink preserves the source
skill; deleting a physical copy requires an additional exact `yes` confirmation.

## Installation

### macOS (Homebrew)

Prebuilt releases support Apple Silicon and Intel Macs. With
[Homebrew](https://brew.sh) installed:

```bash
brew install jboczek/tap/skills-manager
```

Use an interactive terminal for the full-screen interface. Git must be on your
`PATH` for repository detection, imports, and updates. Rust is only needed to
build from source. Linux and Windows releases are not currently provided.

At startup, the app checks for Homebrew updates in the background. When a newer
version is available, the header shows it; enter `/update` to install it and
restart. To update from the shell, run `brew update` and
`brew upgrade skills-manager`.

### Windows (x64 ZIP)

Download the Windows x64 ZIP from [GitHub Releases](https://github.com/jboczek/skills-manager/releases), extract it, and run `./skills-manager.exe` in PowerShell. Add the extracted directory to your user `PATH` to run `skills-manager` from other directories.

Install Git for Windows and make it available on `PATH` for Git sources. Enable Windows Developer Mode or use a profile with symlink creation permission to link skills. To upgrade, quit Skills Manager and replace the executable with the one from the newer ZIP. Run `skills-manager config path` to locate your saved config.

### Build from source

With Rust stable and Git installed:

```bash
git clone https://github.com/jboczek/skills-manager.git
cd skills-manager
cargo run
```

For CLI examples below, use `cargo run --` in place of `skills-manager`
when running from the repository directory.

## Quick start

Open the app:

```bash
skills-manager
```

On the first interactive launch, setup asks where to keep imported skills,
which repository folders to scan, and which agent applications to enable. The
imported-skills folder defaults to `~/skills`; repository folders are optional.
Press Enter on the final step to save and open the app. `Esc` or `Ctrl-C`
cancels without saving. Existing non-empty configs load normally.
All agents start unchecked in setup; use `Space` to select at least one agent.
When more than four agents are enabled, use `[` and `]` to page through their
inventory columns.

For a CLI-only starter config, run `skills-manager config init`. To edit the
saved settings, use `/config` in the app or see [Configuration](#configuration).

1. Enter `/list` to browse available and already connected skills.
2. Use `Up` / `Down` to select a repository and `Right` to expand it.
3. Select a discovered skill and press `i` to choose its target agents.
4. Review the proposed paths and confirm to create the agent links.

If you have no source skills yet, enter `/import_repo`, paste a Git repository
URL, and review the import. Adding the repository and connecting a skill to an
agent have separate confirmations; cancelling the latter keeps the repository.

## Common tasks

In the app, enter `/help` for all commands and keybindings.

| Task | Command or key |
|---|---|
| Browse skills | `/list` |
| Add a Git repository | `/import_repo` |
| Switch inventory views | `Tab`: Full, Only exposed, Only discovered not applied, Only broken |
| Select skills for a batch action | `Space` on each skill row |
| Make skills available to agents | `i` |
| Remove global agent links or copies | `x` |
| Repair broken global skill links | `F` |
| Update a source repository | `u` when an update is available; review commits and confirm |
| Refresh the inventory | `r` |
| Open the saved config | `/config` |
| Update Skills Manager via Homebrew | `/update` |
| Cancel the current flow | `Esc` |
| Quit | `/quit` |

For `i`, `x`, and `F`, checked rows take precedence over the cursor. Clear checks
to act on only the cursor row. Project-local skills cannot be changed.

The TUI `/list` includes both connected skills and discoveries that have not
been connected to an agent. The CLI keeps these separate: `list` reports agent
connections, while `scan` shows the configured source catalog.

## CLI usage

```bash
skills-manager scan                 # Find source skills
skills-manager list                 # Show current agent connections
skills-manager doctor               # Check the global setup
skills-manager config init          # Write the CLI starter config
skills-manager config path          # Locate the TOML file
skills-manager config edit          # Open it in the configured editor
skills-manager config show          # Print the saved TOML
skills-manager import-repo https://github.com/example/skills.git

# Replace repo-a/code-review with a skill identifier from scan or list.
skills-manager import repo-a/code-review --to claude,codex
skills-manager remove repo-a/code-review --from claude
```

Import and removal commands show a plan and ask for confirmation before applying
changes. Run `skills-manager --help` for command options.

## Configuration

- `skills.import_dir`: primary source directory; defaults to `~/skills`.
- `skills.additional_scan_dirs`: additional parent directories to search, such as
  your directory of project repositories.
- `skills.max_scan_depth`: recursive scan limit; defaults to `10`.

The import directory keeps downloaded repositories together. Add your existing
project folders to `additional_scan_dirs` to discover their skills without
moving them. You can connect eligible discovered skills to your enabled agents;
project-local exposures remain read-only.

Active paths must be absolute or begin with `~`; relative paths are rejected
before scanning or plan creation. The config defines enabled harness targets
and the shared `.agents/skills` target used by catalogued harnesses that
discover it automatically. Saved TOML can contain only the values you want to
override; omitted built-in fields inherit code defaults, and saved files are
not migrated or rewritten.

`config show` prints saved TOML as stored; `config show --user` is an explicit
alias. `--effective` validates and prints resolved settings, while `--defaults`
prints bundled defaults. If no file exists, plain `show` and `--user` print a
`config init` hint. Plain `config init` preserves an existing file;
`config init --force` clears it so the next interactive launch opens setup.
`config edit` opens the saved TOML with its OS file association first, then
tries non-empty `VISUAL` and `EDITOR` commands if that launch fails. It opens
the saved file directly, including invalid TOML. `config --config PATH edit`
edits the specified file, and `/config` uses the same opener while restoring
the current TUI screen afterward.

### Upgrading an existing configuration

The latest configuration names make source folders and agent destinations
clearer. Existing files are not updated automatically, and the old names are
rejected. Run `skills-manager config edit` and rename any settings you use:

| Previous name | New name |
|---|---|
| `skills.central_dir` | `skills.import_dir` |
| `skills.scan_parent_dirs` | `skills.additional_scan_dirs` |
| `agents.<id>.global_dir` | `agents.<id>.agent_skills_dir` |
| `agents.<id>.shared_target_ids` | `agents.<id>.shared_skills_dir_ids` |

Also rename the built-in shared target ID `agents` to `.agents` wherever it
appears, including its table name: `[shared_targets.".agents"]`. Custom shared
targets keep their own IDs and `global_dir` setting. Save the file, then run
`skills-manager config show --effective` to check the resolved configuration.

See the [configuration property reference](docs/features/configuration.md)
for every override and default, and the [harness catalog](docs/features/harness-catalog.md)
for supported paths and sources.

## Documentation

- [TUI guide and keyboard reference](docs/features/assistant-style-tui-shell.md)
- [Inventory, agent connections, and broken-skill repair](docs/features/inventory-and-exposure-resolution.md)
- [Git repository imports and updates](docs/features/git-source-import.md)
- [Source discovery](docs/features/skill-source-scanning.md)
- [Token estimate scope and limitations](docs/features/context-budget-visibility.md)
- [Homebrew updates and maintainer release instructions](docs/features/homebrew-distribution.md)
- [Roadmap](docs/roadmap.md) · [Changelog](docs/changelog.md)

## Contributing

Build from source and run these checks before submitting a change:

```bash
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --all-targets --all-features -- -D warnings
```

Licensed under the [MIT License](LICENSE).
