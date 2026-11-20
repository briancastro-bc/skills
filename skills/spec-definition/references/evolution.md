# Evolving a SPEC

Every change follows the same order: **SPEC → stories/proposals → traceability matrix → change log**. Ask the user to confirm the change before editing; never infer it.

## Change types

| Change | Steps |
| --- | --- |
| Add requirement | New ID (next free) → affected stories or a new story → traceability → change log |
| Modify requirement | Edit the row, keep the ID → re-check every story tracing to it → traceability → change log |
| Remove requirement | Keep the row as `removed (<reason>, vX.Y.Z)` → update or remove its scenarios → traceability → change log |
| Scope change (MVP boundary) | Update SPEC section 5 → promote or demote items → user approves the new split |
| Answer open question | Record answer + date in SPEC section 17 → update the requirements it unblocks → re-evaluate blocked stories |
| Split story | Original keeps its ID with reduced scope, or is marked `removed (split into US-xxx, US-yyy)`; new stories get new IDs |
| Demote story → proposal | Story marked `removed (moved to PROP-xxx)` → requirements move to SPEC Out of scope → new proposal with candidate requirements |
| Promote proposal → MVP | See below |

## Promotion steps

1. User confirms the promotion and the promotion criteria are met (or explicitly waived).
2. Resolve the proposal's open questions with the interview protocol (`references/elicitation.md`).
3. SPEC: move the item from Out of scope to In scope; add requirements with new `FR-`/`NFR-`/`BR-` IDs; add edge cases, data and NFRs.
4. Write the new stories (`references/user-stories.md`).
5. Proposal: status `accepted (promoted to US-xxx)`, decision log entry.
6. Update traceability, proposals index, version and change log.

## Status impacts

| Story status | When a traced requirement changes |
| --- | --- |
| `draft` | Update it in place. |
| `ready` | Update it and set back to `draft` until the user re-approves. |
| `done` | Do not rewrite history. Create a new story describing the change and link both. |

## Versioning (SPEC metadata)

| Bump | When |
| --- | --- |
| Major (`X.0.0`) | MVP boundary or scope changes, promotions, demotions |
| Minor (`0.X.0`) | Requirement added, modified or removed |
| Patch (`0.0.X`) | Wording, typos, clarifications with no behavior change |

Every bump adds a change log row (version, date, change, author) and updates "Last updated".

## Invariants

- IDs are never renumbered or reused, including removed ones.
- Nothing is silently deleted: removed items stay with a reason and version.
- After any change, run `references/review-checklist.md` on the affected parts.

## Sources

- ISO/IEC/IEEE 29148:2018, requirements management: change control, traceability and baselines.
