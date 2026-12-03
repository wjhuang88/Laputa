# Iteration — Preview Decoder Fixture Reliability

Status: Complete for test-fixture scope on gated governance merge  
Date: 2026-11-30  
Selected Story: LAPUTA-001-K (Ready at selection)  
Issue: #43  
Published baseline: main `d83e323a4d3e825b79c30b579e3eb526e96760fb`  

## Goal and dependency order

Preserve decoder integration semantics while removing runtime writes to executable fixtures. First register the technical Story, then add versioned executable fixtures and a bounded parallel regression. Verify named test output and full CI, review, merge, verify main, archive and close.

## Boundaries and risk

Other non-terminal D/F iterations remain unchanged. No production behavior, dependency, user media or manual product gate changes. The historical ETXTBSY is observed, but its specific originating descriptor was not captured; design eliminates runtime writes to the executable, rather than claiming a reproduced exact cause.

## Validation

- `cargo test -p laputa-render --test preview_decode --locked` including bounded parallel repetitions.
- Repository baseline fmt/check/clippy/full workspace tests, real FFmpeg fixture and governance validation via CI.
- Explicit single-maintainer COMMENT self-review and exact-head main/closeout evidence.
- Manual acceptance: not applicable for this test-only Story.

## Evidence

Plan committed at `b249018585f4005199713453c33e4e7b5d19a3d7`. Versioned executable fixtures (Git mode 100755), per-test temp input/log paths and four worker threads × eight repeats × two scenarios (64 decoder invocations) added. No production code changes or retry. Named tests and baseline CI **UNRUN** at submission. Result: partial until verified.

## Pre-sync verification (2026-12-02)
Both exact-head [push CI #46450554760](https://github.com/wjhuang88/Laputa/actions/runs/46450554760) and [PR CI #46450572753](https://github.com/wjhuang88/Laputa/actions/runs/46450572753) passed at `4bddf5f5961521b23d9171940696c6052084828f`. Both logs explicitly list all three preview decoder tests as `ok`, including 64 parallel invocations. Maintainer [COMMENT self-review #6115024713](https://github.com/wjhuang88/Laputa/pull/50#pullrequestreview-6115024713) is not independent approval. Synchronize with main `74b54eda209dc56ebd833f23af5d7e270c18be7a` (Talos crates.io migration) preserving the new iteration index entry. Fresh exact-head checks and final main verification remain pending. Specific historical ETXTBSY descriptor cause is still unconfirmed.

## Synchronized verification and closeout (2026-12-02)
- [PR #50](https://github.com/wjhuang88/Laputa/pull/50) synchronized head `9e7c89d35fa744a869077a3dfe5982d2af4ef673`: [PR CI #46852695398](https://github.com/wjhuang88/Laputa/actions/runs/46852695398) and [push CI #46852685279](https://github.com/wjhuang88/Laputa/actions/runs/46852685279) SUCCESS. Both logs show all three named preview tests passing, including four threads × eight repeats × two scenarios (64 invocations); baseline fmt, check, clippy, workspace tests, real FFmpeg and governance passed.
- [Portability CI #46852685307](https://github.com/wjhuang88/Laputa/actions/runs/46852685307) SUCCESS, macOS and Windows 9/9 generation-store tests each; triggered by main synchronization, not proof of non-Linux decoder fixture coverage.
- [COMMENT maintainer re-review #6148193402](https://github.com/wjhuang88/Laputa/pull/50#pullrequestreview-6148193402), not independent approval.
- PR #50 squash merge `17f2d3d85b743b2f80578e0160c9faa1de8de56c`; [main CI #46856719935](https://github.com/wjhuang88/Laputa/actions/runs/46856719935) **must pass before the governance closeout PR merges**. Closeout exact-head CI and final main CI must also be verified before closing the issue.
- Scope: test-only removal of runtime writes to executable scripts, without sleeps/retry or production decoder changes. Historical exact ETXTBSY descriptor cause has not been reproduced. Network/other filesystem behavior and absence of all possible flakes are not asserted. No product manual acceptance is required; D/F manual gates remain unchanged.

Final disposition: complete for the scoped fixture correction once main and closeout gates are successful; no claim of an exact historical root-cause reproduction.
