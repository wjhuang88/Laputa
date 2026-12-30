# Iteration — F3b2 Bounded Fine Trim Controls

Status: partial — technical delivery merged, real desktop preflight UNRUN
Date: 2026-11-15  
Selected: `LAPUTA-001-F` / Issue #7, **bounded F3b2 trim-only**  
Published baseline: `main` `310efecb87cdac70312907da5d99ffd55bff6344` (F3b1 drag implementation merged by PR #36, independent main CI #43732451595 SUCCESS)

## Goal

Expose simple, non-destructive **500ms source-range adjustments** for the selected scene in the real GPUI Film Workspace. Images adjust visible duration; videos can shift start or end boundaries independently without altering original bytes. Keep F1 canonical validation/persistence, F3a preview epoch fencing, and user-facing simplicity. This is incremental fine trim, **not** a draggable range-handle or a professional editor.

## Readiness and dependencies

Story D's UI contracts and F1/F2/F3a/F3b1 code are merged. Story D MA-D-01 remains pending; this slice relies only on technical contracts and cannot serve as human acceptance of D or F.

## Success criteria

1. Selecting an image exposes duration `-0.5秒 / +0.5秒`; selecting a video exposes independent start `-0.5秒 / +0.5秒` and end `-0.5秒 / +0.5秒` adjustments. UX must label the boundary and not expose low-level FFmpeg/Provider controls.
2. Changes are bounded to the selected stable Scene ID and use `FilmState::revised(..., RevisionOrigin::User)` / `FilmStore::apply_revision`; locked, invalid, out-of-range and stale project revisions reject without changing saved FilmState or GUI projection.
3. Successful edits preserve Selection, reproject time/preview and rerender through F3a epoch invalidation, without touching imported originals.
4. Deterministic tests cover start/end/image duration adjustments, source bounds, locked rejection, save/reopen, original hashes and no partial edits.
5. Exact-head fmt/workspace check/Clippy/tests, desktop binary and FFmpeg product CI success. Real desktop human smoke remains separately marked UNRUN until actual evidence.

## Non-goals

- No generation, direct manipulation of uploaded originals, drag trim handles, multi-track UI or agent turn.
- No GPUI natural-language submit yet; F3b language input/provider configuration remain future work.
- No F4 variant retry, G/H behaviors, external paid API or provider/model selection.

## Validation

`cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --locked`, real FFmpeg fixture, desktop product test and governance validation, exact-head push/PR/post-merge checks. Record actual CI status, source commit and review evidence only once confirmed.

## Manual test handoff

Use the canonical non-private two-scene fixture from `docs/acceptance/MANUAL-ACCEPTANCE.md`. Select the image and adjust duration; select video and shift each boundary 500ms in both directions. Confirm preview length/order and saved state after reopening; intentionally attempt invalid/locked edits and confirm no mutation. Record OS/date/commit and PASS/FAIL/BLOCKED. This manual pass is a future human gate; CI is not a substitute.

## Disposition

**Partial implementation checkpoint (2026-12-13).** Original draft PR #38 failed [CI #43733506385](https://github.com/wjhuang88/Laputa/actions/runs/43733506385) at rustfmt; FFmpeg preview fixture passed but later checks did not run. Integrated the original four-file scope onto main `792bf78b90660bf97363a630eaf5ebcecc595783` without rewriting branch history, preserving the V1 workspace and source-in-point thumbnail projection. The trim controls display the actual persisted source boundary/duration to millisecond precision; the existing render path schedules thumbnails using the current canonical cut key. The 500ms step remains a bounded interaction, not final trim-handle acceptance. Fresh CI and independent review remain required. Close this record only with actual evidence; Story F / Issue #7 stays Open. F3b natural-language submit, possible draggable trim handles, F4 variants and MA-F-01…04 remain separate.


### 2026-12-14 evidence and documentation integration

Code head `304513f00cb2d1e7734c3a97582ad1d901c4f1ee` passed push [48996549495](https://github.com/wjhuang88/Laputa/actions/runs/48996549495), PR [48996555578](https://github.com/wjhuang88/Laputa/actions/runs/48996555578), macOS/Windows generation-state portability [48996549519](https://github.com/wjhuang88/Laputa/actions/runs/48996549519) (both jobs), and synthetic six-scene product visual regression [48996555574](https://github.com/wjhuang88/Laputa/actions/runs/48996555574). Both CI validation jobs passed FFmpeg fixture and workspace validation. The visual run exercised the product window, not a human trim gesture. Main `beef2b13ca03ca8eebc09aee951e27f417bc487f` contains F3b1 documentation-only checkpoint PR #37; this integration preserves its changes while adding bilingual usage and Story/Epic/index progress. Production blobs are unchanged from the tested code head. Fresh integration-head CI, independent technical review and post-merge validation remain required. Real desktop preflight UNRUN; MA-D-VIS-01 FAIL and MA-D-01 pending unchanged. No Story acceptance or closure claimed.

### 2026-12-30 — F3b2 technical delivery

PR #38 was squash merged as `acd80c2b8814461b6629deca3f5ad8e64ad14421` after independent Agent review of `57860508ff74ef0ee06aae47bee765c0a7ce14dd`. Copilot reported unknown-duration extensions, excessive rendering and hidden error causes. All three threads are resolved. The independent Agent verified the final changes. No further Copilot verdict was available at merge.

Each successful step persists immediately. A 300 ms pause triggers preview rendering for the latest epoch. An already running FFmpeg process may finish, but its obsolete result cannot replace the latest preview. The two source-limit messages depend on matching validation text.

- Head checks passed — [push](https://github.com/wjhuang88/Laputa/actions/runs/51913477369), [PR](https://github.com/wjhuang88/Laputa/actions/runs/51913482590), [visual regression](https://github.com/wjhuang88/Laputa/actions/runs/51913482531). Tests covered unknown duration, locked and invalid ranges, persistence and unchanged originals.
- Merge checks passed — [main CI](https://github.com/wjhuang88/Laputa/actions/runs/52667871613) and [product visual regression](https://github.com/wjhuang88/Laputa/actions/runs/52667871543).
- The visual fixture does not measure render counts or verify desktop gestures. Run the [manual preflight](../acceptance/MANUAL-ACCEPTANCE.md) separately. Story F remains open.
