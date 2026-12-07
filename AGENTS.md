# AGENTS.md

## Instructions

1. Start implementation with TDD: start with a unit test to cover what should be implemented.
2. After writing code, list what could break and suggest tests to cover it.
3. When there is a bug, start by writing a test that reproduces it, then fix it until the test passes.
4. Every time the user corrects the agent, add a new rule to this file so it does not happen again.
5. Minimum code that solves the problem. Nothing speculative. Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.
    No features beyond what was asked.
    No abstractions for single-use code.
    No "flexibility" or "configurability" that wasn't requested.
    No error handling for impossible scenarios.
    If you write 200 lines and it could be 50, rewrite it.
6. Touch only what you must. Clean up only your own mess.
7. After implementation, ask yourself: "Am I proud of this code? Would I want to show it to a senior engineer?" If not, rewrite it until you are.
8. `/docs/AGENTS.md` is a set of rules for maintaining the documentation in this repository. Follow these rules when updating docs or suggesting doc changes. 
9. When completing PRD work, update the README, matching `docs/features/` document, PRD status/progress notes, roadmap status, and changelog before considering the branch complete.
10. After the user approves implementation with `yolo`, continue through TDD, implementation, verification, and commits without requesting additional approval between phases.
11. Do not infer exposure scope from a skill's source path or from the absence of exposures. Model discovered source state and agent exposure state separately before rendering inventory.
12. `/scan` shows the complete configured source catalog. `/list` shows only real agent exposures, including global and project-local exposures; project-local paths must include enough project-path context to distinguish them from global targets.
13. Discover project-local exposures in repositories containing `SKILL.md` under both configured source root types. Use fixed agent directory conventions, classify physical project-local skill directories as local to their containing repository, and resolve symlink sources when possible.
14. Project-local exposures are read-only inventory. Do not allow import, remove, detach, or physical deletion actions for them. The fixed `.agents/skills` convention grants effective availability to Codex and Copilot.
15. TUI list groups represent repositories, not scope buckets. Group global exposures by source repository and project-local exposures by containing project; keep `global` and `project-local` in the scope column.
16. Broken-skill detection, warnings, filtering and repair apply only to global exposures. Project-local exposures remain outside this mechanism.
17. In TUI inventory, a broken global skill and its discovered replacement with the same repository path and skill name share one row. Show the unique current Source and distinguish `broken (folder changed)` from `broken (removed)`; preserve original exposure paths for repair.
18. F must honor all checked broken global skills, using the cursor row only when nothing is checked. Resolve each ambiguous source before reviewing one combined plan; never apply intermediate choices.
19. Before adding or changing a list action, inspect existing selection, filtering, grouping, and read-only contracts. Checked rows take precedence; use the cursor only when no rows are checked, never because filtering checks leaves no eligible rows. Preserve action-specific eligibility. Add keyboard-driven regression scenarios for zero, one, and multiple checks with the cursor on an unchecked row; verify exact plan targets, apply/cancel effects, and protected rows. Check these contracts for every affected action, not only the newly added shortcut.

20. When a user reports that a keyboard shortcut still does not work, reproduce the terminal-delivered key event variants in tests before changing the shortcut matcher.

21. When using Herdr, include the user's explicitly requested session on every command; do not rely on the active-session default.

22. Keep CLI `config show` concise by default: print saved TOML exactly as stored, or the init hint when no file exists. `--user` is the same saved-TOML view; `--effective` alone prints validated resolved settings; `--defaults` prints bundled defaults; these view flags are mutually exclusive. The generated starter must contain exactly `[skills]` with `central_dir` and `scan_parent_dirs = []`, plus `[agents.claude]` and `[agents.codex]`, each with only `enabled = true`. Plain init writes this starter only when no file exists and preserves existing bytes. This rule does not change the TUI's effective config view.
23. `config init --force` creates or truncates the selected config to an empty file so the next interactive launch opens first-run setup. Cover force behavior with temporary config paths; never run it against a real user config.
24. When the user explicitly requests work in an existing worktree, use that worktree and do not create or switch branches or worktrees, even if default isolation or feature-branch guidance suggests otherwise.



Before implementation, make a plan and add it to temp file named after the PRD `/docs/temp/prd-xxx-plan.md`. The plan should be a step-by-step outline of how the implementation will proceed and what files need to be modified. Add the plan file but do not commit it.

## Feature branches
- Create a new branch for each feature or bugfix, named after the PRD or issue it addresses (e.g., `prd-001-{feature-name}` or `issue-123`).
- Use simple, descriptive commit messages that explain the "what" and "why" of each change.
- Avoid large, monolithic commits. Instead, break your work into smaller, logical commits that are easier to review and understand.
- Never commit files you did not create or change. Always run `git diff --cached --stat` before committing to verify only intended files are staged.
- Never commit files under `docs/temp/` or `docs/preview/` — these are ignored by `.gitignore` and must stay local only.
25. Generated configuration must show every enabled agent, including agents enabled by default, using minimal agent entries.
26. First-run setup must omit unchecked agents, including default-enabled agents, and they must remain disabled after reload.
27. Render the setup input cursor without inserting a gap into the displayed value.
