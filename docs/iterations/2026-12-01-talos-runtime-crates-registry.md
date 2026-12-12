# Iteration — Talos runtime registry dependency migration (v0.11.2)

Status: Complete — dependency maintenance only; exact-head and independent post-merge CI passed
Date: 2026-12-01
Selected: LAPUTA-001-F / Issue #7 — dependency maintenance slice shared with completed Story C.
Published baseline: `main` `d83e323a4d3e825b79c30b579e3eb526e96760fb`.
Upstream release: [Talos v0.11.2](https://github.com/wjhuang88/talos/releases/tag/v0.11.2), published 2026-12-01 03:40 UTC.

## Goal

Stop consuming a detached Talos Git commit. Consume **only the published crates.io `talos-runtime` package** at exact release version `=0.11.2` and regenerate `Cargo.lock` using Cargo, with no direct Git dependency on Talos remaining. Preserve the existing single-facade SDK boundary, provider adapter/test contracts, user approval/sandbox fail-closed expectations, and all Story C/F product semantics.

## Readiness and dependency boundaries

The prior workspace manifest pinned `talos-runtime` to Git rev `0ef5a532930642d730bcc6d974f2a79605efaaee` and `Cargo.lock` resolved Talos v0.10.1 from Git. The upstream GitHub release v0.11.2 is **not proof** that crates.io has finished publishing. Only an actual Cargo registry resolution and exact-version package source in the resulting lockfile can confirm that.

The dependency is consumed in `laputa-agent`; no `talos-agent` or `talos-provider` direct dependency is allowed in the host. Talos's built-in OpenAI temperature setting is new in v0.11.2 but is **not** enabled or exposed to ordinary Laputa users by this migration. No credentials, paid provider calls, edits to imported originals or permission relaxation.

## Acceptance

1. Workspace `Cargo.toml` uses `talos-runtime = "=0.11.2"` (crates.io, no `git` or `rev`).
2. Cargo regenerates a checked-in `Cargo.lock`: `talos-runtime` must be registry source with version `0.11.2`; its `talos-*` transitive crates must likewise resolve to registry source, with no Talos Git source.
3. Build and test against Rust 1.95.0: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --locked`, desktop-feature library/binary tests, real FFmpeg fixture and governance.
4. Verify First Cut and Selection/Revision integration using existing deterministic tests (including tool calls and fail-closed behavior); do not assert paid/live model smoke without configured access.
5. PR review, exact-head Push/PR CI and independent post-merge main CI. Work can merge only when Cargo.lock and all gates are green.

## Lockfile regeneration procedure

A one-off branch-scoped GitHub Actions workflow temporarily runs on an Ubuntu runner with Cargo, resolves the exact published registry package, validates the `cargo metadata` package source, and commits the **generated lockfile only** back to the feature branch. This is required because the ChatGPT GitHub connector cannot run Cargo locally in the repo and a hand-edited lockfile would be unsafe. The one-off workflow must be removed before merging. If v0.11.2 is not actually available in crates.io, record the blocking registry error and keep the PR Draft; do **not** fall back to Git.

## Manual acceptance and residuals

The standard CI is a technical verification of SDK compilation and deterministic tests, not Story D macOS human acceptance or Story F human interaction PASS. `MA-D-VIS-01` remains FAIL and `MA-D-01` remains PENDING; Story F #7 remains Open. No paid-provider smoke is attempted.

## Disposition

**Completed dependency-maintenance checkpoint, 2026-12-03:**

- Crates.io v0.11.2 availability **confirmed by actual Cargo commands**, not inferred from GitHub release: branch-scoped [GitHub Actions #46652528272](https://github.com/wjhuang88/Laputa/actions/runs/46652528272) successfully ran `cargo info talos-runtime@0.11.2`, `cargo metadata` with the exact registry source assertion, and committed the generated `Cargo.lock`.
- The new lockfile has ten `talos-*` packages at v0.11.2, each with `registry+https://github.com/rust-lang/crates.io-index` source and checksum. No Talos Git source remains. Cargo also resolved compatible SQLite transitive package versions; do not hand-edit their checksums.
- The one-time lockfile workflow was **deleted on the feature branch** before final PR merge, leaving only the production manifest, Cargo.lock and governing docs in the proposed diff.
- macOS and Windows Generation State Portability jobs [#46652887010](https://github.com/wjhuang88/Laputa/actions/runs/46652887010) **SUCCESS** on the initial exact lockfile integration.
- Final reviewed head `252dcfc2b4ba0f85d64a419adfd3c9b808f3d402`: Ubuntu [push CI #46654351396](https://github.com/wjhuang88/Laputa/actions/runs/46654351396) and [PR CI #46654356278](https://github.com/wjhuang88/Laputa/actions/runs/46654356278), plus [macOS/Windows portability #46654356215](https://github.com/wjhuang88/Laputa/actions/runs/46654356215), all **SUCCESS**. The recorded single-maintainer review checkpoint is not independent approval.
- [PR #51](https://github.com/wjhuang88/Laputa/pull/51) squash merged at `74b54eda209dc56ebd833f23af5d7e270c18be7a`. Independently queried the exact merge commit's [main push CI #46656200602](https://github.com/wjhuang88/Laputa/actions/runs/46656200602) and [main macOS/Windows portability #46656200615](https://github.com/wjhuang88/Laputa/actions/runs/46656200615): both completed / **SUCCESS**.
- [Issue #7 follow-up](https://github.com/wjhuang88/Laputa/issues/7#issuecomment-7384007575) records the same post-merge evidence. **Complete for dependency maintenance only**. Story F remains Open/In Progress; MA-D-VIS-01 FAIL, MA-D-01 PENDING and MA-F-01…04 unchanged. No paid-provider smoke or human acceptance claimed.
