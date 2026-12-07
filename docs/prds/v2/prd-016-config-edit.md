---
title: CLI config editing
summary: Open the saved config through the OS file association or configured editor without rewriting its contents.
status: done
roadmap: v2
---

# CLI config editing

## Goal

Let users edit the actual saved TOML file from the CLI, including invalid TOML,
while preserving its contents and path semantics.

## Requirements

- Add `skills-manager config edit` and honor `config --config PATH edit`.
- Try the OS file association first. On failure, try non-empty `VISUAL` then
  `EDITOR` commands, retaining their arguments.
- Parse editor commands with Windows command-line rules on Windows and POSIX
  shell-word rules on Unix. Pass the absolute config path as one argv item and
  preserve symlink names.
- Preserve terminal stdio for configured editors and report launch or non-zero
  exit failures helpfully.
- Open saved bytes without parsing, serializing, creating, or resetting TOML.
  Missing files must show a `config init` hint without launching; directories
  must be rejected.

## Decisions

- Use `open` for platform file associations, enabling its Windows
  `shellexecute-on-windows` backend and not its `insecure` feature.
- Use `shell-words` on non-Windows systems and `windows-args` on Windows.
- Resolve relative edit paths with `std::path::absolute`, without canonicalizing
  symlinks. Append the path separately to the editor argv.
- Keep the CLI edit command as the shared launcher; the TUI `/config` command
  reuses it without adding an application editor setting.

## Progress notes

- 2026-12-07: TUI `/config` now opens the saved file through the shared CLI
  launcher, suspends terminal modes while it runs, and returns to the current
  screen with opener failures shown in the TUI.
- 2026-11-15: The test-first RED attempt failed to compile because the new
  `edit_config_with` behavior did not exist yet. Focused GREEN passed all nine
  config unit tests, the CLI parser
  test, and the missing/directory CLI integration test. Full
  `cargo test --locked` passed (293 unit and 38 CLI tests); `cargo check
  --locked`, Clippy with warnings denied, `cargo fmt -- --check`, and
  `git diff --check` passed. The Unix fake editor records `--wait`, a spaced
  flag value, and a quote/metacharacter path as separate argv items, then
  exits 37 and verifies the failure is reported. Native Windows parser and
  ShellExecute GUI validation were unavailable because only the macOS target
  is installed.

## Tasks

- [x] Add `config edit` with the OS association and `VISUAL`/`EDITOR` fallback.
- [x] Keep the saved file opaque and reject missing or directory targets.
- [x] Document behavior, platform parsing, and path handling.
- [x] Add CLI and controlled launcher/editor regressions.
- [x] Run focused and full validation; preserve all changes unstaged and uncommitted.
