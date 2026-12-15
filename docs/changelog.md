# Changelog

## 2026-12-15

| Time | Change | Docs |
|---|---|---|
| 2026-12-15 | Added native Windows CI, isolated CLI config tests, and Windows x64 ZIP release packaging. | `../README.md`, `features/homebrew-distribution.md`, `features/configuration.md` |

## 2026-12-07

| Time | Change | Docs |
|---|---|---|
| 2026-12-07 21:25 | Streamlined agent instructions and corrected setup, scanning, CLI, and product documentation. | `../AGENTS.md`, `AGENTS.md`, `../README.md`, `features/configuration.md`, `features/skill-source-scanning.md`, `features/human-readable-cli-workflow.md`, `bigpicture.md`, `roadmap.md`, `adr/adr-001-technology-stack.md` |
| 2026-12-07 18:05 | Made setup path inputs editable and saved only selected agents. | `features/configuration.md` |
| 2026-12-07 17:36 | Simplified running from source with `cargo run`. | `../README.md` |
| 2026-12-07 17:36 | Updated the README to describe the expanded agent catalog and inventory navigation. | `../README.md`, `features/harness-catalog.md` |
| 2026-12-07 17:36 | Explained configuration folder benefits and upgrade steps in the README. | `../README.md`, `features/configuration.md` |
| 2026-12-07 12:00 | Renamed configuration properties and the built-in shared directory ID. | `features/configuration.md` |
| 2026-12-07 11:49 | Removed the PRD directory and obsolete roadmap links. | `roadmap.md`, `AGENTS.md` |
| 2026-12-07 09:57 | Made TUI `/config` open the saved file through the shared launcher and restore the active screen. | `README.md`, `features/configuration.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-016-config-edit.md` |

## 2026-11-16

| Time | Change | Docs |
|---|---|---|
| 2026-11-16 08:57 | Made `config init --force` clear the config so interactive launch returns to first-run setup. | `README.md`, `features/configuration.md`, `prds/v2/prd-017-first-run-setup.md`, `roadmap.md` |

## 2026-11-15

| Time | Change | Docs |
|---|---|---|
| 2026-11-15 21:02 | Added three-step first-run setup before the initial inventory scan, with safe cancel and catalog-based harness selection. | `README.md`, `features/configuration.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-017-first-run-setup.md`, `roadmap.md` |
| 2026-11-15 12:43 | Added `config edit` with OS association priority, platform-aware editor fallback, and opaque absolute config-path arguments. | `README.md`, `features/configuration.md`, `features/human-readable-cli-workflow.md`, `prds/v2/prd-016-config-edit.md`, `roadmap.md` |
| 2026-11-15 12:22 | Clarified concise saved, effective, and defaults config views; completed the exact minimal starter shape. | `README.md`, `features/configuration.md`, `features/human-readable-cli-workflow.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-015-config-overrides.md`, `roadmap.md` |
| 2026-11-15 00:45 | Superseded: temporarily made plain `config show` print code defaults when no file exists. | `README.md`, `features/configuration.md`, `features/human-readable-cli-workflow.md`, `prds/v2/prd-015-config-overrides.md` |
| 2026-11-15 00:31 | Added sparse config overrides, effective/user/default views, and explicit reset to a minimal starter. | `README.md`, `features/configuration.md`, `features/human-readable-cli-workflow.md`, `features/harness-catalog.md`, `features/inventory-and-exposure-resolution.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-015-config-overrides.md`, `prds/v2/prd-014-harness-catalog.md`, `roadmap.md` |

## 2026-11-14

| Time | Change | Docs |
|---|---|---|
| 2026-11-14 11:28 | Added the 27-entry harness catalog, dynamic inventory columns, fixed project-local discovery, and source-linked documentation. | `README.md`, `features/harness-catalog.md`, `features/human-readable-cli-workflow.md`, `features/inventory-and-exposure-resolution.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-014-harness-catalog.md`, `roadmap.md` |
| 2026-11-14 10:17 | Reorganized the README around capabilities, Homebrew installation, and first use; linked detailed guides, retained shell update instructions in the Homebrew guide, and corrected TUI filter and batch-selection documentation. | `../README.md`, `features/assistant-style-tui-shell.md`, `features/homebrew-distribution.md` |

## 2026-11-02

| Time | Change | Docs |
|---|---|---|
| 2026-11-02 13:32 | Prepared v0.1.8, including the Homebrew startup update notice fix. | `Cargo.toml`, `Cargo.lock` |
| 2026-11-02 13:13 | Fixed startup update detection for Homebrew’s formatted JSON output. | `src/update.rs` |
| 2026-11-02 12:33 | Prepared v0.1.7 with `/import_repo` and `import-repo`, GitHub tree URLs scanning the whole default-branch repository, and same-origin reuse without fetching. | `README.md`, `features/git-source-import.md` |
| 2026-11-02 11:47 | Completed the PRD-009 follow-up implementation; functional checks and independent review passed. Required Docker screenshots were unavailable, leaving overall verification Inconclusive for visual evidence. | `prds/v2/prd-009-git-url-import-into-managed-source-directory.md`, `roadmap.md` |
| 2026-11-02 11:19 | Documented the PRD-009 follow-up command names, whole-repository GitHub tree import, and separate source and exposure confirmations; final verification remains pending. | `README.md`, `features/git-source-import.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-009-git-url-import-into-managed-source-directory.md`, `roadmap.md` |

## 2026-10-31

| Time | Change | Docs |
|---|---|---|
| 2026-10-31 | Prepared v0.1.6 with the merged Homebrew update and TUI restart fixes. | `Cargo.toml`, `Cargo.lock` |
| 2026-10-31 | Prepared v0.1.5 and require release retries to use the matching tag ref so artifact attestations stay tag-bound. | `Cargo.toml`, `Cargo.lock`, `README.md`, `features/homebrew-distribution.md`, `../.github/workflows/release.yml`, `../scripts/release_contract.rb` |
| 2026-10-31 | Moved the ARM64 release build to `macos-15`, keeping the macOS 14.0 deployment target during the `macos-14` runner brownout. | `features/homebrew-distribution.md`, `../.github/workflows/release.yml` |
| 2026-10-31 | Bumped the package version to `0.1.4` to prepare the next patch release. | `Cargo.toml`, `Cargo.lock` |
| 2026-10-31 | Reduced source scans to one Git origin lookup per repository per scan; added deterministic performance and freshness regression tests. | `features/skill-source-scanning.md` |
| 2026-10-31 | Added keyboard-driven selection contract tests for i/x/F, prevented import/remove cursor fallback from ineligible checks, and added a shared-interaction rule to AGENTS.md. | `features/inventory-and-exposure-resolution.md`, `prds/013-broken-skills.md` |
| 2026-10-31 | Fixed F ignoring checked skills: all checked broken skills now share one confirmed repair plan, with per-skill source choices. | `features/inventory-and-exposure-resolution.md`, `prds/013-broken-skills.md` |
| 2026-10-31 | Consolidated moved skills into one TUI row with the current source and folder changed/removed broken reasons. | `features/inventory-and-exposure-resolution.md`, `prds/013-broken-skills.md` |
| 2026-10-31 | Added broken global skill warnings, Tab filter and confirmed F repair or removal; import explains broken targets. | `features/inventory-and-exposure-resolution.md`, `prds/013-broken-skills.md`, `roadmap.md`, `README.md` |

## 2026-09-13

| Time | Change | Docs |
|---|---|---|
| 2026-09-13 13:29 | Added global `o200k_base` discovery-metadata estimates per enabled agent to the TUI status feed, with deterministic global-row filtering and refresh-aware states. | `README.md`, `features/context-budget-visibility.md`, `features/assistant-style-tui-shell.md`, `prds/012-context-budget-visibility.md`, `roadmap.md` |

## 2026-08-29

| Time | Change | Docs |
|---|---|---|
| 2026-08-29 15:37 | Bumped the package to `0.1.3` and made local release preparation reject a stale or inconsistent `Cargo.lock`. | `README.md`, `features/homebrew-distribution.md`, `scripts/local-release.sh` |
| 2026-08-29 13:26 | Added `scripts/local-release.sh` to validate the Cargo version and create/push the matching release branch and tag. | `README.md`, `features/homebrew-distribution.md`, `scripts/local_release_test.rb` |
| 2026-08-29 12:00 | Added asynchronous Homebrew update notices and `/update` restart flow in the TUI. | `README.md`, `features/homebrew-distribution.md` |

## 2026-08-23

| Time | Change | Docs |
|---|---|---|
| 2026-08-23 11:00 | Added a manually dispatched ARM64 macOS 15 smoke gate for immutable Homebrew release archives. | `features/homebrew-distribution.md`, `../.github/workflows/release-smoke.yml` |
| 2026-08-23 11:39 | Expanded the release smoke gate to the documented ARM64 macOS 14/15/26 and Intel macOS 15/26 matrix. | `features/homebrew-distribution.md`, `../.github/workflows/release-smoke.yml` |
| 2026-08-23 08:48 | Added a local visual-check skill that requires Docker-hosted Playwright and documents the inventory row-height invariants. | `.agents/skills/visual-check-playwright-docker/` |
| 2026-08-23 08:23 | Re-rendered multi-skill inventory rows with full glyph height so `code-review` and `release-notes` are no longer clipped. | `README.md`, `assets/skills-manager-inventory.png` |
| 2026-08-23 08:08 | Regenerated the README inventory screenshot without the selected-row highlight while preserving the expanded skill fixture. | `README.md`, `assets/skills-manager-inventory.png` |
| 2026-08-23 07:51 | Simplified repository updates to the `u` shortcut and made `Esc` return from review to the loaded list. | `README.md`, `features/assistant-style-tui-shell.md`, `features/git-source-import.md` |

## 2026-08-22

| Time | Change | Docs |
|---|---|---|
| 2026-08-22 20:28 | Initialized `jboczek/homebrew-tap` with the guarded publisher, native ARM64/Intel formula checks, and protected `main`. | `features/homebrew-distribution.md`, `../homebrew-distribution/tap/` |
| 2026-08-22 19:00 | Added the macOS Homebrew release contract, native archive workflow design, and shared-tap publisher template. | `features/homebrew-distribution.md`, `../homebrew-distribution/` |
| 2026-08-22 19:27 | Refreshed the README around the TUI and added publication-ready home and inventory screenshots. | `README.md`, `assets/skills-manager-home.png`, `assets/skills-manager-inventory.png` |
| 2026-08-22 22:45 | Made the repository-update shortcut resilient to terminal Alt mappings and stripped Command modifiers. | `README.md`, `features/assistant-style-tui-shell.md`, `features/git-source-import.md` |
| 2026-08-22 20:30 | Made `/list` repository-update checks asynchronous, hid failed-fetch noise, and moved the green Cmd+U notice to one agent-column line. | `README.md`, `features/assistant-style-tui-shell.md`, `features/git-source-import.md` |
| 2026-08-22 19:02 | Added TUI detection and review of remote repository commits, with Cmd+U and confirmed fast-forward-only pull. | `README.md`, `features/assistant-style-tui-shell.md`, `features/git-source-import.md` |

## 2026-07-12

| Time | Change | Docs |
|---|---|---|
| 2026-07-12 20:44 | Completed PRD-007 v4: unified the interactive list and discovery views, added filter cycling and safe discovery imports, and removed interactive `/scan`. | `README.md`, `features/assistant-style-tui-shell.md`, `features/inventory-and-exposure-resolution.md`, `prds/v1/done/prd-007-v4-unified-list-view.md`, `roadmap.md` |

## 2026-06-21

| Time | Change | Docs |
|---|---|---|
| 2026-06-21 20:10 | Removed stale warnings for ignored legacy `project_dir` values while keeping legacy configs parseable and normalized output free of those fields. | `README.md`, `features/human-readable-cli-workflow.md`, `features/inventory-and-exposure-resolution.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-008-global-execution-context.md`, `roadmap.md` |

## 2026-06-13

| Time | Change | Docs |
|---|---|---|
| 2026-06-13 00:06 | Implemented PRD-009 managed Git source import with preview-before-mutation, temporary clone scanning and cleanup, strict same-origin reuse, CLI/TUI skill selection, and staged exposure confirmation. | `README.md`, `features/git-source-import.md`, `prds/v2/prd-009-git-url-import-into-managed-source-directory.md`, `roadmap.md` |

## 2026-06-12

| Time | Change | Docs |
|---|---|---|
| 2026-06-12 23:38 | Split global TUI inventory rows into separate source-repository groups while preserving project grouping and per-row scope. | `README.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-008-global-execution-context.md`, `roadmap.md` |
| 2026-06-12 23:28 | Corrected PRD-008 inventory semantics: list now shows only actual global and read-only project-local exposures, uses fixed project conventions, preserves source paths and project context, and blocks local mutation. | `README.md`, `features/skill-source-scanning.md`, `features/inventory-and-exposure-resolution.md`, `features/human-readable-cli-workflow.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-008-global-execution-context.md`, `roadmap.md` |
| 2026-06-12 15:17 | Implemented PRD-008 global execution context with absolute path validation, ignored legacy project targets, CWD-invariant inventory and plans, shared CLI/TUI diagnostics, and no TUI directory or branch context. | `README.md`, `features/skill-source-scanning.md`, `features/inventory-and-exposure-resolution.md`, `features/human-readable-cli-workflow.md`, `features/assistant-style-tui-shell.md`, `prds/v2/prd-008-global-execution-context.md`, `roadmap.md` |
| 2026-06-12 13:40 | Added the complete V2 PRD set for global execution, managed Git source import, and conservative manual-install migration, with roadmap links and implementation order. | `README.md`, `roadmap.md`, `prds/v2/prd-008-global-execution-context.md`, `prds/v2/prd-009-git-url-import-into-managed-source-directory.md`, `prds/v2/prd-010-manual-install-migration.md` |
| 2026-06-12 12:24 | Reframed V2 around globally launched, current-directory-independent operation, removed arbitrary project targeting, moved completed TUI follow-ups into V1, and aligned completed V1 statuses. | `AGENTS.md`, `bigpicture.md`, `roadmap.md`, `prds/v1/prd-002-configuration-and-agent-definitions.md`, `prds/v1/prd-006-safe-import-and-removal-plans.md`, `prds/v1/prd-007-v2-assistant-style-tui-table-actions.md`, `prds/v1/prd-007-v3-source-grouped-tui-tables.md` |

## 2026-06-11

| Time | Change | Docs |
|---|---|---|
| 2026-06-11 22:59 | Included global and project-local `.agents/skills` entries in list inventory with legacy config migration and Codex/Copilot mapping. | `README.md`, `features/inventory-and-exposure-resolution.md`, `prds/v1/prd-007-v3-source-grouped-tui-tables.md`, `roadmap.md` |
| 2026-06-11 22:04 | Widened the PRD-007 v3 list and scan skill-name columns by approximately 25%. | `README.md`, `features/assistant-style-tui-shell.md`, `prds/v1/prd-007-v3-source-grouped-tui-tables.md`, `roadmap.md` |
| 2026-06-11 00:23 | Implemented PRD-007 v3 source-grouped TUI tables with privacy-safe labels, collapsed navigation, refresh preservation, and skill-only actions. | `README.md`, `features/assistant-style-tui-shell.md`, `prds/v1/prd-007-v3-source-grouped-tui-tables.md`, `roadmap.md` |

## 2026-06-03

| Time | Change | Docs |
|---|---|---|
| 2026-06-03 23:04 | Implemented PRD-007 v2 TUI table actions with slash suggestions, shared table navigation, scan selection, import/remove shortcuts, refresh, and staged-plan safety tests. | `README.md`, `features/assistant-style-tui-shell.md`, `prds/v1/prd-007-v2-assistant-style-tui-table-actions.md`, `roadmap.md` |
| 2026-06-03 22:18 | Created the PRD-007 v2 follow-up for slash command suggestions, natural TUI table scrolling, scan-table navigation, and table-driven import/remove shortcuts. | `prds/v1/prd-007-v2-assistant-style-tui-table-actions.md`, `roadmap.md` |
| 2026-06-03 21:46 | Documented the assistant-style TUI shell, updated README default-run guidance, and aligned TUI duplicate/context and global help/quit key behavior. | `AGENTS.md`, `README.md`, `features/assistant-style-tui-shell.md`, `prds/v1/prd-007-assistant-style-tui-shell.md`, `roadmap.md` |
| 2026-06-03 15:15 | Documented the human-readable CLI workflow, updated README command guidance, and required exact `yes` confirmation before physical-copy removal. | `README.md`, `features/human-readable-cli-workflow.md`, `prds/v1/prd-005-human-readable-cli-workflow.md`, `roadmap.md` |
| 2026-06-03 14:48 | Documented inventory and exposure resolution, updated `list` README guidance, and added duplicate-context/shared `.agents` verification. | `README.md`, `features/inventory-and-exposure-resolution.md`, `prds/v1/prd-004-inventory-and-exposure-resolution.md`, `roadmap.md` |
| 2026-06-03 14:27 | Added read-only skill source scanning output with skill paths, moved PRDs under `docs/prds/`, and documented the scan feature. | `README.md`, `features/skill-source-scanning.md`, `prds/v1/prd-003-skill-source-scanning.md`, `roadmap.md` |

## 2026-06-01

| Time | Change | Docs |
|---|---|---|
| 2026-06-01 00:19 | Implemented the human-readable CLI workflow for import, remove, and doctor, plus shared command helpers and CLI coverage for ambiguous and missing skills. | `prds/v1/prd-005-human-readable-cli-workflow.md`, `roadmap.md` |

## 2026-05-31

| Time | Change | Docs |
|---|---|---|
| 2026-05-31 09:30 | Implemented inventory building and `list`, including exposure resolution for symlinks and physical copies, duplicate disambiguation, and CLI coverage for missing config and empty targets. | `features/inventory-and-exposure-resolution.md`, `prds/v1/prd-004-inventory-and-exposure-resolution.md` |
| 2026-05-31 08:38 | Added the Rust CLI/TUI foundation crate, placeholder command routing, and the initial verification test suite. | `README.md`, `features/v1/prd-001-rust-project-foundation.md` |

## 2026-05-30

| Time | Change | Docs |
|---|---|---|
| 2026-05-30 22:21 | Flattened the V1 PRDs into a single version folder and updated roadmap links to the new flat paths. | `prds/v1/prd-001-rust-project-foundation.md`, `prds/v1/prd-002-configuration-and-agent-definitions.md`, `prds/v1/prd-003-skill-source-scanning.md`, `prds/v1/prd-004-inventory-and-exposure-resolution.md`, `prds/v1/prd-005-human-readable-cli-workflow.md`, `prds/v1/prd-006-safe-import-and-removal-plans.md`, `prds/v1/prd-007-assistant-style-tui-shell.md`, `roadmap.md` |
| 2026-05-30 22:05 | Created ADR-001 and ADR-002 from the engineering guidelines, enriched PRDs 001/002/006/007 with the missing technical, safety, and UI details, and added ADR cross-reference links back into the guidelines. | `adr/adr-001-technology-stack.md`, `adr/adr-002-dependency-policy.md`, `adr/README.md`, `prds/v1/prd-001-rust-project-foundation.md`, `prds/v1/prd-002-configuration-and-agent-definitions.md`, `prds/v1/prd-006-safe-import-and-removal-plans.md`, `prds/v1/prd-007-assistant-style-tui-shell.md`, `skills_manager_rust_guidelines.md` |
