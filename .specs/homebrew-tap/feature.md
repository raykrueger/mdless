# Feature: Homebrew Tap

## How to Use This File
This file defines why the feature exists: motivation, beneficiaries, and scope boundaries. It is intentionally non-testable — concrete testable behavior lives in requirements.md.

- **Goals** state what success looks like in high-level terms. Measurable targets belong in requirements.md as NFRs.
- **User stories** (when present) describe a capability from the user's perspective.
- **Out of Scope** records explicit exclusions. When scope questions arise during requirements, design, or tasks, this section is the authority.

## Motivation
mdless is published to crates.io and ships prebuilt release binaries via
GitHub Actions, but macOS users without a Rust toolchain currently must
manually download and install the binary. Homebrew is the de facto package
manager on macOS; a tap would make installation a single
`brew install --cask` command and give users managed upgrades. The release
workflow already produces per-architecture macOS binaries, so a cask (binary
distribution) is viable with no changes to the build pipeline.

## Goals
- A public Homebrew tap repository (`raykrueger/homebrew-raykrueger`)
  containing an `mdless` cask.
- Users on both Apple Silicon and Intel Macs can install the correct binary
  via `brew tap raykrueger/raykrueger && brew install --cask mdless`.
- Every new release tag updates the cask (version, URLs, SHA-256 checksums)
  automatically via a GitHub Action — no manual formula maintenance.

## User Stories

### Story 1: Install without Rust toolchain
As a terminal user on macOS, I want to install mdless with Homebrew, so that
I don't need a Rust toolchain or manual binary download.

### Story 2: Get updates
As an existing mdless user, I want `brew upgrade` to pick up new releases, so
that I stay current without re-downloading manually.

### Story 3: Release maintenance
As the maintainer, I want the cask to update automatically on each release,
so that publishing a version never involves separate tap maintenance.

## Out of Scope
- Homebrew **formula** (source build) — cask only, per maintainer decision.
- Non-macOS package managers (apt, pacman, winget, scoop, etc.).
- Creating the tap repository on GitHub (one-time manual action, not code).
- Changes to the existing release build workflow (`release.yml`).
- Linux/Windows release artifacts in the cask (irrelevant on macOS).
