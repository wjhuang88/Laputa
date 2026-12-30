# LAPUTA-001-F — User can revise selected content with simple language and direct actions

Parent: LAPUTA-001  
Type: Product Story  
Status: In Progress — F1/F2/F3a/F3b1/F3b2 merged, drag trim handles/language, F4 variants and manual acceptance pending
Dependencies: LAPUTA-001-D  
Decision links: `docs/decisions/ADR-0003-agent-first-consumer-interaction.md`

As a normal user, I want to point at the part I dislike and say what should change, so that I can refine the video without learning editing commands.

## Execution state — 2026-11-06

**F1 (technical-only) merged by PR #31 (main `ca360903`, CI #42183222768 success)** under [2026-11-06 selection revision iteration](../../iterations/2026-11-06-selection-revision-core.md). `LAPUTA-001-D / #5` remains Open for **MA-D-01 real-desktop human acceptance**. Its production Scene Strip and Selection code are already merged; F1 may depend on those exact technical contracts **without claiming human acceptance of D**. This is a bounded foundation exception under the iteration SOP; all Story F user acceptance remains unfulfilled until F3/F4 user-facing GUI, variant and real-desktop validation.

F1 implements:
- typed scope precedence (explicit overrides selected Scene; no Selection defaults Project; stale ID rejects);
- validated non-destructive reorder, trim, delete and persisted retain/lock for canonical `FilmState`, with backward-compatible schema-v1 read;
- project-local `FilmStore` edit-and-save path, fixture tests for rollback, reopen, original bytes and lock invariants;
- `WorkspaceState` Selection → revision scope projection, intentionally distinct from playback current Scene.

**F2 (2026-11-07):** The bounded Talos `timeline.get` / `timeline.edit` Runtime integration was **merged in PR #32** (main `33d07aea`; exact-head push CI `42342269218` and PR CI `42342273404` success). See [F2 iteration](../../iterations/2026-11-07-talos-selection-revision.md). It supports staged single-turn natural-language **shorten** and **delete selected** operations with explicit whole-video override, model-invalid scope rejection and post-success single-commit semantics. The initial 20% shortening is a tracked UX assumption, not a full general-language semantic editor.

**Remaining F3b/F4:** real submit-ready language input routed to Talos, draggable trim handles (bounded F3b2 fine trim code documented below), generated variant retry, product interaction and MA-F-01…04. Native drag code is merged as F3b1; real pointer acceptance is UNRUN. F1/F2 technical checkpoints do **not** fulfill the Given/When/Then user-facing Story acceptance; Issue #7 stays Open.

## F3a merged code checkpoint — 2026-11-14

The [F3a iteration](../../iterations/2026-11-14-f3a-direct-scene-editing.md) is a **bounded user-facing direct-edit slice**. Actual GPUI `laputa-desktop` now binds selected Scene IDs to F1 canonical persisted user actions: move earlier/later (buttons, **not yet drag**), shorten 20%, delete, and lock/unlock. Persisted edits reproject `WorkspaceState` and invalidate/rerender the FFmpeg preview; stale async render generations are fenced from re-installing their old frame. This bounded F3a code was **merged in [PR #34](https://github.com/wjhuang88/Laputa/pull/34)** (main `0cf66df0`; exact-head push CI `43467717690` and PR CI `43467727768` successful). Real desktop use is **not** human-accepted yet.

**Still required after F3a:** F3b pointer drag sorting, actual text input + submit to F2 `RevisionRunner` (provider runtime configuration), richer direct trim affordance; F4 generated variants; GUI human MA-F-01…04 and Story F closure. The right-rail natural-language placeholder is **not** a working user input yet, and no “whole video warmer” effect is implemented.

The human gate for Story D (#5, MA-D-01) remains Open; no automated CI test converts it to a human PASS.

## F3b1 native pointer drag implementation — 2026-11-14

The [F3b1 iteration](../../iterations/2026-11-14-f3b1-scene-drag-reorder.md) is a bounded implementation slice: native GPUI drag payload carries stable Scene IDs; dropping onto a Scene inserts before it, and a trailing drop target moves to the end. It reuses the F1 canonical validated persistence and F3a preview invalidation path, with deterministic reorder/rollback tests. **Status: PR #36 squash merged to main `310efecb87cdac70312907da5d99ffd55bff6344`; exact-head push CI `43555989104` and PR CI `43555991244` succeeded, as did independent post-merge main CI `43732451595`. Real-desktop pointer acceptance is UNRUN.** The click-to-select and direct-edit buttons remain available. This is not acceptance of full F3b/F4; Issue #7 stays Open, and MA-F-02 remains unaccepted without human verification.

## F3b2 bounded fine-trim code checkpoint — 2026-12-14

[PR #38](https://github.com/wjhuang88/Laputa/pull/38) adds 500ms non-destructive photo-duration and video start/end controls for the selected stable Scene ID, reusing canonical F1 validation/persistence and F3a preview invalidation. The [F3b2 iteration](../../iterations/2026-11-15-f3b2-fine-trim-controls.md) records exact code-head validation and later integration gates. Independent review passed and PR #38 merged as `acd80c2b` with both main checks green; real-desktop trim preflight is UNRUN. This is not draggable trim handles, F3b language submission or Story F acceptance. Issue #7 remains Open.

## Dependency maintenance — 2026-12-03

Talos SDK registry migration [PR #51](https://github.com/wjhuang88/Laputa/pull/51) is technically complete: exact `talos-runtime = "=0.11.2"`, Cargo-generated registry lockfile, and exact-merge main CI [#46656200602](https://github.com/wjhuang88/Laputa/actions/runs/46656200602) and [#46656200615](https://github.com/wjhuang88/Laputa/actions/runs/46656200615) both SUCCESS. See the [migration iteration](../../iterations/2026-12-01-talos-runtime-crates-registry.md). This maintenance checkpoint does not alter Story F acceptance or Story D human gates.

## Scope

- Deterministic selection-scope resolution.
- Natural-language revisions through Talos.
- Direct reorder, trim and delete for scene-strip items.
- Lock/retain state respected by later automatic revisions.
- “Try another” for generated variants without provider/model choice.

## Out of scope

- Multi-track editing, keyframes, advanced mask/effect inspector.

## Acceptance

- Given one scene is selected  
  When the user says “make this shorter”  
  Then only that selected scope is the default edit target.
- Given a scene is selected  
  When the user says “make the whole video warmer”  
  Then explicit whole-video scope overrides selection.
- Given a scene is locked  
  When a later global autonomous revision runs  
  Then the locked scene is not changed unless the user explicitly overrides/unlocks it.
- Given scenes A and B  
  When the user drags B before A  
  Then project/timeline order changes accordingly without requiring an Agent turn.

## Future manual verification (not yet executable)

**MA-F-01 through MA-F-04: FUTURE / NOT READY.** Selection-scoped language mutation, direct reorder/trim/delete, lock/retain semantics, and derived “Try another” require real product GUI validation **after** the corresponding implementation merges. These are **not** Story D's existing Selection-context smoke and must not be pre-checked. See [manual acceptance ledger](../../acceptance/MANUAL-ACCEPTANCE.md).

## Minimum validation

Scope-resolution tests plus GUI integration smoke checks for select/reorder/trim/delete/lock.
