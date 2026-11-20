# User stories

Write stories only after the user approved the MVP / out-of-scope split. One file per story: `user-stories/US-001-<kebab-slug>.md` from `assets/user-story-template.md`.

## Deriving stories from the SPEC

- Slice **vertically**: each story delivers observable value to an actor end to end. Never one story per technical layer (database, API, UI).
- Start from the main flows (SPEC 9–11), then alternatives and errors. Each FR/BR in scope lands in ≥1 story; NFRs land in the stories they constrain or in a dedicated story when cross-cutting.
- A story only contains behavior that exists in the SPEC. New behavior discovered while writing → update the SPEC first (`references/evolution.md`).

## Format (Connextra)

**As a** `<actor>` **I want** `<capability>` **so that** `<benefit>`.

- The actor comes from SPEC section 6; avoid a generic "user" when specific actors exist.
- The benefit is real value for that actor, not a restatement of the capability.
- The capability describes the need, not the UI or technology.

## INVEST

| Letter      | Meaning                                                                  |
| ----------- | ------------------------------------------------------------------------ |
| Independent | Deliverable on its own; unavoidable dependencies listed in `Depends on`. |
| Negotiable  | Describes intent; details are refined with the team.                     |
| Valuable    | Delivers value to an actor or the business.                              |
| Estimable   | Understood well enough to size it.                                       |
| Small       | Fits within one iteration.                                               |
| Testable    | Acceptance criteria can prove it is done.                                |

Failing **Small** or **Estimable** → split.

## Acceptance criteria (Gherkin)

- Describe behavior declaratively ("When the customer submits a valid order"), not UI steps ("click button X").
- One behavior per scenario; scenario titles state the outcome.
- Concrete example values ("a cart with 3 items totalling 120 USD"), not abstractions.
- `Background` for shared preconditions; `Scenario Outline` + `Examples` for data variations.
- Cover happy path, alternatives and the relevant edge cases from SPEC section 13.
- Tag each scenario with the requirement it verifies (`@FR-001 @BR-002`).
- Use localized keywords in the document language (e.g. Spanish: `Característica`, `Antecedentes`, `Escenario`, `Esquema del escenario`, `Ejemplos`, `Dado`, `Cuando`, `Entonces`, `Y`, `Pero`) and add `# language: es` as the first line of the block.

## Splitting patterns (Richard Lawrence)

| Pattern                  | Split by                                                                                    |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| Workflow steps           | Each step of the flow, or the simplest end-to-end path first                                |
| Business rule variations | One rule variant per story                                                                  |
| Happy / unhappy path     | Main flow first, error handling after                                                       |
| Data variations          | Data types or sources handled                                                               |
| Operations (CRUD)        | Create, read, update, delete separately                                                     |
| Interface variations     | One channel or interface first, others later                                                |
| Defer performance        | "Make it work" before "make it fast" — only with user agreement; the NFR stays traced       |
| Spike                    | Time-boxed investigation when the story cannot be estimated; record its outcome in the SPEC |

A split that creates out-of-MVP parts sends them to proposals, with user approval.

## Status and Definition of Ready

| Status  | Meaning                                             |
| ------- | --------------------------------------------------- |
| `draft` | Has open questions or is not approved yet           |
| `ready` | Meets the Definition of Ready in the template       |
| `done`  | Implemented and every acceptance criterion verified |

Never mark `ready` with an open question attached or a requirement missing from the SPEC.

## Coverage rules

- Every MVP requirement → ≥1 story. Every story → ≥1 requirement.
- Record coverage in SPEC section 18; an uncovered requirement is a gap to resolve, not to ignore.

## Sources

- Bill Wake, "INVEST in Good Stories, and SMART Tasks", 2003 (xp123.com).
- Mike Cohn, _User Stories Applied_, 2004 (role-feature-reason format originated at Connextra, 2001).
- Gherkin reference: https://cucumber.io/docs/gherkin/reference/ — localization: https://cucumber.io/docs/gherkin/languages/
- Richard Lawrence, "Patterns for Splitting User Stories" (humanizingwork.com).
