# F3b3 — Submit a film revision from the desktop

Status: planned

Selected work: [LAPUTA-001-F](../backlog/active/LAPUTA-001-F-selection-revision.md), Issue #7. Published baseline: main `96dd628bc94f8a4277ff262bbf607713aba8244c` after PR #54.

## Scope and dependency order

Keep the existing Story F scope. Story D workspace contracts and F1 persistence are available. F2 provides RevisionRunner, F3a through F3b2 provide direct edits and preview refresh. Keep the Story D visual failure and pending interaction check, the drag and trim preflights and all Story F human checks open. No acceptance changes in this plan.

1. Confirm the existing F2 LanguageModel configuration path against the pinned Talos runtime. Use a deterministic injected model for CI. Without configuration, show a clear unavailable state and keep direct editing usable. No silent fake success, paid API tests, project credentials or model picker.
2. Replace the right rail placeholder with a focused Chinese text field and explicit submit. Preserve input during IME composition. Enter confirming a candidate must never submit. Reject blank input and duplicate submission. Keep the draft on failure.
3. Capture project identity, visible film revision, request and selected Scene ID at submission. Run F2 off the GPUI thread. Bind the request to the visible baseline before invoking the model. Preserve F2 final validation and its single commit. Refresh the workspace from committed state, retain a surviving selection, clear a deleted selection and invalidate obsolete preview work.
4. Update both READMEs, the Story, Epic, backlog, iteration evidence and [manual ledger](../acceptance/MANUAL-ACCEPTANCE.md) with actual results.

## Safety and assumptions

Use one active writer per desktop project. Block competing direct edits, drag, import, project replacement and repeat submits while a turn owns the operation. DesktopState::fail resets the operation to Idle. A rejected overlapping command must not call it or release another turn. Only the matching completion may release ownership. A timeout must not leave a detached writer able to save later. Verify failure and cancellation before enabling submission.

F2 rechecks the film before saving but does not guarantee atomic exclusion across processes. Do not claim multi-process protection. Preserve original bytes, keep provider details out of user errors and never treat model prose as a committed edit.

## Verification before acceptance

- Scripted Talos turns through the desktop path: selected “让这里短一点”, no-selection whole-film shortening, explicit whole-film override, selected deletion, locked targets and unsupported warmth. Compare persisted film after reopen, unchanged originals and preview revision.
- Hold a turn pending, attempt a direct trim and then a second submit. Both must be refused while the first retains ownership. Exercise stale baseline, delayed completion, provider error, timeout and cancellation. Check no partial writes and successful retry.
- Run workspace fmt, locked check, all-target all-feature Clippy with warnings denied, locked tests, desktop binary tests, FFmpeg fixture, product regression and governance validation. Record exact commits and runs.
- On a real desktop verify Chinese composition, candidate confirmation, paste, keyboard focus, submit, visible progress and refreshed playback. Record UNRUN until human evidence exists.

F4 variants, draggable trim handles, new edit actions, Story G/H and final Story F acceptance remain outside this batch.
