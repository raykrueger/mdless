# Requirements: Homebrew Tap

## How to Use This File
This file defines exactly what the feature must do. Every requirement is flat EARS — testable, unambiguous, and independent of the user stories in feature.md.

- Functional requirements are numbered R-NNN. They are the reference point for design and tasks.
- NFRs are numbered NFR-NNN and must be measurable targets.
- When implementing a task, reference the specific R-NNN. Implement exactly that behavior — no more, no less.
- When testing, verify every requirement has a corresponding automated test.
- When designing or generating tasks, every design decision and task must trace back to a requirement in this file.

## Overview
A Homebrew cask in a public tap repository installs the prebuilt macOS
mdless binary from GitHub releases, and a GitHub Action in the mdless repo
keeps the cask in sync with every release.

## Functional Requirements

**Cask metadata and behavior**

- R-001 THE SYSTEM SHALL provide a cask file at `Casks/mdless.rb` in the tap repository `raykrueger/homebrew-raykrueger`
- R-002 THE CASK SHALL declare the cask name `mdless`
- R-003 THE CASK SHALL declare the homepage `https://github.com/raykrueger/mdless`
- R-004 THE CASK SHALL declare the license `Apache-2.0`
- R-005 WHEN a user runs `brew install --cask mdless` on Apple Silicon hardware THE CASK SHALL download the asset `mdless-macos-aarch64` from GitHub release `v<version>` of `raykrueger/mdless`
- R-006 WHEN a user runs `brew install --cask mdless` on Intel hardware THE CASK SHALL download the asset `mdless-macos-x86_64` from GitHub release `v<version>` of `raykrueger/mdless`
- R-007 THE CASK SHALL verify the SHA-256 checksum of the downloaded binary against the per-architecture checksums declared in the cask before installation
- R-008 WHEN the download checksum does not match THE CASK SHALL abort the installation and report the mismatch
- R-009 WHEN the download and checksum verification succeed THE CASK SHALL install the binary on the user's PATH under the name `mdless` and mark it executable
- R-010 THE CASK SHALL run `mdless --version` as its post-install smoke test
- R-011 THE CASK SHALL declare a version matching the release tag it points to

**Automated tap updates**

- R-012 WHEN a `v*` tag is pushed to `raykrueger/mdless` AND the GitHub release for that tag exists with both macOS assets published THE UPDATE WORKFLOW SHALL regenerate `Casks/mdless.rb` with the new version, asset URLs, and SHA-256 checksums computed from the published release assets
- R-013 WHEN the workflow regenerates the cask file THE UPDATE WORKFLOW SHALL commit and push the change to the `main` branch of `raykrueger/homebrew-raykrueger`
- R-014 WHEN the GitHub release does not contain both `mdless-macos-aarch64` and `mdless-macos-x86_64` assets THE UPDATE WORKFLOW SHALL fail without committing any change to the tap repository
- R-015 WHEN the SHA-256 for either macOS asset cannot be determined THE UPDATE WORKFLOW SHALL fail without committing any change to the tap repository
- R-016 THE UPDATE WORKFLOW SHALL derive the version string from the pushed tag, not from `Cargo.toml`

## Non-Functional Requirements

- NFR-001 WHEN a release tag is pushed THE UPDATE WORKFLOW SHALL complete within 15 minutes, including waiting for release assets to be published
- NFR-002 THE CASK FILE SHALL produce zero violations of `brew style` after every regeneration
- NFR-003 THE UPDATE WORKFLOW SHALL use a scoped GitHub token with write access to the tap repository only; no token material SHALL appear in logs
