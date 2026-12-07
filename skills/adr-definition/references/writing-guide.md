# Writing guide

Interview section by section. Ask only what is missing; read existing code, SPEC and glossary to ask informed questions, never to infer answers. Unanswered → open question in Notes; the ADR stays Proposed.

## Question bank

| Section | Ask |
| --- | --- |
| Title | What exactly are we deciding? Can it be one short imperative phrase? |
| Status metadata | Who owns this ADR? Who are the stakeholders? Does it replace an earlier ADR? Which requirements, stories or bounded contexts does it relate to? |
| Context | What problem, need or constraint forces this decision now? What happens if we do nothing? |
| Decision drivers | Which functional/non-functional requirements, constraints (budget, team skills, deadlines, regulations) and quality attributes matter most? |
| Options | Which alternatives were seriously considered, including the status quo? Pros and cons of each? Why discard each one? |
| Decision | Which option do we take, and with what scope or limits? |
| Consequences | What gets better? What gets worse or more costly? Which risks appear, and how are they mitigated? |
| Compliance | Which rules must code and changes follow? How is compliance verified (code review, linter, architecture test...)? |
| Notes | Who is the author? Any open questions or pending action points? |

## Writing each section

- **Title**: the decision, not the topic. "ADR-004: Use PostgreSQL for order storage", not "Database".
- **Context**: neutral and why-focused. Describe forces and constraints; do not argue for the answer. Use the ubiquitous language of the SPEC or domain glossary when one exists.
- **Options**: at least 2 real options, compared fairly on the same drivers. Include the status quo when applicable. Each option ends with an outcome: chosen or discarded because ...
- **Decision**: one clear statement, "We will ...". Add scope or exclusions if they were decided.
- **Consequences**: positive, negative/trade-offs, risks. Negatives are mandatory; a mitigation is written only if the user gave one.
- **Compliance**: verifiable rules a reviewer can check with yes/no ("All services expose health checks at `/health`"). Add the verification mechanism only if confirmed.
- **Notes**: version, author, changelog row per change; open questions; action points with owners; rejection reason when Rejected.

## Versioning

- Proposed drafts: `0.x`; bump the minor (`0.1` → `0.2`) on every content change with a changelog row.
- On acceptance: the version is recorded with the date and stakeholders (use `1.0` unless the project already uses another convention).
- Immutable ADRs get no new versions; changes go to a new ADR (`references/evolution.md`).

## Anti-patterns

| Anti-pattern | Fix |
| --- | --- |
| Implementation detail instead of rationale | Move the how out; keep the why and trade-offs. |
| Single option | Ask for real alternatives; at least 2, status quo when applicable. |
| Only positive consequences | Ask what gets worse, costs more or becomes harder. |
| Invented data (drivers, numbers, owners, dates) | Ask; if unknown, record an open question. |
| Vague compliance ("follow best practices") | Rewrite as a checkable rule or ask for one. |
| Topic as title ("Messaging") | State the decision as an imperative phrase. |
| Editing an Accepted ADR | Write a superseding ADR. |
| Several decisions in one ADR | Split into one ADR per decision. |

## Sources

- AWS Prescriptive Guidance, "ADR process": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/adr-process.html
- AWS Prescriptive Guidance, "Appendix: Example ADR": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/appendix.html
