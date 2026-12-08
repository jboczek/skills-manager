# Assistant-style TUI Shell

The assistant-style TUI shell is the default interactive Skills Manager experience. Running `skills-manager` without a subcommand opens a full-screen terminal interface for browsing unified skill state, importing skills, removing exposures, opening config, and reading help.

## Launch

Run:

```bash
skills-manager
```

In an interactive terminal, the app enters a ratatui/crossterm alternate-screen UI. In non-interactive contexts, it exits successfully instead of trying to take over stdin/stdout.

When the config file is missing or whitespace-only, an interactive launch first
asks for the imported-skills folder, optional repository folders, and enabled
agent applications. This runs before the first inventory scan. Use `Shift-Tab`
to go back without losing entered values. `Esc` or `Ctrl-C` cancels without
saving; Enter on Step 3 saves the setup and opens the normal home screen.

## Layout

The shell uses fixed regions:

- header with app name and purpose
- status feed with loaded skill and agent counts plus global discovery-token estimates
- main content panel for the current mode
- sticky prompt labeled `Skills`
- footer with mode-specific shortcuts

The prompt remains visible across modes. It does not inspect or display the launch directory or Git branch. Pressing `/` from an empty prompt opens command suggestions with short descriptions.

## Commands

Supported prompt commands:

```text
list
/list
/import_repo [URL]
config
/config
help
/help
/update
quit
/quit
q
```

Unknown commands keep the user in the shell and show an error message with a help hint.

The slash suggestion menu lists `/list`, `/import_repo [URL]`, `/config`, `/help`, `/update`, and `/quit`. `/config` opens the saved file through the OS association, then the configured editor fallback; the TUI restores its terminal and current screen afterward. `/import_repo` without an argument opens the repository URL form; with an argument it opens the preview. `Tab` completes the selected command suggestion, `Enter` submits it, and `Esc` cancels. An invalid URL or acquisition failure returns to the editable URL field. `/source_add` is removed without an alias. Import and remove of individual skills remain table actions; `/import` and `/remove` guide users to those row shortcuts.

`/update` installs the latest Homebrew version and restarts the app. See
[Homebrew distribution](homebrew-distribution.md#in-app-updates) for details.

## Modes

Home mode shows loaded skill and enabled-agent counts with suggested commands.
After the inventory is loaded, the status feed adds an `Estimated tokens
(global)` line for every enabled configured agent. Values are prefixed with
`~` because they count only directional discovery metadata estimates.

List mode is the sole TUI browser. `/list` refreshes one source catalog and its exposure inventory, then opens Full with one collapsed group per repository. Full contains every real global or project-local inventory row plus each discovered source skill with no real exposure. A discovered source is de-duplicated only by canonical source identity; exposure scope and agent availability are never inferred from its path.

Global exposure rows are grouped by source repository; project-local rows are grouped by their containing project. Expanding a group reveals privacy-safe source paths. Agent columns follow enabled configured agents and their display names. A discovery-only row renders `-` for each agent and scope, and `not exposed` for connection. At most four harness columns are visible; `[` and `]` page through additional enabled agents while Left and Right continue source-group navigation. Tab cycles Full, Only exposed, Only discovered not applied, and Only broken. Skill and source columns shrink responsively so a harness remains readable in a narrow terminal. The complete fixed paths and source links are in the [harness catalog](harness-catalog.md).

Repository-backed groups use the canonical repository root as identity. Repositories with the same folder name remain separate and receive distinguishing safe path context. Unresolved sources use their privacy-safe source container as identity, so unrelated `unknown` rows are not merged. Display labels omit standard home-directory prefixes and user names.

`/config` opens the saved config without parsing or rewriting it. Sparse saved values inherit code defaults; the CLI offers saved, effective, and bundled-default views. See the [configuration property reference](configuration.md).

Help mode lists prompt commands and key behavior.

Repository source import starts with `/import_repo`. Its preview shows the normalized repository URL, destination, and whole-repository scan scope. A GitHub tree URL is reduced to its repository root; Skills Manager clones the default branch and ignores the branch and subdirectory in the pasted URL. After source acquisition, the user selects skills and confirms their agent exposures in the existing staged workflow. Cancelling that exposure step keeps the source and creates no agent links.

Skill exposure through `import` mode is reached from table shortcuts or existing flow state. It guides the user through ambiguity resolution, target-agent selection, staged plan preview, confirmation, apply, rescan, and result rendering.

Remove mode is reached from table shortcuts or existing flow state. It guides the user through exposure selection when needed, staged plan preview, confirmation, apply, rescan, and result rendering.

Repository-update mode is reached with `u` from a repository group or one of its skill rows when a background origin check finds missing commits. Its green one-line list notice begins in the first agent column, and failed checks do not surface Git stderr. The mode lists the short commit IDs and subjects, then runs a fast-forward-only pull after the user enters `y`; `Esc` returns to the already loaded list without pulling.

## Key Behavior

The implemented V1 key behavior is:

- `Enter`: submit prompt input or confirm the current guided step
- `Esc`: cancel the current action and return home
- `?`: open help when the prompt is empty
- `q`: quit when the prompt is empty
- `Up` / `Down`: move through command suggestions or visible source/skill rows
- `Right`: expand a collapsed source group, or select the first child of an expanded group
- `Left`: select a skill's parent source group, or collapse an expanded group
- `/`: open slash command suggestions from an empty prompt
- `Tab`: cycle Full, Only exposed, Only discovered not applied, and Only broken when the prompt is empty and the command menu is closed
- `Space`: check or uncheck skill rows for batch actions
- `i`: import selected or checked discovery skills, or add missing enabled-agent exposures for global skills
- `x`: remove selected or checked global exposures, choosing exposures when needed
- `F`: review repairs for checked broken global skills, or the cursor row when nothing is checked
- `r`: refresh the active list while retaining its filter and matching selection/group expansion
- `u` when an update is present: review missing commits for the selected repository and confirm its update
- `[` / `]`: page backward or forward when enabled harness columns do not all fit
- `Ctrl-C`: quit

All source groups start collapsed. Refresh preserves expansion for source identities that still exist, and resize events keep the selected visible row within the viewport. Pressing `i` or `x` on a group row asks the user to select a skill inside the group.

Discovery-only rows can be checked for batch import but cannot be removed.
For `i`, `x`, and `F`, checked rows take precedence over the cursor; only when
nothing is checked does the action use the cursor row. Ineligible checks never
redirect an action to an unchecked cursor row. Import and remove reject
project-local checks; repair ignores healthy and project-local checks.

### Broken global skills

A red `!` marks repositories with broken global links. Broken rows are red and
distinguish `broken (folder changed)` from `broken (removed)`. Press `F` to
resolve replacement choices and review one combined repair or removal plan.
With no replacement, only removal of the broken symlink is offered. Cancelling
before confirmation changes no links. See
[inventory and repair details](inventory-and-exposure-resolution.md#broken-global-links)
for source matching and ambiguity handling.

## Safety

Import and remove shortcuts use the same shared staged plan and apply modules as the CLI. Filesystem changes are not applied until the user confirms the rendered plan.

Imports create symlink exposures for selected enabled agents and skip existing target paths rather than overwriting them.

Removals detach symlinks without deleting source skills. Physical-copy removals are visually distinguished as destructive and require a second exact `yes` confirmation before deletion.

Project-local list rows are read-only. Import and remove shortcuts report the restriction without entering a mutation flow or building a change plan.

Discovery-only rows are protected from removal. They expose no implied availability or scope; importing one or a checked batch still uses the normal plan preview and confirmation flow.

After a plan is applied, the TUI refreshes inventory and renders the resulting state.

The TUI resolves and validates the same global context as the CLI before scanning, inventory construction, or plan creation.

## Boundaries

This shell does not include arbitrary table-cell editing, rich config editing, arbitrary project targeting, or stable machine-readable output.
