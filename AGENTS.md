# Agent guide

Skills Manager is a Rust CLI and terminal UI for discovering skills and managing their exposure to coding agents. Check the relevant [feature documentation](docs/features/) before changing behavior; keep discovery, exposure, and project-local safety contracts intact.

## Development

- Make the smallest change that satisfies the request; avoid unrelated cleanup and speculative features.
- Start implementation with a test. For a bug, reproduce it in a test before fixing it. When a shortcut still fails, test the terminal-delivered key event variants.
- For TUI list actions, review selection, filtering, grouping, and read-only contracts. Test checked rows and cursor fallback, including previews, confirmation, cancellation, and protected rows. See [inventory and exposure resolution](docs/features/inventory-and-exposure-resolution.md).
- Run checks appropriate to the change. The full Rust checks are `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --all-targets --all-features -- -D warnings`. After implementation, report what could break and suggest any additional tests.
- Test `config init --force` only with temporary config paths: it clears the selected file.
- Before implementation, write an uncommitted step-by-step plan and affected files to `docs/temp/prd-xxx-plan.md`, named for the PRD or task.

## Documentation

- Follow [docs/AGENTS.md](docs/AGENTS.md) for documentation changes. When updating the README for recent changes, review the broader feature history and current feature docs, including supported agents.
- When completing PRD work, update the README, relevant feature docs, PRD progress, roadmap, and changelog.
- Review this guide periodically and remove stale or redundant instructions; keep detailed product behavior in feature docs.

## Git and working environment

- Create a feature or bugfix branch named for its PRD or issue. If the user requests an existing worktree, use it without creating or switching branches or worktrees.
- Use focused commits with descriptive messages. Commit only intended files; inspect `git diff --cached --stat` first. Never commit `docs/temp/` or `docs/preview/`.
- After the user approves implementation with `yolo`, continue through tests, implementation, verification, and commits without further phase approvals.
- When using Herdr, include the user's explicitly requested session in every command.
