# Configuration Overrides

Skills Manager keeps built-in settings in code and treats the TOML file as
sparse overrides. A missing field inherits its current default. A field that
is present replaces that value; lists replace the whole default list instead
of appending to it. Loading a config does not migrate or rewrite the saved
file. When an `[agents]` section is present, omitted agents are disabled;
without that section, the catalog enablement defaults apply. Existing partial
agent configurations must list each agent they want enabled.

`skills-manager config show` prints the saved TOML exactly as stored, or a
`config init` hint if no file exists. `config show --user` retains the same
saved-TOML view. `config show --effective` validates saved overrides and
prints the resolved config after defaults and overrides are combined; without
a saved file, it prints code defaults without creating a file.
`config show --defaults` prints current bundled defaults whether or not a
config file exists. These view flags are mutually exclusive.

## First interactive launch

If the saved config is missing or contains only whitespace, launching the TUI
interactively opens a three-step setup before the first inventory scan. It asks
for the folder for Internet-imported skills (default `~/skills`), optional
folders containing repositories, and one or more enabled agent applications
from the shared harness catalog. All agents start unchecked; press `Space` to
select at least one. The repository-folder list may be empty; in
that case the app still scans the imported-skills folder and enabled agent
folders.

Save / Finish writes the chosen paths and only selected agents, each with
`enabled = true`; unchecked agents are omitted, including agents enabled by
default, so they remain disabled when the saved config is loaded again. Selected
agent entries contain only `enabled = true`; their other details use catalog
defaults. Path inputs support cursor movement and editing, and the cursor is
drawn over the current character without adding a gap to the displayed value.
Cancelling with `Esc` or `Ctrl-C` does not save. Existing non-empty configs
continue through normal config loading, including parse errors; CLI commands
and non-interactive launches do not show this setup.

## Editing the saved file

`skills-manager config edit` opens the saved TOML file directly, without
parsing or rewriting it, so invalid TOML can still be corrected. It first
opens the file through the operating system's default file association. If
that fails, it tries a non-empty `VISUAL` command and then a non-empty
`EDITOR` command. Editor command arguments use Windows command-line parsing on
Windows and POSIX shell-word parsing on Unix. The saved path is passed as one
separate argument; it is made absolute without resolving symlinks. Configured
arguments such as `--wait` are passed through unchanged, and Skills Manager
waits for configured editor processes while preserving their terminal stdio.

`skills-manager config --config PATH edit` uses the explicit path. A missing
file reports the `config init` command and does not create the file; a
directory path is rejected. If the OS association and every configured editor
fail, the error reports those failures and suggests `VISUAL` or `EDITOR`.
The TUI `/config` command uses this same opener. It suspends terminal modes
while the editor runs, then redraws the existing screen; opener errors appear
in the TUI after terminal restoration.

## Override properties

| TOML property | Code default | Behavior |
|---|---|---|
| `skills.import_dir` | `~/skills` | Primary source directory. |
| `skills.additional_scan_dirs` | `[]` | Additional scan roots; replaces the list. |
| `skills.max_scan_depth` | `10` | Maximum parent-directory scan depth. |
| `agents.<id>.display_name` | Catalog display name | CLI/TUI column name; required for custom agents. |
| `agents.<id>.agent_skills_dir` | Catalog global root | Global target; required for custom agents. |
| `agents.<id>.enabled` | Catalog enabled state | Claude and Codex default to `true`; other built-ins default to `false`. New custom agents default to `false`. |
| `agents.<id>.shared_skills_dir_ids` | Catalog shared-target IDs | Replaces the list. A custom agent defaults to `[]`. |
| `shared_targets.<id>.display_name` | `.agents` for the built-in `.agents` target | Display label; required for a custom shared target. |
| `shared_targets.<id>.global_dir` | `~/.agents/skills` for `.agents` | Global shared target path. New custom shared targets default to no global path. |
| `shared_targets.<id>.enabled` | `true` for `.agents` | Whether the shared target is active. New custom shared targets default to `false`. |

The per-harness display names, paths, enablement, and shared-target lists are
listed in the [harness catalog](harness-catalog.md). Other built-in IDs use
those same catalog defaults. `project_dir` is a legacy field: old values still
parse, but fixed project-local discovery ignores them and effective output
omits them.

## Examples

This partial config disables Codex and removes its shared `.agents` target;
omitted Codex fields inherit current defaults, and other agents are disabled:

```toml
[agents.codex]
enabled = false
shared_skills_dir_ids = []
```

Custom agents need an explicit display name and global path. Skills Manager
does not guess project-local paths for custom IDs:

```toml
[agents.local_harness]
display_name = "Local Harness"
agent_skills_dir = "~/.local-harness/skills"
enabled = true
shared_skills_dir_ids = []
```

## Initialization and reset

`skills-manager config init` writes a starter with exactly two sections:
`[skills]` contains `import_dir` and an empty `additional_scan_dirs`; `[agents]`
contains only `claude` and `codex`, each with only `enabled = true`. Its
comments link here. Plain init does not change an existing file's bytes.

`skills-manager config init --force` creates or truncates the selected file to
empty. The next interactive launch then opens first-run setup. This discards
all saved overrides, custom agents, custom shared targets, and extra source
roots. There is no automatic migration, backup, or confirmation prompt; use
`config show --user` to inspect saved TOML before an intentional reset.

Existing configurations must be updated: rename `central_dir` to `import_dir`, `scan_parent_dirs` to `additional_scan_dirs`, agent `global_dir` to `agent_skills_dir`, and `shared_target_ids` to `shared_skills_dir_ids`. Rename the built-in shared target ID `agents` to `.agents`, including its table name `[shared_targets.".agents"]`.

Use `SKILLS_MANAGER_CONFIG` to select a separate configuration file for a process.
CLI integration tests set it to a disposable file on every platform.
