# Tasks: Homebrew Tap

## How to Use This File
This file defines the executable work to implement the feature. Tasks are the contract between planning and implementation.

### Executing Tasks
- Execute tasks in dependency order. Tasks with no dependencies can run concurrently.
- Each task references a specific requirement (e.g., "R-001"). Read that requirement before starting.
- Mark a task `[x]` only when its code is written, tested, and verified against its referenced requirement.

### Checking Correctness
After completing each task, verify correctness against both requirements and design:

1. **Requirement Traceability**: Confirm the task's "Requirement:" reference matches the implemented behavior. Open requirements.md and locate the referenced R-NNN. Does the code satisfy exactly that requirement? No more, no less.
2. **EARS Pattern Verification**: Verify the code handles the stated condition and produces the stated behavior, with no extra behavior beyond the requirement.
3. **Design Alignment**: Cross-reference the task with design.md — component interfaces, data models, sequence diagram.
4. **Testable Properties**: Check the task's implementation against the corresponding property in design.md "Testable Properties".
5. **Dependency Verification**: Confirm all declared dependencies are complete before starting.
6. **Regression Check**: Ensure the task does not break previously completed tasks. Re-run tests for dependent tasks.

- [ ] 1. Create the mdless cask in the tap repository
  - Write `Casks/mdless.rb` in a local clone of `raykrueger/homebrew-raykrueger` matching the "Target shape" in design.md: cask name, homepage, `Apache-2.0` license, per-arch `sha256` stanzas, interpolated release URL, `binary "mdless"`, and `test do system "mdless", "--version" end` block
  - Requirement: R-001, R-002, R-003, R-004, R-005, R-006, R-007, R-008, R-009, R-010, R-011
  - Depends on: (none)
  - [x] 1.1 Compute SHA-256 of the currently published `mdless-macos-aarch64` and `mdless-macos-x86_64` assets for v0.2.6 and fill the `sha256` stanzas
  - [ ] 1.2 Run `brew style Casks/mdless.rb` and `brew audit --strict --online Casks/mdless.rb`; fix all violations (NFR-002) — BLOCKED: `brew` unavailable locally; run on a Mac or wait for the workflow's CI run
  - [x] 1.3 Commit and push to `main` of the tap repository — repo created and pushed (https://github.com/raykrueger/homebrew-raykrueger)

- [x] 2. Add the tap-update workflow to the mdless repository
  - Create `.github/workflows/update-homebrew-tap.yml` per design.md "Update workflow": on `push` of tags `v*`, on `macos-latest`, with read-only `permissions:` except checkout using the `TAP_GITHUB_TOKEN` secret
  - Requirement: R-012, R-013, R-014, R-015, R-016, NFR-001, NFR-002, NFR-003
  - Depends on: 1
  - [x] 2.1 Version-from-tag step: derive version from `GITHUB_REF_NAME` (strip `v`); assert it matches `\d+\.\d+\.\d+` (R-016)
  - [x] 2.2 Asset-polling step: query the release for the tag every 30 s up to 20 attempts until both macOS assets are present; fail the job if not (R-012, R-014)
  - [x] 2.3 Checksum step: download both assets and compute `shasum -a 256`; fail the job on any download or digest error before the checkout step (R-015)
  - [x] 2.4 Regeneration step: checkout the tap repo at `main` with `TAP_GITHUB_TOKEN`, `sed`-replace the `version` line and both `sha256` values in `Casks/mdless.rb`
  - [x] 2.5 Audit-then-push step: run `brew style` and `brew audit --strict --online`; commit (`Update mdless to {version}`, signed) and push only if both pass and a diff exists (R-013, NFR-002)
  - [x] 2.6 Validate the workflow YAML with `actionlint` (or `yamllint`) with zero errors — actionlint v1.7.7: zero errors; yamllint clean after document-start/`'on':` fixes (line-length rule N/A for embedded shell)
  - [x] 2.7 Dry-run the regeneration logic locally against the published v0.2.6 assets and diff the output against the cask committed in task 1 — must be an identical file (idempotence, property 1) — PASS: workflow sed expressions applied to a stale cask reproduce the committed v0.2.6 cask byte-for-byte
