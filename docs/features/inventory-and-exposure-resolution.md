# Inventory And Exposure Resolution

Inventory resolution shows which discovered skills are available to each configured agent and how each exposure is connected.

Run:

```bash
skills-manager list
```

The command requires a config file. If no config exists, it prints a `skills-manager config init` hint. With config present, inventory is rebuilt from real filesystem state every time the command runs.

## Data Sources

Inventory combines:

- configured source roots from `[skills]`, used to build the source catalog
- read-only scan results for directories containing `SKILL.md`, used to identify sources and managed repositories
- enabled configured agent target directories
- enabled shared target directories referenced by those agents
- fixed project-local target directories inside scanned Git repositories
- symlinks and physical directories found in those target paths

All source and global target paths are resolved from validated global configuration. The launch directory does not contribute inventory rows or targets. Project-local targets come only from repositories represented by configured scan results, using fixed conventions:

- `.claude/skills` exposes skills to Claude
- `.codex/skills` remains a Codex compatibility path
- `.github/skills` exposes skills to Copilot; legacy `.copilot/skills` remains supported
- Other project roots are the fixed paths listed in the [harness catalog](harness-catalog.md)
- `.agents/skills` is discovered only for agents whose catalog entry declares project shared-root support

There is no persistent inventory database.

## Output

The list output renders only skills with at least one real agent exposure. Source-only scan results remain visible through `skills-manager scan` and do not create list rows.

Agent availability columns use the display names of configured enabled agents. The other columns are:

- `SKILL`: display namespace, usually `repo-name/skill-name`
- `SOURCE`: source repository name, or `unknown`
- `SCOPE`: `global` or `project-local`
- `CONNECTION`: `symlink`, `physical`, `missing`, or `unknown`

Fresh defaults enable Claude and Codex; other built-in harnesses start
disabled. Sparse saved configs inherit omitted fields from code defaults and
keep explicit values. Loading does not migrate or rewrite the saved TOML. See
the [configuration property reference](configuration.md) and [complete
harness locations and source matrix](harness-catalog.md).

Unknown Git provenance is valid inventory state and renders as `unknown`.

## TUI Unified Browse View

The standalone `skills-manager list` and `skills-manager scan` commands keep their separate output contracts. The interactive TUI instead uses `/list` as one browser over both data sets. It refreshes the source catalog and inventory from the same scan, then offers Full, Only exposed, and Only discovered not applied views.

Full retains every inventory row and adds each discovered source whose canonical source path has no real exposure. Discovery-only rows do not become inventory rows: their agent and scope columns are `-`, their connection is `not exposed`, and they can be checked for batch import but cannot be removed. Global and project-local inventory rows remain distinct even when they resolve to the same source.

For `i`, `x`, and `F`, checked rows take precedence over the cursor; cursor fallback is permitted only when nothing is checked. An ineligible selection never redirects the action to an unchecked cursor row. Import and remove reject project-local checks; F ignores healthy and project-local checks. Remove ignores discovery-only checks and reports when no removable exposure is selected. Keyboard regression tests cover zero, one and multiple checks across repositories, exact preview paths, confirmation, cancellation and protected rows using temporary filesystem fixtures.

## Effective Availability

Configured enabled agents are rendered using their display names. Config-only
shared targets such as `.agents` are never rendered as agent columns or command
targets.

When an agent references the shared `.agents` target in config, skills found
in global `~/.agents/skills` contribute to its effective availability. The
built-in catalog associates this global target only with harnesses whose
automatic discovery is established. One shared exposure can mark every
configured agent mapped to that target.

Legacy `project_dir` values still parse but are ignored. Project-local inventory is derived from scanned repositories and fixed conventions, not those legacy fields.

## Connections And Scope

Inventory distinguishes symlink exposures from physical copies. For symlinks, the link itself is inspected first, and the resolved target is used only to identify source metadata. Later removal flows must be able to remove a link without deleting the source skill.

Configured agent and shared target directories, including `~/.agents/skills`, render as `global`. Fixed targets inside scanned repositories render as `project-local`.

Global and project-local exposures of the same source are separate rows. The same source exposed in two projects also produces two rows. Project-local rows retain their actual source while carrying the containing project path as exposure context. Physical project-local skills use their containing repository as source; symlinks use their resolved source when available.

Project-local rows are read-only. Import, remove, detach, and physical deletion actions are available only for global rows.

## Duplicate Names

Rows with the same display namespace are not collapsed. The output numbers them as `(1)`, `(2)`, and includes source path, origin, or exposure path context in the source column so later import/remove flows can ask the user to choose the intended skill.

Example:

```text
SKILL            SOURCE                          CLAUDE   CODEX    COPILOT  SCOPE     CONNECTION
(1) repo-a/docs  repo-a/skills/docs              -        ✓        -        global          symlink
(2) repo-a/docs  repo-a/skills/docs              -        ✓        ✓        project-local   symlink
```

## Safety

`skills-manager list` is read-only. It does not create, delete, link, clone, import, remove, or persist skill files.

Configuration validation completes before source scanning or target inspection. Relative active paths fail instead of resolving against CWD.

## Broken global links

Global symlinks whose targets no longer exist remain in inventory with `broken` connection and their original repository provenance when recoverable from the old target path. They do not grant effective agent availability or contribute to context estimates. Project-local exposures are outside broken detection and repair.

TUI Tab cycles Full, Only exposed, Only discovered not applied, Only broken. A red `!` precedes repository groups containing broken rows; broken rows render red with `broken` connection. Press F on a broken row to review changes for all its broken agent links (shared physical links appear only once).

Find replacement directories with the same skill directory name inside the original repository. A unique match is proposed; multiple matches require choosing a full source path. Without a match, propose removing the broken symlinks only. No matching across unrelated repositories. Preview includes old and new targets, agent and link paths. Applying requires confirmation; Esc or a negative answer preserves links. Source directories are never removed. Recheck link identity and source availability before applying; report partial failures and refresh inventory. Import encountering broken targets directs users to F.

Moved global skills appear once in TUI inventory: match by repository path and skill directory name, combine existing global exposures, and suppress the separate discovery row. Show the unique current source with `broken (folder changed)`, or `broken (removed)` when no replacement is found. Keep the row red while any link is broken. If multiple replacements exist, retain the old Source until the user chooses in F; never guess. Original link targets remain available in the repair preview.

F uses all checked broken global skills; only when nothing is checked does it use the cursor row. Healthy and project-local checks are left unchanged. Resolve ambiguous sources separately for each skill, then review and confirm one combined repair/removal plan. Cancelling before confirmation changes no links.
