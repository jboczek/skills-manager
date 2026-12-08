# Skill Source Scanning

Skill source scanning discovers local skill candidates before any import or exposure plan is created.

Run:

```bash
skills-manager scan
```

The command reads configured source roots from `[skills]` in `config.toml`. It scans `import_dir` first, then each `additional_scan_dirs` entry, bounded by `max_scan_depth`.

Every source path must be absolute after leading-tilde expansion. Relative paths are rejected before filesystem discovery and are never resolved against the shell's current directory.

## What Counts As A Skill

A skill is any directory containing a `SKILL.md` file. The skill root is the directory that directly contains that file.

Repositories can contain:

- one skill at the repository root
- several sibling skill directories
- nested skill directories

The scanner preserves nested paths in structured results so later import and inventory flows can distinguish candidates that share the same display namespace.

## Output

Scan output is human-readable and includes:

- skill namespace
- source marker: `[central]` or `[scan]`
- skill path
- repository name, or `unknown`
- remote origin URL, or `unknown`

When two scan results have the same display namespace, the command numbers them as `(1)`, `(2)`, and so on.

## Safety

Scanning is read-only. It never creates, deletes, links, clones, imports, or persists skill files.

The scanner does not follow symlinked directories. If configured roots overlap, identical skill roots are shown once. Missing source directories are skipped. Scan or origin lookup errors are collected as warnings so one bad path does not stop the whole scan.

Launching the same configuration from unrelated directories produces the same scan results. CWD does not define a scan root. CLI `scan` and TUI source results omit skills whose repository-relative path contains a dot-directory, including project-local targets such as `.claude/skills`, `.codex/skills`, `.github/skills`, and `.agents/skills`. TUI inventory discovers project-local targets only inside repositories represented by the remaining scan results. A visible scanned skill elsewhere in a repository can therefore make that repository's project-local exposures available in the TUI, while a repository with only hidden-target skills does not contribute project-local TUI rows. CLI `list` builds inventory from unfiltered scan results, so it can discover project-local exposures in such a repository.

The scan catalog and exposure inventory are separate. A scanned skill can exist without appearing in `skills-manager list`; list includes it only when at least one global or project-local agent target exposes it.

## Repository Metadata

For each discovered skill, the scanner resolves the closest ancestor containing `.git` as the repository root. It reads the repository origin with:

```bash
git -C <repo_path> remote get-url origin
```

Repositories without an origin are valid scan results and show `unknown` for the origin.

Origin lookups are memoized by repository path for one scan, shared across configured
roots. A repository containing many skills runs the origin command once, including
when the origin is missing or the lookup fails. Each subsequent scan reads origins
again, so origin changes remain visible. Repositories with the same name at different
paths and nested repositories have separate entries.

The scanner's performance regression test uses 300 skills in three repositories and
asserts a budget of one origin lookup per repository per scan, alongside complete
results and fresh origins on the next scan. This deterministic budget detects repeated
Git subprocess work without a machine-dependent wall-clock threshold. Missing and
failed origins have the same lookup budget.
