---
name: spec-definition
description: "Trigger: new project, feature or idea, requirements, spec, specification, SPEC.md, user stories, proposals, MVP scope, out of scope. Define a human-readable SPEC, split it into MVP user stories and out-of-scope proposals, and keep them consistent as they evolve."
license: MIT
metadata:
  author: "briancastro-bc"
  version: "1.0"
---

# Spec Definition

Load when a person describes an idea, project, feature or requirement that must be specified before building, or when an existing SPEC, user story or proposal must change.

Flow: **SPEC → Proposals → User Stories**. The SPEC defines everything globally; what is outside the MVP becomes a proposal; what is inside the MVP becomes user stories.

## Hard Rules

- Never invent requirements, actors, rules, numbers, limits or data. Unknown → ask. If the user cannot answer → open question (`OQ-xxx`) in the SPEC; every affected story stays `draft`.
- Human-readable first: a person with no prior context (developer, QA, PM) or an AI agent must be able to implement and verify from the documents alone. Define every domain term in the glossary; no unexplained acronyms; describe behavior, not implementation, unless it is a confirmed constraint.
- The SPEC is the single source of truth: it covers all cases (main flows, alternatives, errors, edge cases, non-functional requirements) and states the MVP boundary. Stories never contain behavior absent from the SPEC.
- Requirements meet the ISO/IEC/IEEE 29148 characteristics and use EARS syntax: one requirement per statement, each with an ID and a verification method.
- Stories use Connextra format, pass INVEST, and carry Gherkin acceptance criteria. Traceability is bidirectional: every MVP requirement is covered by ≥1 story; every story traces to ≥1 requirement.
- Proposals hold everything outside the MVP; never mix them with stories. Promoting a proposal updates the SPEC first.
- Stable IDs: `FR-`, `NFR-`, `BR-`, `US-`, `PROP-`, `OQ-` + 3 digits (`FR-001`). Never renumber or reuse; removed items are marked with a reason, never silently deleted.
- Confirm the output path with the user every time. Pattern: `docs/<apps|specs>/<feature-or-bounded-context>/` (monorepo → app name segment; single app → `specs`).
- The user approves the MVP / out-of-scope split explicitly before any story is written.
- Generated documents are written in the user's conversation language. Translate template headings and EARS/Gherkin keywords consistently (Gherkin supports localized keywords, e.g. Spanish `Característica`/`Escenario`/`Dado`/`Cuando`/`Entonces`; EARS in Spanish: "Cuando <disparador>, el sistema deberá <respuesta>"). IDs, ID prefixes and file names stay in English, kebab-case.
- Documentation only: never generate code. If a `ddd-modeling` canvas or glossary exists, reuse its ubiquitous language.

## Decision Gates

| Situation | Action |
|---|---|
| New idea, project or feature, no SPEC yet | Full flow (Execution Steps 1–8) |
| SPEC exists and something changes | `references/evolution.md` |
| Promote a proposal into the MVP | `references/evolution.md` (promotion) |
| Story too big or fails INVEST | Split patterns in `references/user-stories.md` |
| Item marked "later", "nice to have", "not needed for launch" | Proposal (`references/proposals.md`) |
| User cannot answer a question | `OQ-xxx` in the SPEC; block affected stories (`draft`) |
| Vague wording ("fast", "easy", "etc.") | Rewrite per `references/requirements-writing.md` |
| Existing project code | Read it to ask informed questions, never to infer answers |

## Execution Steps

1. Confirm the output path and the document language. If the folder already exists → evolve mode (`references/evolution.md`).
2. Read existing context: README, existing specs, domain canvas/glossary, relevant code.
3. Interview the user by rounds (`references/elicitation.md`) until every SPEC section is answered or marked N/A with a reason.
4. Draft `SPEC.md` from `assets/spec-template.md`; write requirements per `references/requirements-writing.md`.
5. Review the SPEC with the user, resolve open questions, and get explicit approval of the MVP / out-of-scope split.
6. Write one file per user story from `assets/user-story-template.md` (`references/user-stories.md`).
7. Write one file per proposal from `assets/proposal-template.md` (`references/proposals.md`).
8. Update the traceability matrix and proposals index in the SPEC, run `references/review-checklist.md`, report.

## Output Layout

```
docs/<apps|specs>/<feature-or-bounded-context>/
├── SPEC.md
├── user-stories/
│   └── US-001-<slug>.md
└── proposals/
    └── PROP-001-<slug>.md
```

## Output Contract

Return: output path; files created/updated; counts of FR/NFR/BR; stories with status and covered requirements; proposals with status; open questions and what they block; review-checklist results; anything unresolved (never silently assumed).

## References

- `references/`: `elicitation.md` (interview protocol and question bank), `requirements-writing.md` (29148 characteristics, EARS, vague terms), `user-stories.md` (Connextra, INVEST, Gherkin, splitting), `proposals.md` (out-of-scope lifecycle), `evolution.md` (changes, promotion, versioning), `review-checklist.md` (final quality gate).
- `assets/`: `spec-template.md`, `user-story-template.md`, `proposal-template.md`.
