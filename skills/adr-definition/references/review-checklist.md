# Review checklist

Run before reporting, and after every change on the affected ADRs and the index. Report each failed item; never present an ADR as ready with failures.

## Structure

- [ ] File name `ADR-<nnn>-<kebab-slug>.md`; ID unique, next free, never reused.
- [ ] Title `# ADR-<nnn>: <decision as a short imperative phrase>`.
- [ ] All sections present in order: status metadata, Context, Options considered, Decision, Consequences, Compliance, Notes.
- [ ] Metadata complete: Status, Date, Owner, Stakeholders (on acceptance), Supersedes / Superseded by, Related (optional).

## Content

- [ ] Context explains why (problem, need, constraint) and lists decision drivers; no implementation detail.
- [ ] At least 2 real options, status quo when applicable, each with pros, cons and outcome.
- [ ] Decision stated clearly ("We will ...") and consistent with the chosen option.
- [ ] Consequences include positives, negatives/trade-offs and risks.
- [ ] Compliance rules are verifiable; the verification mechanism appears only if confirmed.
- [ ] One decision per ADR.

## No invention

- [ ] Every context item, driver, option, consequence, rule, owner, stakeholder and date came from the user.
- [ ] Every unknown is an open question, not a guess.

## Lifecycle

- [ ] Status is one of Proposed, Accepted, Rejected, Superseded by ADR-xxx (translated consistently).
- [ ] Accepted or Rejected was set only on an explicit user decision; who decided is recorded.
- [ ] No Accepted ADR has open questions.
- [ ] Accepted: date, version and stakeholders recorded.
- [ ] Rejected: rejection reason recorded.
- [ ] Proposed with action points: each has an owner.
- [ ] Immutable ADRs were not edited beyond the status line / superseded-by link.
- [ ] Superseding: new ADR has `Supersedes`; old ADR shows `Superseded by` only after the new one is Accepted.
- [ ] No ADR deleted or renumbered.

## Index

- [ ] `README.md` lists every ADR: ID (linked), title, status, date, superseded by.
- [ ] Index status and dates match each ADR.
- [ ] All relative links resolve.

## Language and consistency

- [ ] ADR and index in the user's conversation language; headings and state names translated consistently.
- [ ] IDs, ID prefixes and file names in English, kebab-case.
- [ ] Same term for the same concept; SPEC/glossary language reused when present.
- [ ] `Related` IDs (FR-/NFR-/BR-/US-/PROP-, bounded contexts) exist.
- [ ] Version and changelog reflect the latest change.

## Sources

- AWS Prescriptive Guidance, "ADR process": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/adr-process.html
- AWS Prescriptive Guidance, "Appendix: Example ADR": https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/appendix.html
