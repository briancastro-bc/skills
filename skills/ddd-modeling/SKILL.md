---
name: ddd-modeling
description: "Trigger: DDD, domain-driven design, core domain, bounded context, aggregate, value object, domain event, hexagonal. Model from the domain core and keep DDD consistent as it evolves, in any language."
license: Apache-2.0
metadata:
  author: "briancastro-bc"
  version: "1.1"
---

# DDD Modeling

Load when modeling a domain or bounded context, changing aggregates, value objects, events, use cases or repositories, auditing DDD drift, or reviewing DDD/hexagonal code, in any programming language.

## Hard Rules

- Domain first, never tables, endpoints or frameworks: language → invariants → aggregates → events → use cases → ports → adapters.
- Dependencies point inward: domain uses only domain/shared kernel; application uses domain and its ports; infrastructure and interface depend inward. Ports live in domain or application.
- One aggregate written per transaction; reference others by typed id. Cross-aggregate/context consistency via events or an anti-corruption port.
- Invariants live in aggregates and value objects; handlers only orchestrate. Creation enforces rules; rehydration (`from_primitives`) skips time-dependent checks.
- Wrap domain concepts in immutable value objects; one typed id per aggregate (`OfferId`, not a raw UUID). Never leak mutable internals.
- Fail only with domain error categories (`InvalidArgument`, `NotFound`, `Conflict`, `Forbidden`), distinguishable by type/kind, raised or returned per language idiom. One edge adapter maps them to transport codes.
- Aggregates record events; application publishes pulled events only after commit.
- Repository ports speak domain types: write ports in domain, read ports (DTOs) in application.
- Every new invariant or behavior ships with a test (test-first when a deterministic RED exists).
- Project conventions, shared kernel and language idioms win; examples are illustrative.

## Decision Gates

| Situation | Action |
|---|---|
| New business area, unclear language | `references/modeling-workflow.md`; fill `assets/domain-model-canvas.md` first |
| Identity + lifecycle | Entity; guards a consistency boundary → aggregate root |
| Defined only by its values | Value object (`assets/examples/<language>/`) |
| Rule spans 2+ aggregates | Domain event + subscriber, or synchronous domain service in the same context |
| Needs another context's data | Consumer-side ACL port + adapter; never its repositories |
| Read-only listing | Query + query repository returning DTOs; no aggregate |
| Unsure of the idiom in this language | `references/language-mapping.md` |
| Existing DDD project | Drift checks (`references/structure.md`) first |

## Execution Steps

1. Read project conventions and shared kernel; list reusable bases.
2. Extend the glossary and invariant table (canvas).
3. Model value objects → aggregate → events → errors, with tests.
4. Add the use case (command/query, handler, DTO) and its ports.
5. Add adapters and composition-root wiring; keep the interface thin.
6. Run drift checks and tests; update the canvas.

## Output Contract

Return: glossary/invariant changes, files per layer, tests with RED→GREEN evidence, drift-check results, open modeling questions (never silently assumed).

## References

- `references/`: `building-blocks.md` (rules and smells per block), `structure.md` (layering, naming, drift checks), `language-mapping.md` (idioms in TypeScript, Rust, Java/Kotlin, C#, Go, Python), `modeling-workflow.md`, `evolution.md`, `pitfalls.md`.
- `assets/`: `domain-model-canvas.md`, `examples/<language>/` (TypeScript, Rust).
