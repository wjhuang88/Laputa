# ADR-0001 — Embed Talos as the Agent runtime boundary

## Context

Laputa needs a model-driven Observe/Reason/Act loop, tool calling, streaming events, cancellation/background work and session behavior. Talos already provides an embeddable Rust runtime facade and is maintained as a separate general Agent project.

## Constraint Decomposition

| Constraint | Type | Source | Can Change? |
| --- | --- | --- | --- |
| Laputa needs an Agent Loop capable of iterative tool use | Hard | Product architecture need | No |
| Reuse Talos rather than building another loop | Soft | Project direction | Yes |
| Talos embedding surface remains suitable as Laputa grows | Assumption | Current Talos SDK state | Maybe |
| Laputa domain must remain independently evolvable | Hard | Product boundary | No |

## Reasoning

Reimplementing the loop would duplicate a large generic concern and delay product validation. Coupling Laputa directly to Talos internal Agent crates or UI would make domain evolution depend on unstable internals. The supported `talos-runtime` facade is the narrowest reuse boundary.

## Decision

Laputa embeds Talos through `talos-runtime`. Talos owns generic Agent runtime behavior; Laputa owns project world, Vlog tools, media/provider/timeline logic and GUI. Laputa-specific concepts must not be added to Talos solely for application convenience.

The initial dependency was pinned to Talos commit `0ef5a532930642d730bcc6d974f2a79605efaaee` (historical Story C baseline). On 2026-12-01, an explicitly authorized dependency-source migration targets the **published crates.io `talos-runtime = "=0.11.2"`** instead of a Git source, with Cargo-generated registry lockfile and full integration validation tracked in [`2026-12-01-talos-runtime-crates-registry.md`](../iterations/2026-12-01-talos-runtime-crates-registry.md). The SDK facade and all Laputa/Talos responsibility boundaries remain unchanged. Future upgrades must be explicit, registry-based and integration-tested.

## Reversal Trigger

Revisit if Talos cannot support a required product behavior without repeated application-specific core changes, if the embedding contract becomes unavailable, or if another runtime materially reduces complexity while preserving tool/session/cancellation requirements.
