# Iteration — Preview Decoder Fixture Reliability

Status: planned  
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

UNRUN at planning. Result: partial until verified.
