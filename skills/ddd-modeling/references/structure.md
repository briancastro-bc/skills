# Structure and dependency checks

## Conceptual layering

```plain
shared kernel (small)    base aggregate/entity/value object, domain errors, event, bus ports, pagination
<context>/
  shared domain          ids/value objects shared by the context's aggregates (e.g. <Name>Id)
  <aggregate>/
    domain               aggregate root, value objects, events, errors, write repository port
    application          commands/queries + handlers + DTOs, read ports, ACL ports, transaction scope
    infrastructure       adapters: repositories, mappers, persistence schema, external clients
interface/presentation   controllers, CLI, consumers, transport DTOs; composition root
```

- Dependencies point inward: interface → application → domain; infrastructure → application/domain.
- Organize by context and aggregate first, by layer second (screaming architecture).
- Cross-cutting edge concerns (auth, error mapping, serialization) live at the edge and never depend on a specific feature's wiring.

## Naming

- Domain concepts use glossary names; no technical suffixes on domain types (`Appointment`, not `AppointmentEntity`).
- Adapters are named/prefixed by their technology (`postgres_`, `drizzle-`, `Jpa…`, `sqlx_`), ports by their role (`AppointmentRepository`, `OfferAvailabilityChecker`).
- Interface/presentation context names equal core context names.
- One import/module path style per project; follow the language's file-naming convention.

## Ecosystem mapping (examples)

| Ecosystem   | Contexts / aggregates                                  | Layers                                                                                        |
| ----------- | ------------------------------------------------------ | --------------------------------------------------------------------------------------------- |
| TypeScript  | folders `core/<context>/<aggregate>/`                  | `domain/`, `application/`, `infrastructure/` folders; adapters in `presentation/`             |
| Rust        | crates per context or modules `<context>::<aggregate>` | modules or crates `domain`, `application`, `infrastructure`; binary crate as composition root |
| Java/Kotlin | packages `com.acme.<context>.<aggregate>`              | subpackages `domain`, `application`, `infrastructure`; Gradle/Maven modules to enforce        |
| Go          | packages `internal/<context>/<aggregate>`              | packages `domain`, `app`, `adapter`; `cmd/` wires                                             |
| Python      | packages `<context>/<aggregate>/`                      | subpackages `domain`, `application`, `infrastructure`; import-linter contracts                |

Prefer build-level enforcement (separate crates/modules/packages, visibility) over conventions alone.

## Drift checks

Check intents (expect zero findings unless documented):

1. Domain imports no framework, ORM, or transport library.
2. Domain and application import nothing from infrastructure or interface.
3. Edge/cross-cutting code imports no feature wiring.
4. Domain/application raise or return only domain error categories (no generic errors outside documented stubs).
5. Read ports return typed DTOs, never untyped/dynamic data.
6. Value objects expose no mutators.
7. Persistence schema files live only in infrastructure.

Example commands (TypeScript layout; adapt paths and patterns):

```bash
rg -l "infrastructure|presentation" src/core --glob '**/{domain,application}/**'   # 2
rg -l "@nestjs|drizzle-orm|express" src/core --glob '**/domain/**'                  # 1
rg -c "throw new Error" src/core --glob '!**/infrastructure/**'                    # 4
rg -n "Promise<any>" src/core --glob '**/application/**'                           # 5
```

Example commands (Rust layout; adapt paths and crate names):

```bash
rg -n "use crate::(infrastructure|interface)" src/domain src/application             # 2
rg -n "use (sqlx|diesel|axum|actix_web|tonic)" src/domain                            # 1
rg -n "anyhow::|panic!\(|\.unwrap\(\)" src/domain src/application                     # 4
rg -n "pub fn set_" src/domain                                                        # 6
```
