# Harness catalog

Skills Manager ships a fixed catalog of 27 known harnesses. A fresh generated
configuration enables Claude and Codex; every other catalog entry starts
disabled. Saved configs stay sparse and unchanged: omitted built-in fields
inherit current code defaults, while explicit values override them. Users can
add arbitrary configured agents for global targets, but Skills Manager does
not guess project-local paths for custom IDs. See the [configuration property
reference](configuration.md) for override behavior.

The CLI renders columns for configured enabled agents. The TUI uses the same
configured names and IDs, shows at most four agent columns at once, and pages
through additional enabled agents with `[` and `]`. Left and Right continue to
navigate source groups and skills. Project-local discovery uses only the
catalog's fixed project roots; those rows remain read-only.

The catalog follows Herdr's [official agent list](https://github.com/herdrdev/herdr/blob/master/docs/next/website/src/content/docs/agents.mdx):
24 installed agent-start kinds plus the three agent-native extras
`commandcode`, `crush`, and `prime`. The locations and discovery behavior were
reviewed on 2026-11-14.

## Built-in locations

`Global root` is the catalog's default per-agent directory. Global `.agents`
and project `.agents` describe separate automatic shared-root discovery
behavior. `Yes` means automatic discovery, `Opt-in` needs an agent setting,
and `Unverified` means the reviewed upstream docs do not establish the shared
root behavior. `Not documented` does not mean unsupported. Shared-root IDs are
configured only for automatic global `.agents/skills` discovery.

| ID | Global root | Project roots | Global `.agents/skills` | Project `.agents/skills` | Official sources |
|---|---|---|---|---|---|
| `pi` | `~/.pi/agent/skills` | `.pi/skills` | Yes | Yes, trust-gated | [configuration](https://docs.pi.dev/latest/configuration), [skills](https://docs.pi.dev/latest/skills) |
| `claude` | `~/.claude/skills` | `.claude/skills` | Unverified | Unverified | [Claude Code skills](https://code.claude.com/docs/en/skills) |
| `codex` | `~/.codex/skills` | `.agents/skills`; legacy `.codex/skills` | Yes | Yes | [Codex skills](https://developers.openai.com/codex/skills) |
| `gemini` | `~/.gemini/skills` | `.gemini/skills` | Yes | Yes | [Gemini CLI skills](https://geminicli.com/docs/cli/skills/) |
| `cursor` | `~/.cursor/skills` | `.cursor/skills` | Yes | Yes | [Cursor skills](https://prod.cursor.com/docs/skills) |
| `devin` | `~/.config/devin/skills` (also channel-specific Codeium roots) | `.devin/skills`; legacy `.windsurf/skills` | Yes | Yes | [Devin CLI skills](https://docs.devin.ai/cli/extensibility/skills/overview.md) |
| `agy` | `~/.gemini/config/skills` (also `~/.gemini/antigravity-cli/skills` and `~/.gemini/skills`) | `.agents/skills` | Unverified | Yes | [Antigravity skills](https://antigravity.google/docs/skills) |
| `cline` | `~/.cline/skills` | `.clinerules/skills`, `.cline/skills` | Unverified | Unverified | [Cline skills](https://docs.cline.bot/customization/skills) |
| `omp` | `~/.omp/agent/skills` | `.omp/skills` | Opt-in via `enabledProviders` | Yes | [skills](https://github.com/can1357/oh-my-pi/blob/main/docs/skills.md), [config discovery](https://github.com/can1357/oh-my-pi/blob/main/docs/config-usage.md) |
| `mastracode` | `~/.mastracode/skills` | `.mastracode/skills` | Yes | Yes | [Mastra Code configuration](https://code.mastra.ai/configuration) |
| `opencode` | `~/.config/opencode/skills` | `.opencode/skills` | Yes | Yes | [OpenCode skills](https://opencode.ai/docs/skills) |
| `copilot` | `~/.copilot/skills` | `.github/skills`; legacy `.copilot/skills` | Yes | Yes | [Copilot CLI skills](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-skills) |
| `kimi` | `$KIMI_CODE_HOME/skills` (default `~/.kimi-code/skills`) | `.kimi-code/skills` | Yes | Yes | [Kimi Code skills](https://moonshotai.github.io/kimi-code/en/customization/skills.html) |
| `kiro` | `~/.kiro/skills` | `.kiro/skills` | Not documented; not enabled by default | Not documented; not enabled by default | [Kiro skills](https://kiro.dev/docs/skills/) |
| `droid` | `~/.factory/skills` | `.factory/skills` | Yes | Yes | [Factory skills](https://docs.factory.com/harness/skills) |
| `amp` | `~/.config/agents/skills` | `.agents/skills` | Yes | Yes | [Amp skills](https://ampcode.com/docs/customize/skills) |
| `grok` | `~/.grok/skills` | `.grok/skills` | Unverified | Unverified | [Grok skills](https://docs.x.ai/build/features/skills-plugins-marketplaces) |
| `hermes` | `~/.hermes/skills` | `.hermes/skills`; `.agents/skills` in trusted projects | Opt-in via `skills.external_dirs` | Yes, trust-gated | [Hermes skills](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills) |
| `kilo` | `~/.kilo/skills` | `.kilo/skills` | Yes | Yes | [Kilo skills](https://github.com/Kilo-Org/kilocode/blob/main/packages/kilo-docs/pages/customize/skills.md) |
| `qodercli` | `~/.qoder/skills` | `.qoder/skills` | Unverified | Unverified | [Qoder CLI skills](https://docs.qoder.com/cli/Skills) |
| `qwen` | `~/.qwen/skills` | `.qwen/skills` | Yes | Yes | [Qwen Code skills](https://qwenlm.github.io/qwen-code-docs/en/users/features/skills/) |
| `letta` | `~/.letta/skills` | `.agents/skills` | Unverified | Yes | [Letta skills](https://docs.letta.com/configuration/skills) |
| `maki` | `~/.config/maki/skills` | `.maki/skills` | Yes | Yes | [Maki skills](https://maki.sh/docs/skills/) |
| `muse` | `~/.config/muse/skills` | `.agents/skills` | Yes | Yes, trust-gated | [Muse skills](https://meta-models.github.io/muse-code-sdk/next/guides/extend/skills/) |
| `commandcode` | `~/.commandcode/skills` | `.commandcode/skills` | Yes | Yes | [Command Code skills](https://commandcode.ai/docs/skills) |
| `crush` | `~/.config/crush/skills` | `.crush/skills` | Yes | Yes | [README](https://github.com/charmbracelet/crush/blob/main/README.md), [configuration](https://github.com/charmbracelet/crush/blob/main/docs/config/README.md) |
| `prime` | `~/.prime/agent/skills` | `.prime/agent/skills` | No automatic discovery | No automatic discovery | [skill creator](https://github.com/PrimeIntellect-ai/prime-agent/blob/main/skills/skill-creator/SKILL.md), [Rust loader](https://github.com/PrimeIntellect-ai/prime-agent/blob/main/crates/pa-core/src/skills/loader.rs) |

The catalog retains repository compatibility paths for Codex `.codex/skills`,
Copilot `.copilot/skills`, and Devin `.windsurf/skills`. The Antigravity
`~/.gemini/config/skills` path is global-only; it is not treated as a
project-local convention. Prime Agent's current loader explicitly scans
`agent_dir/skills` and the project `.prime/agent/skills` root, and does not
automatically discover `.agents/skills`.

## Configuration behavior

Runtime config starts with catalog defaults and overlays only the fields
provided for each agent or shared-target ID. Lists replace their defaults.
Loading does not rewrite the saved file or migrate values. Edit an agent's
`enabled` and other fields as needed; its display name controls CLI and TUI
headers, while its ID matches inventory exposures and import/remove targets.

Unverified and undocumented shared-root behavior is left out of the global
shared-target mapping. In particular, Kiro's published skill locations are
`~/.kiro/skills` and `.kiro/skills`; the reviewed docs do not establish whether
it also discovers `.agents/skills`, so the catalog does not enable that root.
