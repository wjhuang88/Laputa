# LAPUTA-001-K — Eliminate executable fixture write/exec race

Parent: LAPUTA-001  
Type: Technical defect follow-up  
Status: In Progress — pre-sync CI passed; synchronized head verification pending  
Issue: [#43](https://github.com/wjhuang88/Laputa/issues/43)  
Dependencies: existing preview decoder contract; archived Story I / #40 records the unrelated observed CI failure.  
Owner: this Story and its iteration.  
Required reads: AGENTS.md, testing and Git SOPs, preview decoder integration tests.

## Outcome

Keep the fake-FFmpeg decoder integration tests deterministic under concurrent Linux test execution; eliminate the need to create writable executable scripts at runtime. Historical CI #44457211375 attempt 1 failed with ETXTBSY; attempt 2 and same-head push passed. The exact historical file descriptor cause has not been reproduced.

## Scope and constraints

- Check in read-only-at-runtime executable shell fixtures (Git executable bit); use separate per-test temp directories for data and arguments logs.
- Preserve exact decoder path behavior, seek/duration and pixel assertions, nonzero process exit and stderr propagation. No retries, sleeps, ignored tests, production process changes or new dependencies.
- Add bounded parallel repetition of both existing decoder scenarios. CI must run the named integration tests and normal workspace checks.
- Existing D/F iterations and human acceptance gates unchanged; no user media touched.

## Acceptance

- [x] No runtime creation, chmod or writing of executable fixtures; checked-in fixtures execute with expected bytes and failure stderr.
- [x] Parallel repeated success/failure scenarios pass without ETXTBSY and without shared temporary data.
- [ ] Exact-head Linux CI passes (fmt, check, clippy, workspace tests, real FFmpeg and governance).
- [ ] Self-review recorded explicitly as COMMENT; main CI and closeout verified before Issue #43 closes.
- [ ] Historical root cause remains an inference unless separately reproduced; no unsupported claim that flakiness is impossible.

No manual acceptance is required for this test-only scope; existing product manual gates remain unchanged.

## Pre-sync verification (2026-12-02)
Both exact-head [push CI #46450554760](https://github.com/wjhuang88/Laputa/actions/runs/46450554760) and [PR CI #46450572753](https://github.com/wjhuang88/Laputa/actions/runs/46450572753) passed at `4bddf5f5961521b23d9171940696c6052084828f`. Both logs explicitly list all three preview decoder tests as `ok`, including 64 parallel invocations. Maintainer [COMMENT self-review #6115024713](https://github.com/wjhuang88/Laputa/pull/50#pullrequestreview-6115024713) is not independent approval. Synchronize with main `74b54eda209dc56ebd833f23af5d7e270c18be7a` (Talos crates.io migration) preserving the new iteration index entry. Fresh exact-head checks and final main verification remain pending. Specific historical ETXTBSY descriptor cause is still unconfirmed.
