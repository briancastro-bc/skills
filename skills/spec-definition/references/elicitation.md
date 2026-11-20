# Elicitation interview

Mandatory before writing. The goal is to make every rule explicit, not to fill gaps. Never invent an answer.

## Protocol

- Rounds of **≤5 questions**, **one theme per round**, in the order below. Skip a theme only when already answered.
- Ask concrete questions. Offer options when they help the user decide ("A, B, or something else?"); never pick one for them.
- Before each new round, restate what you understood in 2–4 bullets so the user can correct it.
- Record answers as they come (who said it, when, if relevant). Use the user's words for domain terms.
- "I don't know" / "decide later" → open question `OQ-xxx` with owner and what it blocks. Never replace it with a guess.
- Conflicting answers → show the conflict and ask which one holds.
- Existing code or documents inform questions ("the code limits names to 50 characters — is that a rule?"), never answers.
- Before writing stories, present the MVP / out-of-scope split and get explicit approval.

## Round order and question bank

| # | Theme | SPEC section | Questions |
| --- | --- | --- | --- |
| 1 | Problem and goals | 1, 2, 3 | What problem exists today? Who suffers it and how? What happens if nothing is done? What outcome means success? |
| 2 | Users and actors | 6, 7 | Who uses it? Which roles exist and what can each one do or not do? Any external systems acting as actors? Which words does the business use? |
| 3 | Scope | 4, 5 | What must exist on day one (MVP)? What can wait? What will never be done? |
| 4 | Main flows | 9, 10, 11 | Walk through the main scenario step by step. What triggers it? What does the actor see/get at the end? |
| 5 | Alternatives, errors, edge cases | 13 | What if data is missing, duplicated or invalid? Two people at the same time? Without permission? At the limits? An external service fails? |
| 6 | Business rules | 11 | Which rules, calculations, limits, states and transitions apply? Who defines them? Do they change by actor, region, time? |
| 7 | Data | 12 | Which information is captured, shown, stored? Required fields and formats? Personal data? How long is it kept? |
| 8 | Non-functional | 14 | Expected volume and response time? Availability? Security and privacy obligations? Accessibility? Languages? Audit/logging? |
| 9 | Constraints, dependencies, interfaces | 8, 15, 16 | Mandatory technologies, deadlines, budget, regulations? Other teams or systems involved? External APIs? Migration or rollback needs? |
| 10 | Success metrics | 3 | How will we measure that it worked? Target value and time frame? |

## Stop condition

Stop interviewing when every template section is answered, marked `N/A — <reason>` by the user, or recorded as an open question. Then draft the SPEC.

## Sources

- ISO/IEC/IEEE 29148:2018, stakeholder needs and requirements definition process.
