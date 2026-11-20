# US-000 — <short title>

<!--
Copy to `user-stories/US-<nnn>-<kebab-slug>.md`.
Write in the user's conversation language; translate headings and Gherkin keywords consistently. Keep IDs in English.
Delete every guidance comment.
-->

| Field                | Value                   |
| -------------------- | ----------------------- |
| Status               | draft \| ready \| done  |
| SPEC                 | [SPEC.md](../SPEC.md)   |
| Requirements covered | FR-001, BR-001, NFR-001 |
| Depends on           | US-xxx \| none          |

<!--
Status meaning:
- draft: has open questions or is not yet approved.
- ready: meets the Definition of Ready.
- done: implemented and every acceptance criterion verified.
-->

## Story

**As a** <actor from SPEC section 6>
**I want** <capability>
**so that** <real benefit for that actor>.

## Context

<!-- Why this story exists and what a newcomer needs to know to implement it. Reference SPEC sections instead of copying them. -->

## Acceptance criteria

<!-- Cover the happy path, alternatives, and errors/edge cases. Tag each scenario with the requirement it verifies. Use concrete example values. -->

```gherkin
Feature: <capability>

  Background:
    Given <shared precondition>

  @FR-001
  Scenario: <happy path>
    Given <context>
    When <action or event>
    Then <observable outcome>

  @FR-002 @BR-001
  Scenario: <error or edge case>
    Given <context>
    When <action or event>
    Then <observable outcome>

  @FR-003
  Scenario Outline: <data variations>
    Given <context with "<input>">
    When <action>
    Then <outcome "<result>">

    Examples:
      | input | result |
      |       |        |
```

## Business rules applied

- BR-001: <short reminder; the SPEC holds the full rule>

## UX/UI notes

<!-- Screens, states, messages, links to designs. "N/A — <reason>" when there is no interface. -->

## Data and interfaces

| Field / endpoint / message | Validation / format | Notes |
| -------------------------- | ------------------- | ----- |

## Out of scope for this story

- <behavior covered elsewhere> → US-xxx / PROP-xxx

## Open questions

<!-- Must be empty for status `ready`. List OQ ids from the SPEC. -->

- none

## INVEST check

- [ ] **Independent** — can be delivered without waiting on unfinished stories (or dependencies are listed).
- [ ] **Negotiable** — describes the need, not a fixed implementation.
- [ ] **Valuable** — delivers value to the actor on its own.
- [ ] **Estimable** — the team understands it well enough to size it.
- [ ] **Small** — fits comfortably in one iteration.
- [ ] **Testable** — every acceptance criterion can be verified.

## Definition of Ready

- [ ] Traces to ≥1 SPEC requirement, and all of them exist in the SPEC.
- [ ] Acceptance criteria cover happy path, alternatives and errors/edge cases.
- [ ] No open questions block this story.
- [ ] Dependencies are identified.
- [ ] Approved by the user / product owner.

## Definition of Done

- [ ] Every acceptance criterion verified.
- [ ] Automated tests cover the acceptance criteria where applicable.
- [ ] SPEC traceability matrix updated.
