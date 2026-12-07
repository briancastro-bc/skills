# ADR process

An Architecture Decision Record (ADR) records one important architectural decision, its context and its consequences. The set of ADRs is the **decision log**: the team skims titles for project context and reads an ADR to dive into the rationale.

## When to write one (ADR-worthiness)

Write an ADR for every architecturally significant decision affecting the project or product:

| Category | Examples |
| --- | --- |
| Structure | Microservices, modular monolith, layering, patterns |
| Non-functional requirements | Security, high availability, fault tolerance |
| Dependencies | Coupling between components |
| Interfaces | APIs, published contracts, events |
| Construction techniques | Libraries, frameworks, tools, processes (e.g. branching strategy) |

- Functional and non-functional requirements are the usual inputs.
- Not ADR-worthy (tell the user, write no ADR): local, easily reversible choices with no effect on the categories above (naming a variable, a one-off refactor, formatting).
- Minimum content: context, decision, consequences. Focus on **why**, not how; the rationale lets others adopt the decision and stops uninvolved people from overruling it later.

## Roles

| Role | Responsibilities |
| --- | --- |
| ADR owner (author) | Maintains and communicates the ADR; submits it as Proposed; schedules and reschedules the review; formulates action points and assigns an owner to each; approves content changes before acceptance; changes the status. |
| Team | Anyone can create or contribute to an ADR; reviews it and decides: accept, rework, reject. |
| Code reviewer | Checks changes against accepted ADRs. |
| Agent | Drafts and maintains ADRs and the index. Never decides: sets Accepted/Rejected only on explicit user confirmation and records who decided. |

## Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Proposed: owner submits
    Proposed --> Proposed: action points (each with an owner), review rescheduled
    Proposed --> Accepted: team approves
    Proposed --> Rejected: team rejects (reason recorded)
    Accepted --> Superseded: new ADR accepted ("Superseded by ADR-xxx")
    Rejected --> [*]
    Superseded --> [*]
```

Accepted and Rejected ADRs are immutable (`references/evolution.md`).

## Review meeting

1. The owner submits the ADR as **Proposed** and schedules the review.
2. Silent reading: the meeting starts with a dedicated slot (about 10–15 minutes) where each member reads the ADR and adds comments and questions on unclear topics.
3. The owner reads out and discusses each comment with the team.
4. Outcome:
   - **Rework** → stays Proposed. The owner formulates action points and, with the team, assigns an owner to each; anyone can resolve them; the owner reschedules the review.
   - **Rejected** → the owner adds the rejection reason "to prevent future discussions on the same topic", then sets Rejected.
   - **Accepted** → the owner adds the date (timestamp), version and list of stakeholders, then sets Accepted.
5. Update the index on every status change.

The agent records the outcome only as the user reports it; open questions block acceptance.

## Adoption

- The team uses accepted ADRs as a reference in code and architecture reviews, and consults them for strategic product decisions.
- Every software change goes through peer review with at least one approval.
- A reviewer who finds a change violating an ADR asks the author of the change to update the code and shares the ADR link; once updated, the change is approved and merged.
- The Compliance section of each ADR lists the rules reviewers check.

## Sources

- AWS Prescriptive Guidance, "ADR process": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/adr-process.html
- AWS Prescriptive Guidance, "Appendix: Example ADR": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/appendix.html
- Richards and Ford, "Fundamentals of Software Architecture", 2020 (scope categories, cited by AWS).
