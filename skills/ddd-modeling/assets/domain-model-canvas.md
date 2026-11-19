# Domain model canvas: <context name>

> Copy into the project (e.g. `docs/domain/<context>.md`) and keep it updated with every model change.

## Subdomain

Type: core | supporting | generic. Why it matters to the business:

## Ubiquitous language

| Term | Definition | Example | Don't say |
|---|---|---|---|

## Domain events (timeline)

| Event (past tense) | Caused by (command) | Actor | Policy reacting ("when… then…") |
|---|---|---|---|

## Aggregates

| Aggregate | Typed id | Holds (entities/VOs) | References by id |
|---|---|---|---|

## Invariants

| Aggregate | Invariant | Enforced in | Error category / code | Spec |
|---|---|---|---|---|

## Use cases

| Command / Query | Aggregate | Returns | Emits |
|---|---|---|---|

## Context map

| Upstream | Downstream | Relation (ACL, shared kernel, events, customer/supplier) | Port name |
|---|---|---|---|

## Open questions

- .
