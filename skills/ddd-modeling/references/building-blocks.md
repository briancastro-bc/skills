# Building blocks

Each block: purpose → rules → smells. Names in code spans are conceptual; use the project's casing (`fromPrimitives`, `from_primitives`, `FromPrimitives`). For idiomatic constructs per language see `language-mapping.md`.

## Value Object

- Purpose: a concept defined by its values (Money, Slug, Email, DateRange, typed ids).
- Rules:
  - Validate in the constructor or a named factory (`from_raw`, `create`); an invalid instance must never exist. Signal `InvalidArgument`.
  - Immutable: no setters, no in-place mutation. Never rely on immutability mechanisms that break subtype construction or extension; never leak mutable internals (return copies of collections, or read-only views).
  - Equality by value and by concrete type (an `OfferId` never equals a `CustomerId` with the same UUID).
  - Factories return the concrete type (generics, `Self`, associated functions, or one factory per type), not a base type.
  - Enum-like and collection value objects follow the same equality and immutability rules as scalar ones.
- Smells: public setters, `toggle()`-style mutation, validation duplicated in handlers, an empty/sentinel value for optional ids (use an optional type: `Option`, nullable, `Optional`).

## Entity / Aggregate Root

- Purpose: identity + lifecycle; the root guards a consistency boundary.
- Rules:
  - Encapsulated state, typed id, behavior methods named in the ubiquitous language (`verify`, `change_name`, `cancel`), not setters.
  - Creation factory: enforce creation invariants, record the creation event.
  - Rehydration factory (`from_primitives`): rebuild from storage only, no "not in the past" or other time-dependent checks.
  - `to_primitives` (or a mapper) for persistence; never expose internal mutable collections.
  - Idempotent behaviors where natural (changing to the same value is a no-op, not an error).
  - Reference other aggregates by typed id only; keep aggregates small.
  - Optimistic concurrency: if there is a `version`, increment it on every mutation and check it on save.
- Smells: only accessors (anemic), raw booleans/strings for domain states, invariants checked in handlers, aggregates holding other aggregates.

## Domain Event

- Past-tense name (`OfferCreated`), immutable payload with aggregate id and occurrence time, primitives/serializable data only.
- Recorded by the aggregate; published by the application layer after the transaction commits (publish the result of `pull_events`).
- Subscribers are idempotent; a failing subscriber is logged and isolated, it never rolls back the command. Use an outbox when delivery must be guaranteed.

## Domain Error

- Errors are distinguishable by type or kind (class hierarchy, enum variant, sum type, or stable error code) so the edge can classify them reliably.
- Categories: `InvalidArgument` (bad input/VO) · `NotFound` · `Conflict` (state/uniqueness rule) · `Forbidden` (ownership/permission rule).
- Specific errors belong to one category and carry a stable `code`. Raise or return them per language idiom (exception, `Result<T, E>`, error value). One edge adapter maps category → transport status; controllers don't catch-and-remap.

## Repository (write side)

- Port in domain, one per aggregate root, speaks aggregates and value objects: `save(agg)`, `find_by_id(id) -> Agg | none`, `exists_...(vo)`.
- Not-found convention: repositories return "none"; the handler decides and signals `NotFound`.
- A mapper in infrastructure converts storage rows/documents ↔ rehydration/primitives.

## Query repository (read side)

- Port in application (query side), returns DTOs/read models, never aggregates and never untyped/dynamic data.
- One shared pagination type.

## Unit of Work / transaction scope

- Port in application (`with_transaction(fn(scope))`); the scope exposes the write repositories a use case needs.
- One aggregate write per transaction by default; multi-aggregate writes need an explicit reason in the feature doc.

## Application service (command/query handler)

- One unit per use case: command or query, DTO, handler, handler test.
- Orchestrates: load → call aggregate behavior → save → publish events → return DTO. No business conditionals beyond orchestration.
- Never returns domain objects to presentation.

## Domain service

- Stateless rule that does not belong to a single aggregate and needs no I/O (pricing across items, availability calculation). If it needs I/O, it's an application concern with a port.

## Anti-corruption layer

- Consumer-side port (e.g. `CommentTargetExistenceChecker`) + adapter that talks to the other context. Never use another context's write repositories.

## Composition root

- One place wires ports to adapters (DI container, constructor injection, trait objects, generics, module wiring). Domain and application never construct adapters.
