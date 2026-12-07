# Roadmap: Skills Manager

## Summary

This roadmap turns the Skills Manager product direction into sequenced build slices. The product should become a terminal-first skill exposure manager: one local interface for seeing which skills exist, where they came from, which agents can use them, and what filesystem changes will happen before an import or removal is applied.

V1 proves the core local workflow. V2 removes current-directory-dependent behavior and adds managed remote imports and migration before any context-budget or sharing work.

V1 PRDs live under `docs/prds/v1/`, V2 PRDs live under `docs/prds/v2/`, and both are linked from their roadmap items below.

## Source Context

- `docs/bigpicture.md`
- `docs/interview.md`
- `docs/skills_manager_rust_guidelines.md`
- Current repository state: Rust CLI/TUI crate with configuration, source scanning, inventory/list, safe import/remove plans, human-readable CLI workflow, and source-grouped assistant-style TUI tables implemented.

## Roadmap Principles

- Deliver a manually useful local workflow before adding remote source acquisition or migration.
- Make filesystem state and pending changes visible before every mutation.
- Keep the product model focused on effective agent availability, not internal folder mechanics.
- Treat Skills Manager as a globally launched application whose behavior comes from configuration, not the current working directory.
- Build the crate and domain model simply enough for V1 without prematurely splitting a Rust workspace.
- Prefer independently valuable slices that can each become a focused PRD or implementation plan.

## Target Outcome

Skills Manager should let a power user launch one global terminal UI, inspect their local skill inventory across enabled configured harnesses, import selected skills from discovered source repositories, detach exposures safely, and trust that the tool will not hide or guess destructive filesystem changes.

## V1 - Manual but useful exposure workflow

### Version Goal

Create the first usable Rust CLI/TUI that can discover skills, show effective availability across configured agents, and safely apply basic import/remove exposure changes.

**Status:** Complete.

### Roadmap Items

### 001 - Rust project foundation

- **Type:** Technical enabler
- **Outcome:** The project can be built, tested, linted, and evolved as a native Rust CLI/TUI application.
- **Description:** Create the initial single-crate Rust project, fixed dependency set, basic module layout, lockfile, and minimal command routing for local development.
- **Why now:** Every later roadmap item depends on having a working crate and agreed module boundaries.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-001-rust-project-foundation.md`](prds/v1/prd-001-rust-project-foundation.md)
- **Dependencies:** None known.
- **Validation signal:** `cargo check --locked`, `cargo test --locked`, formatting, and clippy can run successfully on the empty foundation locally.
- **Status:** Done.
- **Notes / risks:** Dependency policy needs care because the guidelines require maintained crates but avoid releases newer than 14 days.

### 002 - Configuration and agent definitions

- **Type:** Capability
- **Outcome:** Users can initialize and inspect the local configuration that defines source roots and agent target paths.
- **Description:** Add config loading, opinionated default config generation, `config init`, `config show`, `config path`, and config-driven agent definitions for Codex, Claude, and Copilot. Shared target folders such as `.agents` stay hidden inside configuration.
- **Why now:** Scanning and exposure logic need explicit source and target paths before they can be safe.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-002-configuration-and-agent-definitions.md`](prds/v1/prd-002-configuration-and-agent-definitions.md)
- **Dependencies:** 001.
- **Validation signal:** A fresh machine can generate a readable TOML config with usable defaults and inspect the resolved paths without mutating skill directories.
- **Status:** Done.
- **Notes / risks:** The UI must treat `.agents` as a technical target, not as the primary product-facing concept.

### 003 - Skill source scanning

- **Type:** Capability
- **Outcome:** Users can discover available skills in configured source locations without changing the filesystem.
- **Description:** Scan `central_dir` and configured parent directories for `SKILL.md`, preserve nested hierarchy, resolve repository roots, and derive origin from `git remote`.
- **Why now:** Import selection only works if the app can reliably find candidate skills first.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-003-skill-source-scanning.md`](prds/v1/prd-003-skill-source-scanning.md)
- **Dependencies:** 001, 002.
- **Validation signal:** `skills-manager scan` finds single-skill, multi-skill, and nested-skill repositories in temp filesystem tests.
- **Status:** Done.
- **Notes / risks:** Recursive scanning must be bounded and must not follow symlinks.

### 004 - Inventory and exposure resolution

- **Type:** Capability
- **Outcome:** Users can see what skills are currently exposed to each configured agent and how each exposure is connected.
- **Description:** Build current inventory from config, source repositories, agent target directories, symlinks, physical copies, and current project-local paths.
- **Why now:** The core product value is visibility before mutation.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-004-inventory-and-exposure-resolution.md`](prds/v1/prd-004-inventory-and-exposure-resolution.md)
- **Dependencies:** 002, 003.
- **Validation signal:** `skills-manager list` shows consolidated rows with skill, source, agent availability, scope, and connection type.
- **Status:** Done.
- **Notes / risks:** Duplicate names and shared target paths can confuse users unless namespace, numbered disambiguation, and effective availability rules are explicit.

### 005 - Human-readable CLI workflow

- **Type:** Feature
- **Outcome:** Users can list, scan, import, remove, and check setup from scriptable commands while the TUI is still maturing.
- **Description:** Add `list`, `scan`, and `doctor` command flows with human-readable tables, plus CLI entry points for import/remove that reuse the safe planning module before any mutation.
- **Why now:** CLI flows are easier to test deeply and provide useful behavior before the full-screen UI is complete.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-005-human-readable-cli-workflow.md`](prds/v1/prd-005-human-readable-cli-workflow.md)
- **Dependencies:** 002, 003, 004, 006 for mutating import/remove behavior.
- **Validation signal:** CLI snapshot tests cover list, scan, and config output; import/remove tests apply changes in temporary directories.
- **Status:** Done.
- **Notes / risks:** CLI must stay secondary and should not force premature JSON or automation contracts.

### 006 - Safe import and removal plans

- **Type:** Capability
- **Outcome:** Users can preview and confirm exactly which symlinks or local copies will change before applying imports or removals.
- **Description:** Introduce staged change plans for exposing skills, detaching symlinks, and deleting physical copies with explicit confirmation rules. This module is implemented before mutating CLI or TUI flows call it.
- **Why now:** Trust in mutation safety is the central V1 adoption requirement.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-006-safe-import-and-removal-plans.md`](prds/v1/prd-006-safe-import-and-removal-plans.md)
- **Dependencies:** 004.
- **Validation signal:** Tests prove symlink removal never deletes source content, physical copies require explicit confirmation, and inventory is rescanned after mutation.
- **Status:** Done.
- **Notes / risks:** The strongest product failure mode is accidental deletion or a hidden fallback from symlink to copy.

### 007 - Assistant-style TUI shell

- **Type:** UX
- **Outcome:** Running `skills-manager` opens a full-screen terminal experience with a prompt, status feed, command hints, and complete V1 modes.
- **Description:** Implement the TUI layout, home mode, prompt command parsing, help, status feed, unified list/config modes, and complete guided import/remove flows backed by the safe planning module.
- **Why now:** The intended product is terminal-first and assistant-style; V1 is incomplete if the default experience is only direct CLI commands.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-007-assistant-style-tui-shell.md`](prds/v1/prd-007-assistant-style-tui-shell.md)
- **Dependencies:** 004, 005, 006.
- **Validation signal:** A user can launch the app, inspect status, browse the unified list or config, complete import/remove with staged plan review and confirmation, and quit cleanly from the TUI.
- **Status:** Done.
- **Notes / risks:** Table navigation and row actions were completed by follow-up item 011.

### 011 - Assistant-style TUI table actions

- **Type:** UX
- **Outcome:** Users can discover TUI commands, navigate source-grouped rows, and start import/remove actions from selected rows.
- **Description:** Add slash command suggestions, natural list scrolling, table-driven import/remove shortcuts, active table refresh, and staged change review.
- **Why now:** This follow-up completed the high-frequency interaction model before V1 was declared finished.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-007-v2-assistant-style-tui-table-actions.md`](prds/v1/prd-007-v2-assistant-style-tui-table-actions.md)
- **Dependencies:** 006, 007.
- **Validation signal:** A user can open slash suggestions, navigate list rows, refresh the active list, and start import/remove from selected rows while still reviewing staged plans before applying changes.
- **Status:** Done.
- **Notes / risks:** Fast actions retain the same staged-plan safety guarantees as CLI and guided TUI flows.

### 007 v3 - Source-grouped TUI tables

- **Type:** UX
- **Outcome:** Users can browse large TUI result sets as compact, privacy-safe source groups instead of flat skill tables.
- **Description:** Group TUI rows by source, collapse every group by default, add Left/Right tree navigation, widen the first column for skill names, show repository-relative or bounded path context without exposing user-specific absolute paths, and include global and project-local `.agents/skills` inventory targets.
- **Why now:** Table actions made individual rows usable, but large repositories still dominate the initial view and duplicate or unknown source labels remain hard to distinguish.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/prd-007-v3-source-grouped-tui-tables.md`](prds/v1/prd-007-v3-source-grouped-tui-tables.md)
- **Dependencies:** 004, 007, 011.
- **Validation signal:** The unified list opens as a collapsed source overview, expands and collapses consistently with arrow keys, distinguishes duplicate sources with safe path context, retains skill-level actions, and shows `~/.agents/skills` entries as global Codex/Copilot availability.
- **Status:** Done.
- **Notes / risks:** Group identity and fallback path shortening must remain stable without leaking home-directory prefixes. Legacy `.agents` config values must resolve to the standard `.agents/skills` layout without manual migration.

### 007 v4 - Unified TUI list view

- **Type:** UX
- **Outcome:** Users browse exposures and available discoveries in one filterable TUI table.
- **Description:** Make `/list` the sole TUI browser, add Full, Only exposed, and Only discovered not applied views, and keep discovery rows typed so they can be imported but never removed or batch-selected.
- **Why now:** Separate scan and list views forced users to reconcile two representations of the same skill ecosystem.
- **PRD candidate:** Yes. PRD: [`docs/prds/v1/done/prd-007-v4-unified-list-view.md`](prds/v1/done/prd-007-v4-unified-list-view.md)
- **Dependencies:** 004, 007, 011.
- **Validation signal:** `/list` de-duplicates discovered skills against real canonical exposures, Tab cycles the three views, discovery rows use the seven existing columns, and refresh retains matching selection and expansion.
- **Status:** Done.
- **Notes / risks:** Standalone `skills-manager list` and `skills-manager scan` remain separate CLI contracts; only the interactive TUI is unified.

### Version Validation

V1 works locally if a user can initialize default source and target paths, scan discovered skills, browse exposures and discoveries together in the default TUI, import selected skills through explicit plans, remove exposures safely, and use the default experience without needing to understand internal directory topology.

### Key Risks / Assumptions

- Agent directory conventions are stable enough to start with configurable defaults.
- The symlink-first model is acceptable for the target users.
- A single-crate architecture can carry V1 without becoming hard to reason about.
- Users will tolerate editing generated defaults in V1 if config display and diagnostics are clear.

## V2 - Global managed skill library

### Version Goal

Make Skills Manager independent of the launch directory and reduce manual source setup while keeping the same inspectable source-plus-exposure model.

### Roadmap Items

### 008 - Global execution context

- **Type:** Capability
- **Outcome:** Skills Manager behaves the same regardless of the directory from which it is launched.
- **Description:** Remove the current working directory as implicit product context, resolve global mutation targets from explicit configuration, and report read-only project-local exposures inside configured source repositories.
- **Why now:** The application is intended to be installed and launched globally, so shell location must not silently change inventory or mutation behavior.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-008-global-execution-context.md`](prds/v2/prd-008-global-execution-context.md)
- **Dependencies:** 004, 006, 007.
- **Validation signal:** Launching the same configuration from unrelated directories produces the same scan catalog, global plans, and global plus project-local exposure inventory.
- **Status:** Done.
- **Notes / risks:** Active managed paths are absolute after leading-tilde expansion. Legacy project target config parses for compatibility but is ignored silently. List groups are repository-based: global rows use source repositories and project-local rows use containing projects. Project-local rows stay read-only, and no `--project` selector is added.

### 009 - Git URL import into managed source directory

- **Type:** Integration
- **Outcome:** Users can add a new skill source without manually cloning it first.
- **Description:** Clone a provided Git URL into the managed source directory, scan it, and let the user select specific skills to expose.
- **Why now:** V1 intentionally avoids remote code acquisition; V2 can add it after local import semantics are trusted.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-009-git-url-import-into-managed-source-directory.md`](prds/v2/prd-009-git-url-import-into-managed-source-directory.md)
- **Dependencies:** 003, 006, 008.
- **Validation signal:** A user can import from a test Git repository and still preview exposures before applying them.
- **Status:** Done.
- **Notes / risks:** The follow-up uses TUI `/import_repo [URL]` and required CLI `import-repo <address>` without aliases for the former commands. GitHub tree URLs resolve to the repository root; a new clone uses the default branch and scans the whole repository. Source acquisition and exposure remain separately confirmed. Same-origin reuse does not fetch; update checks remain in `/list` → `u`. Functional verification passed (formatting, 273 unit tests, 30 CLI integration tests, clippy, and local-repository TUI PTY end-to-end), and independent code review completed without findings on frozen head `f28d26313998c31a5d3a4d5dd62ab084c7f4b5be`. Required Docker screenshots were unavailable, so overall verification remains Inconclusive for visual evidence; this is not full GREEN.

### 010 - Manual install migration

- **Type:** Capability
- **Outcome:** Users can convert older copied installs into the central source-plus-symlink model.
- **Description:** Detect physical copies, propose a migration plan, preserve source content, and replace target copies with links only after confirmation.
- **Why now:** Migration is useful only after V1 can accurately classify existing exposures.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-010-manual-install-migration.md`](prds/v2/prd-010-manual-install-migration.md)
- **Dependencies:** 004, 006, 008.
- **Validation signal:** A dry migration preview explains exactly what will be moved, linked, or left untouched.
- **Status:** Planned.
- **Notes / risks:** Migration is destructive-adjacent, so ambiguous matches, destination collisions, and unknown layouts remain untouched by default.

### 015 - Sparse config overrides and reset

- **Type:** Capability
- **Outcome:** Users can keep concise config files while inheriting catalog defaults and intentionally reset to a minimal starter.
- **Description:** Resolve field-level user overrides over in-code defaults, expose saved/effective/default config views, and add `config init --force` without automatic migration.
- **Why now:** The 27-entry harness catalog made full generated configs hard to edit and inspect; sparse overrides keep defaults centralized while preserving explicit user settings.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-015-config-overrides.md`](prds/v2/prd-015-config-overrides.md)
- **Dependencies:** 002, PRD-014 (harness catalog).
- **Validation signal:** Tests cover sparse inheritance, list replacement, explicit false/empty values, compatibility, minimal init, and safe reset behavior.
- **Status:** Done.
- **Notes / risks:** `--force` intentionally discards saved overrides and custom config entries.

### 016 - CLI config editing

- **Type:** Capability
- **Outcome:** Users can edit the saved config through their system file association or configured editor.
- **Description:** Add `config edit` with OS association priority and `VISUAL`/`EDITOR` fallback while preserving the saved file and its path.
- **Why now:** Sparse config files need a direct editing flow that leaves invalid TOML intact for repair.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-016-config-edit.md`](prds/v2/prd-016-config-edit.md)
- **Dependencies:** 002, 015.
- **Validation signal:** Tests verify launch priority, editor fallback and argv, unchanged invalid TOML, and no launch or write for missing files or directory targets.
- **Status:** Done.

### 017 - First-run setup

- **Type:** UX
- **Outcome:** First-time interactive users can configure imported-skill storage, optional repository scans, and enabled harnesses before inventory loads.
- **Description:** Add a three-step setup for missing or whitespace-only config, including an empty config created by `config init --force`, using the shared harness catalog and saving only after explicit completion.
- **Why now:** The expanded catalog and sparse config are ready, but new users still need to create and edit TOML before the TUI is useful.
- **PRD candidate:** Yes. PRD: [`docs/prds/v2/prd-017-first-run-setup.md`](prds/v2/prd-017-first-run-setup.md)
- **Dependencies:** PRD-014 (harness catalog), PRD-015 (config defaults).
- **Validation signal:** First interactive launch collects valid paths and one or more harnesses; cancel leaves config untouched; later launch loads the saved config normally.
- **Status:** Done.

### Version Validation

V2 works if users can launch Skills Manager from anywhere, import remote sources without manual cloning, and migrate older installs without losing confidence in what will change.

### Key Risks / Assumptions

- Removing current-directory context does not hide any still-useful global inventory behavior.
- Remote import does not turn the product into a full package manager too early.
- Migration plans can be made understandable enough to trust.

## V3 - Local skill control plane

### Version Goal

Turn Skills Manager from a local exposure utility into a durable control plane for curating, auditing, and sharing agent skill setups.

### Roadmap Items

### 012 - Context budget visibility

- **Type:** Research
- **Outcome:** Users can see a practical estimate of how much context enabled skills consume for each agent.
- **Description:** Estimate context impact from skill descriptions or relevant metadata and show it per configured agent.
- **Why now:** This depends on trusted inventory and real user need; it should not distract from V1/V2 safety and workflow foundations.
- **PRD candidate:** Yes. PRD: [`docs/prds/012-context-budget-visibility.md`](prds/012-context-budget-visibility.md)
- **Dependencies:** 004, 007.
- **Validation signal:** Users can identify obviously overexposed or overly verbose skill setups and make better enablement decisions.
- **Status:** Done.
- **Notes / risks:** Estimates may be approximate because each agent may inject skill context differently.

### 013 - Shareable setup profiles

- **Type:** Capability
- **Outcome:** Users or teams can reproduce a curated skill setup across machines or projects.
- **Description:** Define exportable profiles describing sources, agent targets, and intended exposures without bundling private local paths blindly.
- **Why now:** Sharing only makes sense after the local model is stable and trusted.
- **PRD candidate:** Later. Suggested file: `docs/prds/013-shareable-setup-profiles.md`
- **Dependencies:** 008, 009, 010.
- **Validation signal:** A profile can recreate intended exposures on another machine after path review and confirmation.
- **Notes / risks:** Profiles may expose sensitive repository names or local paths if not designed carefully.

### 014 - Repository health and update awareness

- **Type:** Capability
- **Outcome:** Users can understand whether managed skill sources are stale, dirty, or disconnected from their upstreams.
- **Description:** Add optional repository status visibility such as current branch, dirty state, and available upstream changes.
- **Why now:** V1 explicitly avoids package-manager behavior; this becomes useful only after users rely on central source repositories.
- **PRD candidate:** Later. Suggested file: `docs/prds/014-repository-health-and-update-awareness.md`
- **Dependencies:** 009.
- **Validation signal:** Users can identify stale or locally modified skill sources before sharing or migrating setups.
- **Notes / risks:** This can pull the product toward full version management; keep it informational until demand is proven.

### Version Validation

V3 works if Skills Manager becomes the trusted local place to curate, audit, and reproduce agent skill environments rather than just a safer symlink helper.

### Key Risks / Assumptions

- Advanced visibility is only valuable if users already manage enough skills to need it.
- Team or cross-machine sharing may require security and privacy decisions that are not relevant to V1.
- Repository health can become a product distraction if it turns into a package manager.

## Later / Parking Lot

- Stable machine-readable JSON output for automation use cases.
- Support for harnesses outside the built-in catalog.
- CI, release automation, Homebrew tap, WinGet, and installer scripts after the local V1 workflow is proven.
- Rich config editing inside the TUI.
- Workspace split into multiple crates if the single crate becomes a maintenance problem.

## PRD Candidates

| ID | Roadmap Item | Version | Suggested PRD File | Priority | Status | Dependencies |
|---|---|---|---|---|---|---|
| 001 | Rust project foundation | V1 | [`docs/prds/v1/prd-001-rust-project-foundation.md`](prds/v1/prd-001-rust-project-foundation.md) | High | Done | None |
| 002 | Configuration and agent definitions | V1 | [`docs/prds/v1/prd-002-configuration-and-agent-definitions.md`](prds/v1/prd-002-configuration-and-agent-definitions.md) | High | Done | 001 |
| 003 | Skill source scanning | V1 | [`docs/prds/v1/prd-003-skill-source-scanning.md`](prds/v1/prd-003-skill-source-scanning.md) | High | Done | 001, 002 |
| 004 | Inventory and exposure resolution | V1 | [`docs/prds/v1/prd-004-inventory-and-exposure-resolution.md`](prds/v1/prd-004-inventory-and-exposure-resolution.md) | High | Done | 002, 003 |
| 005 | Human-readable CLI workflow | V1 | [`docs/prds/v1/prd-005-human-readable-cli-workflow.md`](prds/v1/prd-005-human-readable-cli-workflow.md) | Medium | Done | 002, 003, 004, 006 for mutations |
| 006 | Safe import and removal plans | V1 | [`docs/prds/v1/prd-006-safe-import-and-removal-plans.md`](prds/v1/prd-006-safe-import-and-removal-plans.md) | High | Done | 004 |
| 007 | Assistant-style TUI shell | V1 | [`docs/prds/v1/prd-007-assistant-style-tui-shell.md`](prds/v1/prd-007-assistant-style-tui-shell.md) | High | Done | 004, 005, 006 |
| 008 | Global execution context | V2 | [`docs/prds/v2/prd-008-global-execution-context.md`](prds/v2/prd-008-global-execution-context.md) | High | Planned | 004, 006, 007 |
| 009 | Git URL import into managed source directory | V2 | [`docs/prds/v2/prd-009-git-url-import-into-managed-source-directory.md`](prds/v2/prd-009-git-url-import-into-managed-source-directory.md) | Medium | Done | 003, 006, 008 |
| 010 | Manual install migration | V2 | [`docs/prds/v2/prd-010-manual-install-migration.md`](prds/v2/prd-010-manual-install-migration.md) | Medium | Planned | 004, 006, 008 |
| 011 | Assistant-style TUI table actions | V1 | [`docs/prds/v1/prd-007-v2-assistant-style-tui-table-actions.md`](prds/v1/prd-007-v2-assistant-style-tui-table-actions.md) | Medium | Done | 006, 007 |
| 007 v4 | Unified TUI list view | V1 | [`docs/prds/v1/done/prd-007-v4-unified-list-view.md`](prds/v1/done/prd-007-v4-unified-list-view.md) | Medium | Done | 004, 007, 011 |
| 012 | Context budget visibility | V3 | `docs/prds/012-context-budget-visibility.md` | Low | Parking lot | 004, 007 |
| 013 | Shareable setup profiles | V3 | `docs/prds/013-shareable-setup-profiles.md` | Low | Parking lot | 008, 009, 010 |
| 014 | Repository health and update awareness | V3 | `docs/prds/014-repository-health-and-update-awareness.md` | Low | Parking lot | 009 |
| 015 | Sparse config overrides and reset | V2 | [`docs/prds/v2/prd-015-config-overrides.md`](prds/v2/prd-015-config-overrides.md) | Medium | Done | 002, PRD-014 (harness catalog) |
| 016 | CLI config editing | V2 | [`docs/prds/v2/prd-016-config-edit.md`](prds/v2/prd-016-config-edit.md) | Medium | Done | 002, 015 |
| 017 | First-run setup | V2 | [`docs/prds/v2/prd-017-first-run-setup.md`](prds/v2/prd-017-first-run-setup.md) | Medium | Done | PRD-014, PRD-015 |

## V2 Decisions

- Managed sources and mutation targets are global, explicit configuration paths; the launch directory is not product context.
- Relative managed source and global target paths are invalid in V2. Legacy project target fields may be read for compatibility but are not active targets.
- Git source destinations use the repository name. Matching canonical origins are reused without pulling; conflicting or unknown destinations fail without overwrite or suffix guessing.
- Migration candidates are physical skill directories containing `SKILL.md` inside configured global agent targets. Ambiguous or conflicting candidates remain untouched.
- Implementation order is `008`, then `009`, then `010`.

## Change Log

- 2026-11-14: Completed the PRD-014 Harness Catalog follow-up: 27 built-in harnesses, dynamic CLI/TUI columns, fixed project-local discovery, and source-linked locations. This is separate from V3 roadmap item 014, Repository health and update awareness. See the [PRD](prds/v2/prd-014-harness-catalog.md) and [catalog](features/harness-catalog.md).
- 2026-11-15: Completed PRD-015 sparse config overrides, saved/effective/default views, and explicit minimal-config reset. See the [PRD](prds/v2/prd-015-config-overrides.md) and [configuration reference](features/configuration.md).
- 2026-11-15: Completed PRD-016 CLI config editing with OS file-association priority, platform-aware editor fallback, and safe path handling. See the [PRD](prds/v2/prd-016-config-edit.md) and [configuration reference](features/configuration.md).
- 2026-11-15: Added PRD-017 first-run setup for imported skills, optional repository scans, and catalog harness selection. See the [PRD](prds/v2/prd-017-first-run-setup.md) and [configuration reference](features/configuration.md).
- 2026-11-02: Completed the PRD-009 follow-up implementation and functional verification. Independent review passed; Docker screenshots remain unavailable, so overall verification is Inconclusive for visual evidence.
- 2026-07-12: Completed PRD-007 v4: unified the TUI list and source discovery views, added three filter states, preserved safe import/remove boundaries, and removed interactive `/scan`.
- 2026-06-13: Completed PRD-009 managed Git source import with preview, temporary clone validation, strict origin-aware reuse, CLI/TUI selection, and staged exposure delegation.
- 2026-06-12: Added and linked the complete V2 PRD set for global execution, managed Git source import, and conservative manual-install migration.
- 2026-06-12: Reframed V2 around globally launched, current-directory-independent operation; removed arbitrary project targeting, moved completed TUI actions into V1, and aligned V1 statuses.
- 2026-05-19: Added V1 PRD links for roadmap items 001-007 and marked those PRDs as drafted.
- 2026-05-19: Updated PRD Candidates table to include version assignment and ordering dependencies.
- 2026-05-19: Initial roadmap created from Big Picture, interview notes, and Rust engineering guidelines.

## Broken skills — complete (2026-10-31)

[PRD 013](prds/013-broken-skills.md): global dangling-link inventory, red warnings, Tab filter and confirmed F repair/removal flow. Project-local exposures excluded.

PRD 013 follow-up complete: moved global skills share one inventory row with their current source and a broken reason; repair keeps original link paths.

PRD 013 batch correction complete: F honors all checked broken skills, resolves per-skill ambiguity and confirms a combined plan.

PRD 013 selection-contract follow-up: keyboard tests protect checked-row precedence, exact plan/apply targets and cancellation across i/x/F; ineligible checks no longer redirect import or removal to the unchecked cursor.
