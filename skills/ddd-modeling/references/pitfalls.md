# Pitfalls seen in real code (and the fix)

| Defect | Symptom | Fix |
| --- | --- | --- |
| Immutability enforced in a way that breaks subtypes (e.g. TypeScript: `Object.freeze(this)` in a base constructor) | Subtypes with their own fields fail to construct | Make the stored value immutable (copy, read-only view, ownership), never lock the whole instance from the base |
| Error type identity lost (e.g. TypeScript: prototype forced to the base class) | Edge can't tell specific errors apart; everything maps to one status | Errors carry their concrete type/kind (subclass, enum variant, error code); test the classification |
| Events recorded, never pulled | Subscribers never run; silent feature loss | Publish pulled events after commit; awaited, isolated subscribers |
| Event bus subscribe is a no-op | Bus looks wired but delivers nothing | Test: publish reaches a fake subscriber |
| Constructor used where normalization is needed (`Slug::new(title)`) | Valid input rejected ("My Product") | Factory `from_raw` normalizes; constructor validates canonical form |
| Empty/sentinel value for an optional id | Optional field effectively required | Optional type (`Option`, nullable, `Optional`) |
| Change-to-same-value fails | Partial updates fail ("name already set") | Same value is a no-op |
| Time checks in rehydration | Loading an already-started offer fails | Creation-only checks in creation factories |
| Anemic aggregate (accessors only) | Rules scattered in handlers, duplicated | Behavior methods + invariants + tests |
| Raw UUID id while a typed id exists | Ids from different aggregates interchangeable | Typed ids everywhere |
| Unit of work port in infrastructure | Application depends outward | Port in shared application layer |
| Edge module importing feature wiring | Circular layering | Composition root passes dependencies to the edge |
| Controllers catching and remapping to "not found" | 400/403/409 reported as 404 | One edge mapping by error category |
| Untyped read ports (e.g. TypeScript: `Promise<any>`) | Contract drift to clients | Explicit DTO/read-model types |
| Another context's write repositories injected | Context coupling, distributed transactions | ACL read port or events |
| Dependency/runtime incompatibility in the test toolchain (e.g. TypeScript: ESM-only `uuid` in a CommonJS test runner) | Every test importing the value object fails | Prefer the standard library, or isolate the dependency behind a port |
| Unused patterns (generic Criteria, base Mapper) | Speculative generality, noise | Delete until a third real use appears |
