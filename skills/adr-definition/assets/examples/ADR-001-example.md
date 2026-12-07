# ADR-001: Use an adapted GitFlow workflow to develop application ABC

<!--
Example adapted from the AWS Prescriptive Guidance ADR appendix:
https://docs.aws.amazon.com/es_es/prescriptive-guidance/latest/architectural-decision-records/appendix.html
Written in English for reference; generated ADRs follow the user's conversation language.
Notes (version 0.1, changelog) are kept as in the AWS source.
-->

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2022-03-11 |
| Owner | Jane Doe |
| Stakeholders | ABC development team |
| Supersedes | — |
| Superseded by | — |
| Related | — |

## Context

ABC application is a packaged solution, deployed to the customer's environment by using a deployment package. We need a development process that enables a controllable feature, hotfix and release pipeline.

### Decision drivers

- Release versioning of the packaged application must be controllable.
- No extra complexity that slows down fixing bugs in production releases.

## Options considered

<!--
Illustrative addition for this template: the AWS appendix example has no "Options considered" section.
The options below show how the section is filled; they are not part of the AWS source.
-->

### Option 1: Trunk-based development

- Pros: simpler; less overhead.
- Cons: less control over release versioning of a packaged solution.
- Outcome: discarded because release versioning must be controllable.

### Option 2: GitHub flow

- Pros: simpler; less overhead.
- Cons: less control over release versioning of a packaged solution.
- Outcome: discarded for the same reason.

### Option 3: Adapted GitFlow

- Pros: controllable release versioning.
- Cons: more complicated; more overhead.
- Outcome: chosen.

## Decision

We will use an adapted version of the GitFlow workflow to develop ABC application.

For simplicity, we will not use the `hotfix/*` and `release/*` branches, because ABC application is packaged instead of deployed to a specific environment. The agreed branching strategy:

- Each repository has a protected `main` branch used to tag releases.
- Each repository has a protected `develop` branch for all ongoing development work.

## Consequences

### Positive

- The adapted GitFlow process lets us control release versioning of ABC application.

### Negative / trade-offs

- GitFlow is more complicated than trunk-based development or GitHub flow and has more overhead.

### Risks

- None recorded.

## Compliance

- The `main` and `develop` branches in each repository must be marked as Protected.
- Changes to the `main` and `develop` branches must be propagated by using merge requests.
- At least one approval is required for every merge request.

## Notes

| Field | Value |
| --- | --- |
| Version | 0.1 |
| Author | Jane Doe |

### Changelog

| Version | Date | Change |
| --- | --- | --- |
| 0.1 | — | Initial proposed version |
