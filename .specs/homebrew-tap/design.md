# Design: Homebrew Tap

## How to Use This File
This file defines how the feature is built. Use it as the technical blueprint when implementing or testing.

- **Architecture** and **Components and Interfaces** describe component boundaries, responsibilities, and contracts.
- **Data Models** define the structures and schemas to use.
- **Sequence Diagrams** show the flow of interactions for key behaviors.
- **Testable Properties** are derived from EARS requirements (R-NNN). Use these to construct property-based tests that cover the general input space, not just specific examples.
- **Design Decisions** document why particular approaches were chosen. Reference these when questions arise during implementation.
- Every task in tasks.md must align with this file. If the implementation diverges from the design, the design or the task is wrong.

## Overview
Two artifacts: (1) a static Homebrew cask file in a separate public tap
repository, and (2) a GitHub Action in the mdless repo that regenerates that
file from the published release assets on every `v*` tag and pushes the
result. No changes to the existing build pipeline.

## Architecture

```
mdless repo                          tap repo
┌────────────────────────┐   push    ┌──────────────────────────┐
│ .github/workflows/     │ ────────▶ │ Casks/mdless.rb           │
│ update-homebrew-tap.yml│  (token)  │                          │
└────────────────────────┘           └──────────────────────────┘
        ▲  tag push                        ▲
        │                                  │
┌───────┴──────────┐                 ┌─────┴──────┐
│ release.yml      │                │ macOS user │  brew install --cask mdless
│ (existing,       │ ── assets ──▶  │             │
│ unchanged)       │   (GitHub)     └─────────────┘
└──────────────────┘
```

Data flow: tag `vX.Y.Z` → `release.yml` builds and publishes
`mdless-macos-aarch64` / `mdless-macos-x86_64` → `update-homebrew-tap.yml`
polls the GitHub API for those assets, downloads them, computes SHA-256,
regenerates `Casks/mdless.rb`, audits it with `brew style`, and pushes to the
tap repo's `main`.

## Components and Interfaces

### Cask file (`Casks/mdless.rb` in tap repo)
- **Responsibility**: tell Homebrew where to download mdless for the current
  architecture and how to install/verify it (R-001 … R-011).
- **Interface**: standard Homebrew cask DSL.
- **Dependencies**: none at runtime; static data (version, per-arch URLs, per-arch SHA-256).

Target shape (values shown for v0.2.6; regenerated on each release):

```ruby
cask "mdless" do
  arch arm: "aarch64", intel: "x86_64"

  version "0.2.6"
  sha256 arm:  "<sha256 of mdless-macos-aarch64>",
          intel: "<sha256 of mdless-macos-x86_64>"

  url "https://github.com/raykrueger/mdless/releases/download/v#{version}/mdless-macos-#{arch}",
      using: :curl

  name "mdless"
  desc "Terminal-based markdown file viewer"
  homepage "https://github.com/raykrueger/mdless"
  license "Apache-2.0"

  binary "mdless"

  test do
    system "mdless", "--version"
  end
end
```

Notes:
- Per-architecture `sha256` satisfies R-007/R-008 (brew aborts on mismatch).
- `binary "mdless"` installs the raw file to Homebrew's bin dir, satisfying R-009; the binary is already executable (cargo release build).
- `test do` block with `mdless --version` satisfies R-010.

### Update workflow (`.github/workflows/update-homebrew-tap.yml` in mdless repo)
- **Responsibility**: keep the cask in sync with the latest release (R-012 … R-016, NFR-002, NFR-003).
- **Interface**: GitHub Actions; triggered by `push` of tags `v*`.
- **Dependencies**: GitHub REST API (release asset list/download), `brew` CLI (style/audit), a fine-grained PAT stored as repo secret `TAP_GITHUB_TOKEN` with Contents: Write on `raykrueger/homebrew-raykrueger` only (manual setup, NFR-003).

Steps:
1. **Resolve version** from the pushed tag: `GITHUB_REF_NAME` minus the `v`
   prefix (R-016). Do not read `Cargo.toml`.
2. **Poll for assets**: query
   `GET /repos/raykrueger/mdless/releases/tags/v{version}` every 30 s, up to
   20 attempts (≈10 min), until both `mdless-macos-aarch64` and
   `mdless-macos-x86_64` appear. Rationale: `release.yml` is triggered by the
   same tag push and needs minutes to build; a single immediate check would
   race (R-012, NFR-001). If either asset is still missing after the last
   attempt, fail the job (R-014).
3. **Compute checksums**: `curl -L -o` each asset to a temp dir,
   `shasum -a 256` each. If either download or digest computation fails,
   fail the job before any push (R-015).
4. **Regenerate cask**: checkout the tap repo at `main` using
   `TAP_GITHUB_TOKEN` (`actions/checkout@v4` with `repository:` override),
   then replace the `version` line and both `sha256` values in
   `Casks/mdless.rb` via `sed`. Template-based substitution keeps the file
   shape identical to the reviewed cask and avoids interactive `brew create`
   (see Design Decisions).
5. **Audit**: run `brew style Casks/mdless.rb` (fail on violations, NFR-002)
   and `brew audit --strict --online Casks/mdless.rb` to verify the declared
   URLs and checksums resolve (supports R-007, R-012).
6. **Commit & push**: `git commit -s` + `git push` to `main` of the tap
   repo using `TAP_GITHUB_TOKEN` (R-013). Commit message:
   `Update mdless to {version}`. If there is no diff (re-run of the same
   version), skip the commit and succeed.

Runs on `macos-latest` because `brew style`/`brew audit` require the Homebrew
CLI (preinstalled on the runner).

## Data Models

Single data artifact — the cask file. Regeneration touches exactly three
values, all of which have line-anchored, unique matches for `sed`:

| Field | Source | Example |
|-------|--------|---------|
| `version` | tag with `v` stripped | `0.2.6` |
| `sha256 arm:` | digest of `mdless-macos-aarch64` | 64-hex |
| `sha256 intel:` | digest of `mdless-macos-x86_64` | 64-hex |

URLs are derived inside the cask via `#{version}`/`#{arch}` interpolation, so
they never need regeneration.

## Sequence Diagrams

```mermaid
sequenceDiagram
    participant Dev
    participant GH as GitHub
    participant Rel as release.yml
    participant Upd as update-homebrew-tap.yml
    participant Tap as tap repo

    Dev->>GH: push tag v0.3.0
    GH->>Rel: trigger (existing)
    Rel->>GH: publish assets (min later)
    GH->>Upd: trigger (same tag push)
    Upd->>GH: GET /releases/tags/v0.3.0
    loop every 30s, max 20x
        Upd->>GH: poll for both macOS assets
    end
    alt assets missing after last poll
        Upd-->>GH: job fails, tap untouched (R-014)
    else assets present
        Upd->>GH: download both macOS assets
        Upd->>Upd: shasum -a 256 (fail on error, R-015)
        Upd->>Tap: checkout main (TAP_GITHUB_TOKEN)
        Upd->>Tap: sed version + sha256 lines
        Upd->>Upd: brew style / brew audit --strict --online
        alt audit fails
            Upd-->>GH: job fails, tap untouched
        else audit passes
            Upd->>Tap: git commit -s + push (R-013)
        end
    end
```

## Error Handling

| Failure | Behavior |
|---------|----------|
| Either macOS asset absent after polling budget (≈10 min) | Job fails; no tap change (R-014). Usually means `release.yml` failed; maintainer fixes and re-pushes tag, which re-triggers both workflows. |
| Asset download fails or `shasum` errors | Job fails before checkout/push (R-015). |
| `brew style` violations after regeneration | Job fails before push (NFR-002). |
| `brew audit --online` cannot resolve URL/checksum | Job fails before push (guards against URL shape regressions). |
| No diff after regeneration (idempotent re-run) | Skip commit, job succeeds. |
| Push rejected (permissions) | Job fails loudly; token/secret misconfiguration (NFR-003). |

No retries on push; a failed run is diagnosed and the tag re-pushed.

## Testing Strategy

### Testable Properties

1. **Style invariance**: For any semver tag `vX.Y.Z` with both macOS assets
   published, WHEN the update workflow regenerates the cask, THE SYSTEM SHALL
   produce a file that passes `brew style` with zero violations (NFR-002).
2. **Checksum correctness**: For any published release, WHEN the workflow
   computes checksums, THE SYSTEM SHALL declare values equal to
   `shasum -a 256` of the exact published asset bytes (R-007, R-012).
3. **Version derivation**: For any tag `vX.Y.Z`, WHEN the workflow starts,
   THE SYSTEM SHALL use `X.Y.Z` as the cask version and never read
   `Cargo.toml` (R-016).
4. **Missing-asset safety**: For any release missing either macOS asset, WHEN
   the polling budget is exhausted, THE SYSTEM SHALL fail and the tap repo
   SHALL contain no new commit (R-014).
5. **Arch mapping**: WHEN the cask resolves `arch`, THE SYSTEM SHALL map
   arm → `mdless-macos-aarch64` and intel → `mdless-macos-x86_64` (R-005,
   R-006).
6. **Cask installability (manual, one-time)**: WHEN a user runs
   `brew tap raykrueger/raykrueger && brew install --cask mdless` on a
   macOS machine, THE SYSTEM SHALL place an executable `mdless` on PATH that
   answers `mdless --version` (R-009, R-010). This is executed manually at
   rollout since it requires a real macOS user install.

## Design Decisions

| Decision | Rationale | Alternatives Considered |
|----------|-----------|-------------------------|
| Cask over formula (given) | Prebuilt release binaries exist; no user-side compile; faster installs | Formula building from crates.io — rejected per maintainer |
| Direct commit to tap `main` | Tap repo is owned solely by this workflow; no review gate needed for generated content | `brew bump-cask-pr` via BrewTestBot — requires the bot to be a collaborator on the tap and PR churn per release |
| `sed` regeneration of a fixed cask template | Deterministic, diffs stay minimal, keeps the file under manual review shape | `brew create`/`brew update --force` — interactive/prompting, less predictable in CI |
| Poll release assets (30 s × 20) | `release.yml` and the update workflow trigger from the same tag push; assets are minutes away | Separate workflow triggered by release-created webhook — more moving parts, needs event plumbing |
| `brew audit --strict --online` before push | Catches URL/checksum shape errors while a rollback is trivial (re-push tag) | Post-push detection — leaves tap broken until next release |
| No `livecheck` in cask (v1) | Not covered by requirements; add later if `brew outdated` staleness becomes an issue | `livecheck` parsing tags.atom — deferred |
