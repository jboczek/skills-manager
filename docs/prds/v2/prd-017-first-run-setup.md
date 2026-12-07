---
title: First-run setup
summary: Guide first-time interactive users through source folders and enabled harnesses before inventory loading.
status: done
roadmap: v2
---

# First-run setup

## Goal

Make the first interactive launch useful without requiring users to understand
configuration internals. Collect where imported skills should live, optional
repository scan folders, and which catalog harnesses are enabled before any
inventory/source scan starts.

## Requirements

- Show setup only on an interactive bare launch when config is missing or
  whitespace-only. Existing non-empty configs retain normal parsing and error
  behavior; explicit CLI and non-interactive flows are unchanged.
- Step 1 asks in plain language for the folder that stores Internet-imported
  skills, defaulting to `~/skills`.
- Step 2 accepts zero or more folders that contain repositories. An empty list
  disables the extra scan while the imported-skills folder and enabled agent
  folders remain scanned.
- Step 3 lists every shared `AGENT_CATALOG` entry with all boxes initially
  unchecked. Up/Down moves, Space toggles, one or more agents are required, and
  the paths remain summarized on this final step.
- Enter on Step 3 explicitly saves and finishes. Esc or Ctrl+C cancels at any
  step without saving or creating directories. Shift+Tab navigates back while
  preserving values.
- Validate paths through the existing config logic. Keep the normal list
  selection/action contracts unchanged and restore terminal state on cancel or
  errors.

## Decisions

- Use the existing catalog and `Config` model as the only harness/config
  sources of truth.
- Keep this as a three-step flow; the final agent screen summarizes paths and
  contains the explicit Save / Finish action.
- Use a compact, truncated path summary only when full wrapping would leave no
  visible agent row; normal terminal sizes retain full paths.

## Progress notes

- 2026-11-16: Clarified `config init --force` to leave an empty config so the
  next interactive launch returns to first-run setup; added startup and CLI
  regression coverage for existing and missing config paths.
- 2026-11-15: Implemented the setup form and startup gate. Focused tests cover
  startup states, selection, path editing, cancellation, persistence races,
  path-validation errors, and terminal sizing. The 80×24-to-80×8 long-path
  regression keeps the validation error and selected agent visible. The final
  `cargo test --locked` passed 314 library and 38 CLI tests.
- `cargo fmt -- --check`, `cargo check --locked`, and
  `cargo clippy --locked --all-targets -- -D warnings` passed.
- Live PTY acceptance evidence, performed by the task leader, is recorded at
  `/Users/jakub.boczkowski/.agent-outputs/personal/sm-first-run-setup/artifacts/live-pty-01a1e097-01b9-7322-8fcd-4c223b4df3d8.md`. It verifies cancel/no-write, zero-selection rejection, exact Claude-only persistence, normal startup on the next launch, and clean terminal exit.

## Tasks

- [x] Add first-run setup before inventory/source scanning.
- [x] Reuse the shared harness catalog and config validation.
- [x] Preserve values on Back and leave configs untouched on Cancel.
- [x] Add key, persistence, resize, and small-terminal regression coverage.
- [x] Update the README, feature docs, roadmap, and changelog.
- [x] Run final focused and full checks after implementation.
