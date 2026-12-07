# ADR-000: <decision as a short imperative phrase>

<!--
Copy to `<adr-folder>/ADR-<nnn>-<kebab-slug>.md` (default folder: `docs/adr/`).
Write in the user's conversation language; translate headings and state names consistently
(e.g. Spanish: Propuesto, Aceptado, Rechazado, Sustituido por ADR-xxx). Keep IDs and file names in English.
Title example: "ADR-001: Use a modular monolith".
Never invent content: every field comes from the user; unknowns go to "Open questions".
-->

| Field | Value |
| --- | --- |
| Status | Proposed \| Accepted \| Rejected \| Superseded by [ADR-xxx](ADR-xxx-<slug>.md) |
| Date | <YYYY-MM-DD of the last status change> |
| Owner | <ADR owner / author> |
| Stakeholders | <filled on acceptance> |
| Supersedes | [ADR-xxx](ADR-xxx-<slug>.md) \| — |
| Superseded by | [ADR-xxx](ADR-xxx-<slug>.md) \| — |
| Related | FR-xxx, NFR-xxx, US-xxx, PROP-xxx, <bounded context> \| — |

## Context

<!--
The problem, need or constraint that motivates this decision. Focus on WHY, not HOW.
Neutral: describe the forces, not the answer.
-->

### Decision drivers

<!-- Functional and non-functional requirements, constraints, quality attributes that shape the decision. -->

- ...

## Options considered

<!--
At least 2 real options confirmed by the user, including status quo / "do nothing" when applicable.
For each: short summary, pros, cons, and why it was chosen or discarded.
-->

### Option 1: <name>

<!-- Summary. -->

- Pros: ...
- Cons: ...
- Outcome: chosen \| discarded because ...

### Option 2: <name>

- Pros: ...
- Cons: ...
- Outcome: chosen \| discarded because ...

## Decision

<!-- The chosen path, stated clearly: "We will ...". -->

We will ...

## Consequences

<!-- Include negatives. A decision with only positive consequences is incomplete. -->

### Positive

- ...

### Negative / trade-offs

- ...

### Risks

<!-- Risk → mitigation (only if known; otherwise an open question). -->

- ...

## Compliance

<!--
Verifiable rules or guidelines derived from the decision that code reviewers check
(e.g. "main and develop branches must be Protected").
Add how compliance is verified (code review, linter, architecture test...) only if the user confirms it.
-->

- ...

## Notes

| Field | Value |
| --- | --- |
| Version | 0.1 |
| Author | <author> |

### Open questions

<!-- Unanswered items. The ADR cannot move to Accepted while any remain. -->

- ...

### Action points

<!-- From reviews that keep the ADR Proposed. Each item has an owner. -->

| Action | Owner | Status |
| --- | --- | --- |
| ... | ... | open |

### Rejection reason

<!-- Only when Rejected: why, to avoid future discussions on the same topic. Otherwise remove this section. -->

### Changelog

| Version | Date | Change |
| --- | --- | --- |
| 0.1 | <YYYY-MM-DD> | Initial proposal |
