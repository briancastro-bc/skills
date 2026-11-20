# Writing requirements

## Kinds and IDs

| Kind           | Prefix | What it states                                                      | Example                                                                                           |
| -------------- | ------ | ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Functional     | `FR-`  | A behavior the system performs                                      | When a customer confirms the order, the system shall send a confirmation email.                   |
| Business rule  | `BR-`  | A policy or constraint from the business, independent of the system | An order above 1,000 USD requires manager approval.                                               |
| Non-functional | `NFR-` | A measurable quality of the system                                  | The system shall return search results within 2 s for 95% of requests under 200 concurrent users. |

- IDs: prefix + 3 digits, sequential per kind, never renumbered or reused. Removed → keep the row, mark `removed (<reason>, vX.Y.Z)`.
- One requirement per row. "and" joining two behaviors → two requirements.

## Characteristics (ISO/IEC/IEEE 29148)

Each requirement must be:

| Characteristic | Check                                                                          |
| -------------- | ------------------------------------------------------------------------------ |
| Necessary      | Removing it would leave a stakeholder need unmet.                              |
| Appropriate    | Right level of detail; says _what_, not _how_ (unless a confirmed constraint). |
| Unambiguous    | Only one possible interpretation.                                              |
| Complete       | Needs nothing else to be understood (glossary terms allowed).                  |
| Singular       | States one capability or constraint.                                           |
| Feasible       | Achievable within confirmed constraints.                                       |
| Verifiable     | Its fulfilment can be proven (see verification methods).                       |
| Correct        | Accurately reflects what the user said.                                        |
| Conforming     | Follows this template and EARS syntax.                                         |

The set of requirements must be **complete** (no missing behavior or case), **consistent** (no contradictions or duplicates), **feasible**, **comprehensible** and **able to be validated** against the goals.

## EARS patterns

| Pattern           | English                                                               | Spanish                                                                          | Use for                         |
| ----------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------- | ------------------------------- |
| Ubiquitous        | The `<system>` shall `<response>`.                                    | El `<sistema>` deberá `<respuesta>`.                                             | Always-true behavior            |
| Event-driven      | When `<trigger>`, the `<system>` shall `<response>`.                  | Cuando `<disparador>`, el `<sistema>` deberá `<respuesta>`.                      | Reaction to an event            |
| State-driven      | While `<state>`, the `<system>` shall `<response>`.                   | Mientras `<estado>`, el `<sistema>` deberá `<respuesta>`.                        | Behavior during a state         |
| Unwanted behavior | If `<unwanted condition>`, then the `<system>` shall `<response>`.    | Si `<condición no deseada>`, entonces el `<sistema>` deberá `<respuesta>`.       | Errors, failures, invalid input |
| Optional feature  | Where `<feature is included>`, the `<system>` shall `<response>`.     | Donde `<se incluya la funcionalidad>`, el `<sistema>` deberá `<respuesta>`.      | Configurable/variant behavior   |
| Complex           | While `<state>`, when `<trigger>`, the `<system>` shall `<response>`. | Mientras `<estado>`, cuando `<disparador>`, el `<sistema>` deberá `<respuesta>`. | Combinations                    |

Use the same keywords in every requirement of a document. Translate them once, consistently, into the document language.

## Verification methods (ISO/IEC/IEEE 29148)

| Method        | When                                                                 |
| ------------- | -------------------------------------------------------------------- |
| Test          | Executable check with defined inputs and expected outputs (default). |
| Demonstration | Observing the system working, without detailed measurement.          |
| Inspection    | Reviewing documents, code, configuration or UI.                      |
| Analysis      | Models, calculations or simulations (e.g. capacity).                 |

## Vague terms

| Avoid                                    | Fix by                                                                       |
| ---------------------------------------- | ---------------------------------------------------------------------------- |
| fast, quickly, efficient, performant     | Number + unit + condition ("≤ 2 s for p95 under 200 users")                  |
| easy, user-friendly, intuitive           | Measurable criterion (steps, task success rate) or an accessibility standard |
| robust, reliable, secure                 | Concrete threat, availability % or failure behavior                          |
| support, handle, manage, process         | The exact behavior: create, reject, notify, store...                         |
| etc., and so on, such as                 | The complete list                                                            |
| and/or                                   | Two requirements, or state both cases explicitly                             |
| as appropriate, if needed, when possible | The condition, as an EARS trigger or state                                   |
| minimize, maximize, optimize             | Target value                                                                 |
| TBD, to be defined                       | An open question `OQ-xxx`                                                    |
| always, never, all                       | Confirm with the user; keep only if literally true                           |

NFRs are always measurable: a number, a unit and a condition, or a named standard (e.g. WCAG 2.2 AA).

## Sources

- ISO/IEC/IEEE 29148:2018, _Systems and software engineering — Life cycle processes — Requirements engineering_.
- Mavin, Wilkinson, Harwood, Novak, "Easy Approach to Requirements Syntax (EARS)", 17th IEEE International Requirements Engineering Conference (RE'09), 2009.
