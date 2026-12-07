# Skills Manager

> See every skill, source, and agent exposure in one terminal-first workflow.

## Homebrew

Install the native macOS release from the shared tap:

```bash
brew install jboczek/tap/skills-manager
```

At startup, the TUI checks Homebrew for a newer version without blocking the
skill scan. When one is available it displays the version in the header; enter
`/update` to fetch it, install it, and restart the application. To update from
the shell instead:

```bash
brew update
brew upgrade skills-manager
```

The formula is maintained in the public [jboczek/homebrew-tap](https://github.com/jboczek/homebrew-tap) repository. The first release supports Apple Silicon and Intel Macs; Linux, Windows, bottles, and casks are not included.

Prepare a new release from a clean, synchronized `main` checkout with:

```bash
./scripts/local-release.sh
```

The helper reads the package version through Cargo metadata, requires it to be
greater than the latest published `vX.Y.Z` tag, verifies that `Cargo.lock` is
synchronized with `Cargo.toml`, creates `release/vX.Y.Z` from `origin/main`,
and pushes the matching tag after the branch. The tag starts the release
workflow automatically.

To retry an existing release, dispatch from the matching tag ref so artifact
attestations remain bound to that tag:

```bash
tag=vX.Y.Z
gh workflow run release.yml --ref "$tag" --field tag="$tag"
```

## Assistant-style TUI
Skills Manager is a Rust CLI/TUI for discovering directories that contain
`SKILL.md` and managing their exposures to configured harnesses. It builds
one privacy-safe inventory, groups skills by source repository, and shows the
exact filesystem plan before a mutation is applied.

## TUI at a glance

Run `skills-manager` without a subcommand to open the full-screen assistant
interface. On the first interactive launch, a short setup asks where to keep
Internet-imported skills, which repository folders to scan, and which agent
applications to enable. The prompt, status feed, grouped inventory, and
keyboard hints stay in one place, so the common workflow never leaves the
terminal.

<p align="center">
  <img src="docs/assets/skills-manager-home.png" width="960" alt="Skills Manager assistant home screen with command suggestions">
</p>

From `/list`, the unified inventory combines real exposures with discovered
skills that are not exposed yet. Groups start collapsed; expand one to see
repository-relative skill paths, agent availability, scope, and connection
type.

The status feed also estimates global discovery metadata with `o200k_base`.
For example:

```text
• Estimated tokens (global): Claude Code ~776 (36 skills) · Codex ~6394 (201 skills) · GitHub Copilot ~1568 (72 skills)
```

These are directional estimates of exposed global `SKILL.md` metadata. Project-
local rows and skill bodies are excluded; the CLI `list` and `scan` output is
unchanged.

<p align="center">
  <img src="docs/assets/skills-manager-inventory.png" width="960" alt="Skills Manager unified inventory grouped by source repository">
</p>

The table renders `SKILL`, `SOURCE`, the configured enabled harnesses, `SCOPE`,
and `CONNECTION`. The TUI shows at most four harness columns at once; use `[` and
`]` to page through more. Project-local rows are visible but read-only, while
discovery-only rows can be imported without implying an existing exposure.

## Highlights

- Browse global and project-local skill exposures together with unexposed
  discoveries.
- Group large inventories by repository with bounded, privacy-safe path
  labels.
- Import from a selected discovery or add a managed Git source from the TUI.
- Preview staged import and removal plans before touching the filesystem.
- Keep CLI commands available for scripts, diagnostics, and non-interactive
  workflows.

## Quick start

Requirements: Rust stable and an interactive terminal.

```bash
git clone https://github.com/jboczek/skills-manager.git
cd skills-manager

# First interactive launch opens the guided setup when config is missing.
cargo run
```

The setup defaults the imported-skills folder to `~/skills`. Repository folders
are optional; leaving them blank skips that extra scan while the app still
checks the imported-skills folder and enabled agent folders. Choose one or more
of the bundled harnesses, then press Enter to Save / Finish. `Esc` or `Ctrl-C`
cancels without saving. Existing non-empty configs continue to load normally.

For a CLI-only starter, `skills-manager config init` writes `[skills]` with
`central_dir = "~/skills"` and an empty `scan_parent_dirs`, plus
`[agents.claude]` and `[agents.codex]` with `enabled = true`. Other harness
settings come from the bundled catalog and are inherited when omitted. Edit
the TOML to change saved values, then launch the TUI again. See the
[configuration property reference](docs/features/configuration.md) for
overrides and the [harness catalog](docs/features/harness-catalog.md) for
supported locations and their sources. `config init --force` clears the
selected config to an empty file so the next interactive launch opens setup.

For a release build:

```bash
cargo build --release
./target/release/skills-manager
```

## TUI workflow

### Command palette

Press `/` from an empty prompt. The palette provides:

```text
/list                         Browse exposed and discovered skills
/import_repo [URL]            Add a managed Git source from a URL
/config                       Open the saved config
/help                         Show commands and keybindings
/update                       Install the latest Homebrew version and restart
/quit                         Exit Skills Manager
```

`/import_repo` without an argument opens a URL form; with a URL it opens the
preview directly. Press `Enter` or `Tab` to continue from the command menu,
`Esc` to cancel. If validation or acquisition fails, the URL field stays
editable so you can correct it and retry. A GitHub tree URL such as
`https://github.com/example/skills/tree/main/skills` resolves to the repository
root. Skills Manager clones its default branch and scans the whole repository.
Source acquisition and skill exposure have separate confirmations; cancelling
exposure keeps the source without adding agent links.

### Inventory navigation

| Key | Action |
|---|---|
| `Up` / `Down` | Move through visible source groups and skill rows. |
| `Left` / `Right` | Collapse a group, expand it, or move to its first skill. |
| `[` / `]` | Page through enabled harness columns when they do not all fit. |
| `Tab` | Cycle `Full`, `Only exposed`, and `Only discovered not applied`. |
| `Space` | Check or uncheck a skill row for a batch action. |
| `i` | Import the selected skill or checked skills to enabled agents. |
| `x` | Remove a selected global exposure; discovery-only and project-local rows are protected. |
| `F` | Review repairs for checked broken global skills, or the cursor row when nothing is checked. |
| `u` | Review missing commits and update the selected repository after confirmation. |
| `r` | Refresh the list while keeping the active filter and matching selection. |
| `Esc` | Cancel the current flow and return home. |
| `?` | Open help from an empty prompt. |
| `q` | Quit from an empty prompt. |

For `i`, `x`, and `F`, checked rows take precedence over the cursor. If none of the checks qualify, the action does not fall back to an unchecked cursor row. Every mutation requires plan confirmation; cancelling preserves the links.

When a global repository has commits on its origin that are not in the local checkout, `/list` checks in the background and shows a green repository-update notice. `u` reviews missing commit subjects; `y` runs a fast-forward-only pull and refreshes the list. `Esc` returns from the review to the loaded list without pulling.

### Safe mutations

Import and remove use the same staged-plan flow as the CLI:

1. Select a skill row and start the action.
2. Review the paths and operations in the rendered plan.
3. Confirm before applying it.
4. Let the app rescan and show the resulting inventory.

Symlink removals detach the exposure without deleting the source skill.
Removing a physical copy is marked as destructive and requires an additional
exact `yes` confirmation.

## CLI commands

The CLI is the scriptable fallback for the same configured source and target
model:

```bash
skills-manager scan
skills-manager list
skills-manager doctor

skills-manager config init
skills-manager config init --force
skills-manager config path
skills-manager config edit
skills-manager config show
skills-manager config show --user
skills-manager config show --effective
skills-manager config show --defaults

skills-manager import-repo https://github.com/example/skills.git
skills-manager import repo-a/code-review --to claude,codex
skills-manager remove repo-a/code-review --from claude
```

`import-repo` requires a repository address and replaces `source add` without
an alias. It accepts HTTPS and SSH URLs, including GitHub tree URLs, which
resolve to the repository root and scan the whole repository from its default
branch. The existing `import <skill>` command still exposes a selected skill.

`scan` is read-only. `list` reports current exposures, `doctor` checks the
global setup, and `import` / `remove` print a plan and ask for confirmation
before applying filesystem changes.

## Configuration

The active configuration contains three small pieces:

- `skills.import_dir`: the primary source directory scanned first.
- `skills.additional_scan_dirs`: additional parent directories to scan.
- `skills.max_scan_depth`: the bounded recursive scan depth, defaulting to
  `10`.

Active paths must be absolute or begin with `~`; relative paths are rejected
before scanning or plan creation. The config defines enabled harness targets
and the shared `.agents/skills` target used by the catalogued harnesses that
discover it automatically. Saved TOML can contain only the values you want to
override; omitted built-in fields inherit code defaults and saved files are
not migrated or rewritten. `config show` prints saved TOML exactly as stored;
`config show --user` keeps that view as an explicit alias. `--effective`
validates and prints resolved settings, using code defaults without creating a
file when none exists; `--defaults` prints bundled defaults. Plain show and
`--user` print a `config init` hint when no file exists. Plain `config init`
preserves an existing file; `config init --force` clears it so the next
interactive launch opens first-run setup, discarding its previous contents.
See the
[configuration property reference](docs/features/configuration.md) for every
override and default, and the [harness catalog](docs/features/harness-catalog.md)
for supported paths and sources.

`config edit` opens the saved TOML with its OS file association first, then
tries non-empty `VISUAL` and `EDITOR` commands if that launch fails. It opens
the saved file directly, including invalid TOML. Missing files show a
`config init` hint; `config --config PATH edit` edits the specified file.
The TUI `/config` command uses the same opener and restores the terminal before
returning to the current screen.

## Development

Run the standard checks before submitting a change:

```bash
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --all-targets --all-features -- -D warnings
```

Product context and durable feature notes live in [`docs/`](docs/), including
the [TUI feature notes](docs/features/assistant-style-tui-shell.md) and the
[roadmap](docs/roadmap.md).

### Broken skills

In TUI `/list`, Tab includes **Only broken** for dangling global symlinks. A red `!` marks affected repositories; broken skill rows are red with connection `broken`. Press **F** on a broken row to review repairs for all its broken agent links. Replacements come from the original repository; choose when ambiguous. With no replacement, the plan offers symlink removal only. Confirm before applying; source directories are preserved. Project-local exposures are excluded.

Moved global skills appear once in TUI inventory: match by repository path and skill directory name, combine existing global exposures, and suppress the separate discovery row. Show the unique current source with `broken (folder changed)`, or `broken (removed)` when no replacement is found. Keep the row red while any link is broken. If multiple replacements exist, retain the old Source until the user chooses in F; never guess. Original link targets remain available in the repair preview.

F uses all checked broken global skills; only when nothing is checked does it use the cursor row. Healthy and project-local checks are left unchanged. Resolve ambiguous sources separately for each skill, then review and confirm one combined repair/removal plan. Cancelling before confirmation changes no links.
