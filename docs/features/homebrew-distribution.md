# Homebrew distribution

Skills Manager is distributed for macOS as two native prebuilt archives from
GitHub Releases. Users install the formula from the separate shared tap with:

```sh
brew install jboczek/tap/skills-manager
```

The formula is maintained in the public
[jboczek/homebrew-tap](https://github.com/jboczek/homebrew-tap) repository.
To update from the shell:

```sh
brew update
brew upgrade skills-manager
```

The source release workflow builds `aarch64-apple-darwin` on `macos-15` and
`x86_64-apple-darwin` on `macos-15-intel`. Each archive contains the
`skills-manager` executable, `LICENSE`, and `README.md` at its root. The tap
publisher validates the release tag, source commit, attestations, and hashes
before opening the one-file formula PR.

The same release includes a Windows x64 MSVC ZIP with the executable and
documentation at its root. The draft verifies all archives against one
`SHA256SUMS` before protected publication. The tap publisher accepts both
macOS-only releases and combined releases. GitHub Actions also builds a Windows
test ZIP on branch CI and can verify a published ZIP in Release smoke.

## Local release preparation

Run `./scripts/local-release.sh` from a clean local `main` synchronized with
`origin/main`. It reads the package version with locked Cargo metadata, rejects
an invalid or non-increasing version compared with the latest published tag,
and reports a clear error when `Cargo.lock` is not synchronized with
`Cargo.toml`. It then creates and pushes `release/vX.Y.Z`, followed by
`vX.Y.Z` only after the branch is remote, which starts the tag-triggered
release workflow.

To retry a release, dispatch the workflow with the same tag as its ref and
input, for example `gh workflow run release.yml --ref vX.Y.Z --field
tag=vX.Y.Z`. Dispatching from `main` would bind artifact attestations to
`main` instead of the release tag, so the tap publisher will reject them.

The tap formula is intentionally kept out of this application repository. Its
trusted renderer and native ARM64/Intel workflow mirror live under
`homebrew-distribution/tap/`; the public `jboczek/homebrew-tap` repository is
the active publisher and has protected `main` with both native checks required.

The published archives can also be smoke-tested directly on GitHub-hosted
macOS runners with the source repository's manually dispatched `Release smoke`
workflow. Its matrix covers ARM64 on macOS 14, 15, and 26 plus Intel on macOS
15 and 26. Each job downloads only the requested immutable tag and checks the
archive layout, architecture, deployment target, signature, and `--version`
output before succeeding.

## In-app updates

On TUI startup, Skills Manager runs `brew update`, then checks
`brew outdated --json=v2 skills-manager`, asynchronously. If Homebrew reports
a newer formula version, the header shows the version and directs the user to
`/update`. That command runs `brew update` followed by `brew upgrade
skills-manager`, closes the TUI cleanly, and starts the upgraded executable
again.
