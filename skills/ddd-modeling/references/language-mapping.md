# Language mapping

Idiomatic constructs per building block. Illustrative; the project's established idioms win.

| Block | TypeScript | Rust | Java/Kotlin | C# | Go | Python |
| --- | --- | --- | --- | --- | --- | --- |
| Value object | class with `readonly` field, private ctor + factory | newtype `struct OfferPrice(Decimal)`; `fn new(..) -> Result<Self, DomainError>` | `record` / `data class` + validating ctor/`init` | `record` / `readonly record struct` | struct with unexported fields + `NewX(..) (X, error)` | `@dataclass(frozen=True)` + `__post_init__` |
| Typed id | subclass of an id base, or branded type | `struct OfferId(Uuid)` | `record OfferId(UUID value)` / `@JvmInline value class` | `readonly record struct OfferId(Guid Value)` | `type OfferId uuid.UUID` | `NewType` or frozen dataclass |
| Entity / aggregate root | class, private fields, behavior methods | struct with private fields + `impl` behaviors taking `&mut self` | class, private fields, no setters | class, private setters | struct, unexported fields, pointer-receiver methods | class, `_` fields, methods |
| Domain event | immutable class/interface, past-tense name | struct per event or `enum AppointmentEvent { Booked{..}, Canceled{..} }` | `record` / `data class` (sealed hierarchy) | `record` | struct implementing an `Event` interface | frozen dataclass |
| Domain error + categories | error class hierarchy with stable `code` | `enum DomainError { InvalidArgument { code, message }, NotFound {..}, Conflict {..}, Forbidden {..} }` with `thiserror` | sealed exception hierarchy / sealed class result | exception hierarchy or result type | sentinel/typed errors + `errors.Is/As` | exception hierarchy |
| Repository port | `interface` returning `Promise<Agg \| null>` | `trait OfferRepository { fn save(&self, o: &Offer) -> Result<(), RepositoryError>; }` | `interface` returning `Optional<Agg>` | `interface` returning `Task<Agg?>` | small `interface` in consumer package | `Protocol` / ABC |
| Unit of work | `withTransaction(fn(scope))` port | trait with closure/async fn taking a scope | `TransactionRunner` port (not framework annotations in domain) | `IUnitOfWork` port | `func(ctx, fn(Scope) error) error` | context manager port |
| Event bus | `interface EventBus { publish(events) }` | `trait EventBus { fn publish(&self, e: Vec<DomainEvent>) }` | `interface` | `interface` | `interface` | `Protocol` |
| Recording events | protected `record()`, `pullEvents()` clears | `Vec<DomainEvent>` field + `pull_events(&mut self) -> Vec<_>` via `std::mem::take` | list field + `pullEvents()` | list field + `PullEvents()` | slice field + `PullEvents()` | list field + `pull_events()` |
| Factory / rehydration | `static create` / `static fromPrimitives` returning the concrete type | associated fns `fn book(..) -> Result<Self, _>` / `fn from_primitives(..) -> Self` | static factories / companion object | static factories | `NewX` / `RehydrateX` | `@classmethod` |
| Immutability | `readonly`, return copies of arrays | ownership + no `&mut` API on VOs; return slices or clones | records, unmodifiable copies | `init`-only, `IReadOnlyList` | unexported fields, copy slices | frozen dataclasses, tuples |
| Composition root | DI container or manual wiring | `main`/binary crate builds `Arc<dyn Trait>` or generics | DI container, constructor injection | DI container | `main`/`cmd` wiring | entry-point wiring |
