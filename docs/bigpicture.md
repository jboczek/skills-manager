# Big Picture: Skills Manager

## Summary

Skills Manager is a globally launched, terminal-first devtool for people who use multiple agentic coding tools and want one reliable view of their local skill ecosystem. It should show which skills exist, where they came from, where they are exposed, which agents can use them, and what will change before the user applies an import or removal.

The strategic direction is not a classic package manager. The product is a **skill exposure manager**: source repositories remain understandable and centralized, while configured agent target paths expose selected skills through controlled links or local copies. The built-in catalog now covers 27 agents; custom agents can also be configured.

## Problem / Opportunity

Power users increasingly work across Codex, Claude, Copilot, and repository-local agent workflows. Each tool has its own conventions for skill directories, global scope, and project scope. Today, users have to remember this topology manually, copy files into the right places, and infer whether a skill is actually available to the intended agent.

Skills Manager addresses the visibility and control gap:

- what skills are installed,
- which repository or folder they came from,
- which global or project-local targets expose them,
- whether each exposure is a symlink or physical copy,
- and what disk changes will happen before applying an action.

The opportunity is to make skill management feel like an intentional workflow instead of a set of scattered filesystem habits.

## Users / Stakeholders

Primary users are power users and developers who already work with Git, local repositories, and agent-based development tools. The first stakeholder is the project author, with a broader audience of developers who use more than one agent ecosystem and want local control without maintaining mental maps of every skill directory.

Affected stakeholders include future contributors, because the project needs a simple Rust architecture and clear dependency policy, and users of each supported agent directory, because Skills Manager must respect native conventions rather than hiding them.

## Direction

### V1 — First useful version

V1 should prove that a user can open a terminal UI and answer the core question:

```text
What skills do I have, where do they come from, where are they exposed, and what exactly will change after apply?
```

The first useful local version should:

- scan configured source roots and supported agent directories,
- discover skills by `SKILL.md`,
- show one consolidated row per logical skill where possible,
- distinguish global and project-local scope,
- show effective availability for Codex, Claude, and Copilot,
- show connection type such as symlink or physical copy,
- support selecting specific discovered skills from repositories that contain one or many skills,
- stage import, exposure, detach, and removal changes before applying them,
- after confirmation, actually create the selected exposure in each configured tool target path,
- warn clearly before deleting a physical copy,
- provide editable defaults so a new user can inspect a config immediately instead of starting from empty values,
- keep shared implementation folders such as `.agents` hidden inside configuration rather than presenting them as agents or command targets.

Implementation details such as shared or tool-specific skill folders should stay inside configuration. The product-facing model should remain focused on which tools can use each skill.

The UI should be a full-screen assistant-style TUI, not just a raw table. The table is the control surface, but the product experience should include a command prompt, status feed, hints, and complete interactive flows for `list`, `scan`, `import`, `remove`, `config`, and `help`.

### V2 — Expansion

Once V1 proves the local inventory and exposure model, V2 should remove the current working directory as implicit product context. Skills Manager should behave consistently wherever it is launched, using configured global source and target paths rather than selecting a project from the shell location.

Git URL import into a managed source directory is available. Migrating older manual installs into the central source-plus-symlink model remains planned. Users can inspect pending filesystem changes without arbitrary project targeting.

### V3 — Long-term potential

The long-term opportunity is a local skill control plane for agentic development environments. Skills Manager could become the place where users curate reusable skills, expose them consistently across tools, audit what each project can access, and share repeatable setups across machines or teams.

Context-budget visibility is available as an approximate per-agent estimate of global skill discovery metadata. It excludes project-local skills and skill bodies; actual agent behavior can differ. See [context-budget visibility](features/context-budget-visibility.md).

Sharing, synchronization, and migration remain potential future work; they depend on users trusting the inventory and apply model.

## Key Bets

- Multi-agent users have enough skill-directory friction that a dedicated exposure manager is worth using.
- A source-repository-plus-symlink model is easier to reason about than repeated manual copies.
- Users will trust the tool if it shows staged filesystem changes before applying them.
- A terminal-first assistant-style interface with complete import/remove flows is the right default for the target audience.
- A globally launched application with configured global paths is easier to understand than behavior that changes with the current working directory.
- Codex, Claude, and Copilot conventions are stable enough to support a useful V1 through configurable target paths.
- A simple single-crate Rust application can carry V1 without premature workspace complexity.

## Risks / Open Questions

- The supported agent directory conventions may diverge or change, so target path configuration must stay flexible.
- Duplicate names, nested skills, and multi-skill repositories may make the inventory model confusing unless collisions are shown as numbered choices with enough path or origin context.
- Physical-copy removal is risky; the product must make destructive actions explicit and hard to misread.
- Startup scanning could become slow if recursive repository discovery is too broad or poorly bounded.
- The boundary between effective availability and technical exposure may confuse users unless the UI explains it through layout and labels.
- Changes must preserve current-directory independence so launching from different directories cannot change the managed inventory or mutation targets.
- V1 intentionally avoids full package-manager concerns such as versions, updates, branches, and dirty repository state; this may be acceptable for exposure management but could become a common user expectation.
- Context-window usage estimates may be approximate because each agent can decide differently which skill fields are injected into context.

## Source Inputs

- [Feature documentation](features/)
- [Roadmap](roadmap.md)
