# SPEC: <project, feature or bounded context>

<!--
Copy to `docs/<apps|specs>/<feature-or-bounded-context>/SPEC.md`.
Write in the user's conversation language; translate headings consistently. Keep IDs in English.
Delete every guidance comment before approval. A section that does not apply says "N/A — <reason>"; never leave it empty.
-->

| Field        | Value                                                 |
| ------------ | ----------------------------------------------------- |
| Status       | draft \| in review \| approved                        |
| Version      | 0.1.0                                                 |
| Owner        | <person or team>                                      |
| Last updated | <YYYY-MM-DD>                                          |
| Related      | <links: designs, tickets, other specs, domain canvas> |

## 1. Summary

<!-- One paragraph: what is being built, for whom, and the outcome it delivers. -->

## 2. Problem statement

<!-- The why. What problem are we solving? Current situation, who is affected, impact of not solving it, objectives of this work. -->

## 3. Goals and success metrics

| Goal | Metric | Target | How it is measured |
| ---- | ------ | ------ | ------------------ |

## 4. Non-goals

<!-- What this work deliberately does NOT try to achieve, even later. Future ideas go to Out of scope (proposals), not here. -->

- ...

## 5. Scope

### In scope (MVP)

- ...

### Out of scope

<!-- Every item links to its proposal. -->

| Item | Proposal                                 |
| ---- | ---------------------------------------- |
| ...  | [PROP-001](proposals/PROP-001-<slug>.md) |

## 6. Users and actors

| Actor | Description | Permissions / capabilities |
| ----- | ----------- | -------------------------- |

## 7. Glossary

| Term | Definition | Example |
| ---- | ---------- | ------- |

## 8. Assumptions, constraints and dependencies

<!-- Only items confirmed by the user. Unconfirmed items are open questions (section 17). -->

- **Assumptions:** ...
- **Constraints:** (technical, legal, budget, deadlines) ...
- **Dependencies:** (teams, systems, third parties) ...

## 9. Solution overview

<!-- How the solution works from the user's perspective and the benefits for each actor. No implementation detail unless it is a confirmed constraint. -->

### UX/UI

<!-- UX flows, screen designs, wireframes or links to design material. "N/A — <reason>" when there is no interface. -->

## 10. Functional requirements

<!-- One behavior per row, EARS syntax (references/requirements-writing.md). Verification: test | demonstration | inspection | analysis. -->

| ID     | Requirement                                    | Rationale          | Verification |
| ------ | ---------------------------------------------- | ------------------ | ------------ |
| FR-001 | When <trigger>, the <system> shall <response>. | <why it is needed> | test         |

## 11. Business rules and workflows

### Business rules

| ID     | Rule                            | Applies to | Source                |
| ------ | ------------------------------- | ---------- | --------------------- |
| BR-001 | <rule that constrains behavior> | FR-001     | <who/what defines it> |

### Workflows

<!-- Flow, sequence or state diagrams (Mermaid) for every non-trivial process and entity lifecycle. -->

```mermaid
flowchart TD
    A[Start] --> B{Decision}
    B -->|Yes| C[Outcome]
    B -->|No| D[Alternative]
```

### CRUD matrix

<!-- Which actor can Create / Read / Update / Delete each entity. -->

| Entity   | <Actor A> | <Actor B> |
| -------- | --------- | --------- |
| <Entity> | CRUD      | R         |

## 12. Data

| Entity | Field | Type | Required | Validation | Notes |
| ------ | ----- | ---- | -------- | ---------- | ----- |

- **Retention and privacy:** <how long data is kept, personal data, deletion rules>

## 13. Edge cases and error handling

| Category                      | Case | Expected behavior | Requirement |
| ----------------------------- | ---- | ----------------- | ----------- |
| Null / empty                  |      |                   |             |
| Duplicates / idempotency      |      |                   |             |
| Concurrency / race conditions |      |                   |             |
| Permissions / visibility      |      |                   |             |
| Limits / boundaries           |      |                   |             |
| External failure              |      |                   |             |

## 14. Non-functional requirements

<!-- Every NFR is measurable. Categories: performance, security, privacy, availability, accessibility, observability, compliance, internationalization. -->

| ID      | Category    | Requirement                   | Measure / threshold         | Verification |
| ------- | ----------- | ----------------------------- | --------------------------- | ------------ |
| NFR-001 | performance | The <system> shall <quality>. | <number + unit + condition> | test         |

## 15. External interfaces and resources

<!-- External APIs, services, libraries and their documentation needed for this work. -->

| Interface / resource | Purpose | Link / contract |
| -------------------- | ------- | --------------- |

## 16. Delivery considerations

- **Migration:** <data or behavior migration needed>
- **Rollout:** <release strategy, feature flags, communication>
- **Rollback:** <how to revert safely and what data is affected>

## 17. Open questions

| ID     | Question | Owner | Blocks      | Status                             |
| ------ | -------- | ----- | ----------- | ---------------------------------- |
| OQ-001 |          |       | <FR/US ids> | open \| answered (<answer + date>) |

## 18. Traceability

### Requirements → user stories

| Requirement | User stories                            | Status                          |
| ----------- | --------------------------------------- | ------------------------------- |
| FR-001      | [US-001](user-stories/US-001-<slug>.md) | covered \| uncovered \| removed |

### Proposals index

| ID                                       | Title | Status   |
| ---------------------------------------- | ----- | -------- |
| [PROP-001](proposals/PROP-001-<slug>.md) |       | proposed |

## 19. Change log

| Version | Date         | Change        | Author |
| ------- | ------------ | ------------- | ------ |
| 0.1.0   | <YYYY-MM-DD> | Initial draft |        |
