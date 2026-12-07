---
name: adr-definition
description: "Trigger: ADR, architecture decision record, architectural decision, decision log, supersede decision, technical decision, design decision, trade-off record. Draft, review, supersede and index Architecture Decision Records following the AWS ADR process, without inventing rationale."
license: MIT
metadata:
  author: "briancastro-bc"
  version: "1.0"
---

# ADR Definition

Load when a person makes, proposes, reviews or changes an important architectural decision, or asks to record, accept, reject or supersede an ADR.

Flow: **Proposed → review → Accepted | Rejected**, later **Superseded by ADR-xxx**. Every ADR records the context, the options, the decision and its consequences; the set of ADRs is the decision log.

## Hard Rules

- Never invent context, decision drivers, options, the decision, consequences, compliance rules, author, stakeholders or dates. Unknown → ask. If the user cannot answer → open question in the ADR's Notes; an ADR with open questions cannot move to Accepted.
- Focus on **why**, not **how**: rationale and trade-offs, not implementation detail.
- At least 2 real options, including status quo / "do nothing" when applicable. Only options the user confirms.
- Exactly 4 states: `Proposed`, `Accepted`, `Rejected`, `Superseded by ADR-xxx`. Every new ADR starts `Proposed`.
- The agent drafts and maintains; only the user/team decides. Never set `Accepted` or `Rejected` without explicit user confirmation; record who decided and when.
- Accepted and Rejected ADRs are immutable. Any change → a new ADR that supersedes the old one (`references/evolution.md`). Allowed edits on an immutable ADR: the status line / superseded-by link only. Never delete or renumber an ADR.
- Stable IDs: `ADR-` + 3 digits (`ADR-001`). Next ID = highest existing + 1; never reused. File name: `ADR-001-<kebab-slug>.md`.
- Output path: `docs/adr/` by default. Monorepo with several contexts/apps → ask the user where to store ADRs; never infer. If the folder exists, continue its numbering and index.
- The index `README.md` in the ADR folder is updated on every create and every status change.
- Generated ADRs and index are written in the user's conversation language. Translate template headings and state names consistently (e.g. Spanish: `Propuesto`, `Aceptado`, `Rechazado`, `Sustituido por ADR-xxx`). IDs, ID prefixes and file names stay in English, kebab-case.
- Documentation only: never generate code. Optional `Related` metadata may link `spec-definition` IDs (`FR-`/`NFR-`/`BR-`/`US-`/`PROP-`) or `ddd-modeling` bounded contexts; reuse their ubiquitous language when present. Never required.

## Decision Gates

| Situation | Action |
|---|---|
| New important decision, no ADR yet | Full flow (Execution Steps 1–10) |
| Is this decision ADR-worthy? | Criteria in `references/adr-process.md`; if not → tell the user, write no ADR |
| Change to an Accepted or Rejected ADR | New superseding ADR (`references/evolution.md`) |
| Edit to a Proposed ADR | Edit in place, changelog + version bump, owner approves (`references/evolution.md`) |
| Review outcome | Accepted, stays Proposed with action points (each with an owner), or Rejected with reason (`references/adr-process.md`) |
| Monorepo with several contexts/apps | Ask where to store ADRs; never infer |
| User cannot answer a question | Open question in Notes; ADR stays Proposed |
| Existing project code | Read it to ask informed questions, never to infer answers |
| SPEC or domain glossary/canvas exists | Reuse its IDs in `Related` and its ubiquitous language |

## Execution Steps

1. Confirm the output path and the document language. If the folder exists → read it and continue its numbering and index.
2. Read existing context: ADR index and ADRs, SPEC, domain glossary/canvas, relevant code.
3. Check ADR-worthiness (`references/adr-process.md`). Not worthy → tell the user and stop.
4. Interview the user section by section (`references/writing-guide.md`) until every section is answered or recorded as an open question.
5. Assign the next ID (highest existing + 1) and a kebab-case slug.
6. Draft the ADR from `assets/adr-template.md` with status `Proposed`.
7. Review the draft with the user and run `references/review-checklist.md`.
8. Set `Accepted` or `Rejected` only on an explicit user decision, following the review rules in `references/adr-process.md`; superseding follows `references/evolution.md`.
9. Create or update the index from `assets/adr-index-template.md`.
10. Report per the Output Contract.

## Output Layout

```
docs/adr/
├── README.md
└── ADR-001-<slug>.md
```

## Output Contract

Return: output path; files created/updated; ADR ID, title and status; superseded ADRs and their new status; open questions and action points (with owners); review-checklist results; anything unresolved (never silently assumed).

## References

- `references/`: `adr-process.md` (what, when, roles, lifecycle, review meeting, adoption), `writing-guide.md` (interview question bank, section writing, anti-patterns), `evolution.md` (immutability, superseding, Proposed edits, re-proposal), `review-checklist.md` (final quality gate).
- `assets/`: `adr-template.md`, `adr-index-template.md`, `examples/ADR-001-example.md`.
