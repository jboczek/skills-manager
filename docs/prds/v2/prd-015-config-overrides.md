---
title: Sparse config overrides and reset
summary: Keep built-in defaults in code, resolve sparse user overrides, and provide explicit views and a minimal-config reset.
status: done
roadmap: v2
---

# Sparse config overrides and reset

## Goal

Make the built-in harness catalog easy to configure without copying every
catalog path into the user file. Treat saved TOML as field-level overrides,
show both effective and source values, and provide an explicit reset to a
minimal starter.

## Non-goals

- Automatically migrating or rewriting an existing config.
- Guessing project-local paths for custom agent IDs.
- Adding a generic config framework or dependencies.
- Changing inventory, project-local read-only, selection, action, or paging
  behavior.

## Requirements

- Keep built-in defaults and catalog metadata in code.
- Inherit every omitted value from code defaults; explicit `false`, empty
  strings, and empty lists remain explicit overrides.
- Replace lists by ID; do not append user values to catalog lists.
- Preserve explicit values in full existing configs, including legacy
  `project_dir` parsing and ignored behavior.
- Require custom agents to specify `display_name` and `global_dir`; default
  their `enabled` value to `false` and shared-target list to empty. Do not infer
  project-local paths.
- Keep effective runtime `Config` distinct from sparse input.
- Make `config show` print saved TOML exactly as stored, or an init hint when
  no file exists. Keep `--user` as an explicit alias for this view.
- Add `config show --effective` for validated resolved TOML after defaults and
  saved overrides are combined. Without a saved file, it prints full code
  defaults without creating a file. Keep `--defaults` as the bundled-defaults
  view. Make the three view flags mutually exclusive.
- Make plain `config init` write a minimal starter with exactly `[skills]`
  (`central_dir`, `scan_parent_dirs = []`) and `[agents.claude]` plus
  `[agents.codex]` (each containing only `enabled = true`), while preserving
  existing bytes. `config init --force` replaces any existing file, including
  invalid TOML, with exactly this starter and no prompt, backup, or migration.
- Keep `--force` valid only on `config init`.
- Document every override property, defaults/inheritance, list replacement,
  custom-agent syntax, and reset data loss. Link the reference from README and
  from starter comments.
- Update the matching feature docs, roadmap, changelog, and PRD-014 scope note.

## Decisions

- Sparse input is parsed into override-specific structs, then merged over
  `Config::default_config()` to retain one resolved runtime model.
- New custom agents are disabled unless explicitly enabled and start with no
  shared targets; display name and global path are required.
- Plain `config show` and `--user` print stored bytes as text without parsing;
  both print the init hint when no file exists. `--effective` parses and
  validates the saved config, or resolves code defaults when no file exists.
  `--defaults` remains independent of file presence.
- The exact starter shape is shared by plain init and force reset. Users
  inspect saved content before an intentional reset.

## Progress notes

- 2026-11-15: Added RED tests that reproduced sparse parse rejection and
  rejected `config init --force`; implemented sparse field overlays, explicit
  list replacement, custom-agent validation, minimal init, force reset, and the
  three config views. Focused config unit tests and 15 config CLI tests pass.
- 2026-11-15: Leader independent smoke with the built binary and an isolated
  `/private/tmp` config passed minimal init, sparse Codex overrides, inherited
  27-entry catalog, byte-preserving plain init, raw `--user`, `--defaults`, and
  force reset of invalid TOML. The real user config was untouched.
- 2026-11-15: Final `cargo test --locked` passed (284 unit and 35 CLI tests),
  `cargo check --locked` passed, `cargo clippy --all-targets --all-features --
  -D warnings` passed, and `cargo fmt -- --check` plus `git diff --check` passed.
- 2026-11-15 (superseded user correction): An interim review fix made plain
  `config show` print defaults when no file existed. The user clarified that
  plain `show` is the concise saved-TOML view; full resolved defaults belong to
  `--effective`. The no-file direct-`Config` regression now covers
  `--effective`, not plain `show`.
- 2026-11-15: RED reproduced the missing starter field, expanded output from
  default `show`, and unknown `--effective`; GREEN added the exact starter
  field and clarified views. Focused init tests passed (4), config view tests
  passed (7), and the mutually-exclusive flag test passed. Full
  `cargo test --locked` passed (284 unit and 37 CLI tests; 321 total), and
  `cargo check --locked`, Clippy with warnings denied, fmt, and diff checks
  passed. TUI config output remains unchanged.

## Tasks

- [x] Resolve sparse skills, agent, and shared-target overrides over defaults.
- [x] Preserve explicit false/empty values, full configs, and legacy behavior.
- [x] Add minimal init, plain preservation, force reset, and config views.
- [x] Document properties, inheritance, custom agents, and reset behavior.
- [x] Update README, feature docs, PRD-014 supersession note, roadmap, and
  changelog.
- [x] Run final full suite, fmt, check, clippy, and diff verification.
