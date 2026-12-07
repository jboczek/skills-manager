---
title: Harness catalog and dynamic inventory
summary: Add a source-linked built-in harness catalog, dynamic inventory columns, and fixed project-local discovery while preserving explicit configuration.
status: done
roadmap: v2
---

# Harness catalog and dynamic inventory

## Context

Skills Manager originally used a small fixed set of agent columns and project
paths. Harnesses use different global and project-local conventions, and a
fixed three-agent model cannot represent the wider catalog without hard-coded
output or guessed filesystem behavior.

This PRD records a V2 follow-up. Its `014` identifier is separate from the
planned V3 roadmap item 014, Repository health and update awareness.

## Scope supersession

The no-merge statements below describe PRD-014 as delivered and are superseded
by [PRD-015](prd-015-config-overrides.md): saved TOML remains unchanged, while
runtime config now inherits omitted built-in fields from code defaults and
applies sparse user overrides. The completion notes and verification evidence
below remain historical records of PRD-014.

## Goal

Ship a source-linked catalog of 27 built-in harnesses. Use catalog metadata for
fresh defaults and known project-local paths, render inventory columns from
configured enabled agents, and preserve existing configuration as parsed.

## Non-goals

- Automatically enabling every built-in harness.
- Migrating existing configs or merging new catalog entries into them.
- Guessing project-local paths for arbitrary custom agent IDs.
- Treating undocumented or unverified shared-root behavior as supported.
- Allowing mutations to project-local exposures.

## User stories

1. As a user, I want a fresh config to enable only Claude and Codex, so the
   initial inventory stays focused.
2. As a user, I want to enable other catalogued harnesses and see their
   configured names in CLI and TUI inventory columns.
3. As a user, I want the TUI to page through many enabled harnesses without
   changing Left/Right source-group navigation.
4. As a user, I want project-local inventory to use verified fixed roots and
   remain read-only.
5. As a user, I want source links for catalog locations and discovery claims.

## Requirements

- Define the 27 built-in harnesses in catalog metadata with global roots,
  project roots, shared-root discovery declarations, and source references.
- Fresh defaults enable Claude and Codex; every other built-in starts disabled.
- Parse existing configurations as written without adding catalog entries or
  changing enabled states.
- Render CLI agent columns from configured enabled agents, using display names
  for headers and IDs for inventory matching.
- Render at most four TUI agent columns at a time. `[` and `]` page through
  additional enabled agents; Left and Right retain group and skill navigation.
- Size TUI columns responsively and keep long names bounded and aligned.
- Discover project-local exposures from fixed catalog roots in repositories
  under both configured source-root types. Keep physical local skills local to
  their containing repository and resolve symlink sources when possible.
- Treat `.agents/skills` as a shared root only when catalog metadata declares
  its automatic discovery. Keep `.gemini/config/skills` global-only.
- Keep custom agent IDs global-only and project-local inventory read-only.
- Document all roots with source links and state the research date.

## Success criteria

- A fresh config enables only Claude and Codex and retains all built-in
  definitions.
- Existing config serialization and enabled states do not acquire defaults.
- CLI and TUI availability columns match configured enabled agents, including
  custom global-only IDs.
- Narrow TUI layouts remain readable; paging preserves checked items, cursor,
  and group expansion.
- Project-local discovery uses only declared roots and cannot be mutated.
- The feature document links the official source for every catalog entry and
  distinguishes verified, opt-in, unverified, and undocumented behavior.

## Implementation decisions

- Keep built-in definitions in one fixed catalog; do not add a plugin system.
- Keep shared targets separate from agent columns and match availability by
  agent ID.
- Do not infer scope from source paths or missing exposures.
- Do not include unverified shared-root behavior in effective availability.
- Preserve the existing catalogued compatibility roots for Codex, Copilot, and
  Devin.
- Use Herdr's official installed agent-start list as the basis for 24 entries;
  include `commandcode`, `crush`, and `prime` as agent-native extras.

## Progress notes

- 2026-11-14: Implemented the 27-entry catalog, dynamic CLI/TUI columns,
  fixed project-local discovery, bracket paging, and regression coverage.
- 2026-11-14: Updated README, feature documentation, roadmap, changelog, and
  this PRD.
- 2026-11-14: Final verification after strengthening the fresh-default
  assertion: `cargo test --locked config::tests::default_config_has_expected_agents`
  passed (1 test), and `cargo test --locked` passed (280 unit and 31 CLI tests).
  `cargo fmt -- --check` and `git diff --check` passed on the final tree.
  Earlier `cargo check --locked` and
  `cargo clippy --all-targets --all-features -- -D warnings` passed; no
  production code changed afterward.
- 2026-11-14: Independent final review found no material defects and confirmed
  all 23 file hashes matched at review start and end. Nonblocking limitation:
  CLI column padding in `src/output.rs` counts bytes, so wide or combining
  Unicode in custom display names can misalign columns. Suggested follow-up
  validation: a CLI example using wide and combining Unicode display names.

## Tasks

- [x] Add built-in harness metadata and fresh-default enabled states.
- [x] Render CLI inventory columns from configured enabled agents.
- [x] Render responsive TUI columns and add bracket paging.
- [x] Discover project-local exposures from fixed catalog roots as read-only.
- [x] Add regressions for defaults, custom agents, fixed local roots, and TUI
  paging and selection preservation.
- [x] Publish source-linked feature documentation and update README, roadmap,
  and changelog.
- [x] Run the complete Rust checks and review the final diff.
