# Evolving ADRs

Ask the user to confirm every change before editing; never infer it. Update the index after every change.

## Immutability

| ADR status | What may change |
| --- | --- |
| Proposed | Any content: edit in place (see below). |
| Accepted | Nothing, except the status line / superseded-by link when a newer ADR is accepted. |
| Rejected | Nothing. Re-proposal needs a new ADR. |
| Superseded by ADR-xxx | Nothing. |

## Editing a Proposed ADR

1. Apply the change confirmed by the user.
2. Bump the version (`0.1` → `0.2`) and add a changelog row (version, date, change).
3. The ADR owner approves the change; record it if someone else proposed it.
4. Resolve or update open questions and action points affected.

## Superseding flow

1. The user confirms that an accepted decision must change.
2. Create a new ADR with the next ID, status Proposed, `Supersedes: ADR-xxx`, and a context explaining what changed and why.
3. Interview and review it like any new ADR (`references/writing-guide.md`, `references/adr-process.md`).
4. Only when the new ADR is **Accepted** (explicit user decision): set the old ADR status to `Superseded by ADR-yyy` with a link, and fill `Superseded by` in its metadata. Touch nothing else in the old ADR.
5. Index: new row for the new ADR; old row's status and "Superseded by" columns updated.
6. If the new ADR is rejected or stays Proposed, the old ADR remains Accepted and unchanged.

A partial change (one rule, one scope limit) is still a new ADR that supersedes the old one; restate the parts that remain valid so the new ADR stands alone.

## Re-proposing a rejected decision

- Create a new ADR (next ID) that references the rejected one in `Related` and states what changed since the rejection (new context, drivers or options).
- The rejected ADR stays Rejected and unchanged; it is not superseded.

## Invariants

- Never delete an ADR, never renumber, never reuse an ID.
- Old documents are kept: the decision log is the history.
- After any change, run `references/review-checklist.md` on the affected ADRs and the index.

## Sources

- AWS Prescriptive Guidance, "ADR process" (ADR review process, immutability, superseding): https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/adr-process.html
