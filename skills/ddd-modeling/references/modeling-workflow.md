# From the core domain to code

Run in order; stop and ask the user one question when a business rule is unknown. Never invent rules.

1. **Classify subdomains.** Core (competitive advantage, model deeply), supporting (model lightly), generic (buy/integrate: auth, payments, email). Put modeling effort where the core is.
2. **Ubiquitous language.** Glossary: term → definition → example → anti-term (words NOT to use). Code names must come from it.
3. **Event storming lite.** List domain events in past tense on a timeline (`AppointmentBooked`, `PaymentCaptured`). For each: the command that causes it, the actor, the policy that reacts to it ("when X, then Y").
4. **Find aggregates.** Group commands/events around the data that must be consistent *immediately*. Each group is an aggregate candidate. Apply:
   - protect true invariants inside the boundary;
   - small aggregates;
   - reference others by id;
   - eventual consistency across boundaries.
5. **Invariant table.** Aggregate → invariant → enforced in (creation/behavior/VO) → error category → test name.
6. **Bounded contexts + context map.** Where the same word means different things, split contexts. Mark relations: shared kernel, customer/supplier, ACL, published language (events).
7. **Use cases.** Commands (change state, return minimal DTO) and queries (read models). One unit each.
8. **Ports, then adapters.** Write repository ports, read ports, ACL ports; then implement adapters and wire them in the composition root.
9. **Tests.** Aggregate/VO tests from the invariant table (test-first), handler tests with in-memory fakes (unit of work, repositories, event bus), edge tests for error mapping and transport.

Record steps 2, 5 and 6 in `assets/domain-model-canvas.md` (copy it into the project's docs) and keep it updated as the model evolves.
