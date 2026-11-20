# Review checklist

Run before reporting, and after every change on the affected parts. Report each failed item; never mark a document approved with failures.

## Human readability

- [ ] Newcomer test: someone with no prior context could implement and verify from the documents alone.
- [ ] Every domain term is in the glossary; no unexplained acronyms.
- [ ] Behavior is described, not implementation (except confirmed constraints).
- [ ] Diagrams exist for every non-trivial flow or lifecycle.

## Requirement quality

- [ ] Each requirement meets the ISO/IEC/IEEE 29148 characteristics (`references/requirements-writing.md`).
- [ ] Each requirement uses an EARS pattern and states one behavior.
- [ ] No vague terms; no "TBD" without an `OQ-xxx`.
- [ ] Each requirement has a verification method.
- [ ] Every NFR is measurable (number + unit + condition, or a named standard).

## Completeness

- [ ] Every SPEC section is filled or marked `N/A — <reason>`.
- [ ] Edge cases cover null/empty, duplicates, concurrency, permissions, limits and external failures (or N/A with reason).
- [ ] Every actor's permissions are defined (CRUD matrix).
- [ ] Nothing in the documents was invented: every rule, number and limit came from the user.

## Traceability

- [ ] Every MVP requirement is covered by ≥1 story; every story traces to ≥1 existing requirement.
- [ ] Every Out of scope item links to a proposal; every proposal is in the proposals index.
- [ ] All relative links resolve.

## User stories

- [ ] Connextra format with an actor from the SPEC and a real benefit.
- [ ] INVEST check passes, or the gap is reported.
- [ ] Gherkin scenarios cover happy path, alternatives and errors/edge cases, tagged with requirement IDs.
- [ ] Status is honest: no `ready` story with open questions; no `done` story without verified criteria.

## Proposals

- [ ] No proposal overlaps MVP behavior.
- [ ] Candidate requirements are labelled `(candidate)` and have no committed IDs.
- [ ] Each has a deferral reason and promotion criteria.

## Open questions

- [ ] Each has an owner and lists what it blocks.
- [ ] Every blocked story is `draft`.

## Consistency

- [ ] Same term for the same concept everywhere.
- [ ] IDs are unique and never reused; removed items are marked with a reason.
- [ ] One document language; translated headings and keywords are consistent.
- [ ] SPEC version, "Last updated" and change log reflect the latest change.

## Sources

- ISO/IEC/IEEE 29148:2018 (characteristics of requirements and requirement sets).
- Mavin et al., "Easy Approach to Requirements Syntax (EARS)", RE'09, 2009.
- Bill Wake, "INVEST in Good Stories, and SMART Tasks", 2003.
- Gherkin reference: https://cucumber.io/docs/gherkin/reference/
