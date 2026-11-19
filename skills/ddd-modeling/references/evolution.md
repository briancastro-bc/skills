# Evolving a DDD model without drift

## Before any change

1. Run the drift checks in `structure.md`; fix or record findings before adding new code on top of them.
2. Read the project's domain canvas/glossary; if missing, create it from the existing code first.

## Change recipes

| Change                             | Steps                                                                                                                                                                   |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| New use case on existing aggregate | Add behavior method + test on the aggregate first; then command/handler/test; reuse the repository scope.                                                               |
| New invariant                      | Add to invariant table → RED test → enforce in VO/aggregate → keep rehydration tolerant of historical data (migrate data if the rule must hold retroactively).          |
| New aggregate                      | Canvas entry, typed id in the context's shared domain, layer skeleton from `structure.md`, write port, persistence schema + migration, mapper, composition-root wiring. |
| Rule across aggregates             | Event + subscriber (idempotent). Promote to outbox when losing an event is unacceptable (payments, stock).                                                              |
| Needs another context's data       | ACL port in the consumer's application layer + adapter; never use the other context's repositories or aggregates.                                                       |
| Rename a concept                   | Update glossary first, then code, persistence (migration), events (version them: `OfferCreated.v2`, keep consumers of v1).                                              |
| Split a context                    | Move aggregates with their persistence; replace direct calls with events/ACL; keep the old API stable until consumers move.                                             |
| Remove a feature                   | Delete the whole vertical slice (use case, wiring, route, tests); don't leave empty placeholders.                                                                       |

## Event evolution

- Events are a published contract: add fields as optional; never change meaning; version on breaking change.

## Review checklist for every DDD change

- [ ] Language matches glossary; no technical names for domain concepts.
- [ ] Invariants enforced in domain, covered by tests.
- [ ] One aggregate per transaction (or documented exception).
- [ ] Events recorded in domain, published after commit.
- [ ] Only domain error categories signaled; no per-controller remapping.
- [ ] Ports in domain/application; adapters depend inward.
- [ ] Naming/layer conventions and drift checks clean.
- [ ] Canvas/glossary updated.
