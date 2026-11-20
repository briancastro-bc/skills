# Proposals

A proposal records a future capability that is **outside the MVP**. It keeps good ideas visible without committing to them. One file per proposal: `proposals/PROP-001-<kebab-slug>.md` from `assets/proposal-template.md`.

## What becomes a proposal

- Items the user placed outside the MVP ("later", "phase 2", "nice to have", "not needed for launch").
- Ideas discovered during the interview that the user decides not to include now.
- Story parts cut by a split that the user agrees to defer.
- Stories demoted from the MVP (`references/evolution.md`).

Not a proposal: non-goals (things that will never be done — SPEC section 4) and unanswered questions (open questions — SPEC section 17).

## Writing rules

- Every SPEC "Out of scope" item links to exactly one proposal, and every proposal appears in the SPEC proposals index.
- State the deferral reason in the user's words.
- Proposed behavior uses EARS but is labelled `(candidate)`; candidate requirements get no `FR-`/`NFR-`/`BR-` IDs until promoted.
- Never overlap with MVP behavior. If it modifies an MVP behavior, describe the change and reference the affected requirement.
- List what the MVP must not block, but never ask the MVP to implement anything for the proposal.
- Same human-readability bar as the SPEC: a newcomer must understand the idea and its value.

## Lifecycle

| Status       | Meaning                                             |
| ------------ | --------------------------------------------------- |
| `proposed`   | Recorded, not scheduled                             |
| `accepted`   | Promoted into scope; links to the resulting stories |
| `rejected`   | Discarded; keep the file and the reason             |
| `superseded` | Replaced by another proposal; link to it            |

Never delete a proposal file; change its status and log the decision.

## Promotion (summary)

User decides → SPEC first (scope, requirements with new IDs, traceability) → new stories → proposal `accepted` with links → change log. Full steps in `references/evolution.md`.

## Sources

- ISO/IEC/IEEE 29148:2018, requirements management and traceability (out-of-scope items kept recorded for future baselines).
