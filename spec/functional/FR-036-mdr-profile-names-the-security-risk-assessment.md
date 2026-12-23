---
id: FR-036
title: "The MDR software profile names the generated security risk assessment"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-035"
    type: "depends_on"
---

# FR-036: The MDR software profile names the generated security risk assessment

## Description

The `cybersecurity-risk-assessment` document renders the manufacturer's security
risk records, the controls that mitigate them, and the authored residual risk and
decision rationale. A submission profile that also asks the manufacturer for that
assessment has the work done twice. A profile that drops the whole request hides
the parts that the document does not write.

## Behavior

- Each of the sections `risk-management`, `software-lifecycle-and-verification`,
  `cybersecurity-risk-management` and
  `cybersecurity-verification-and-maintenance` of `eu-mdr-software` SHALL select
  `cybersecurity-risk-assessment` once.
- No client item of the profile SHALL ask for the security risks, their
  mitigating controls, the residual risk or the decision rationale.
- A client item SHALL stay for each part that the document does not write:

| Section | Client item | Part that the document does not write |
|---------|-------------|---------------------------------------|
| `risk-management` | `software-environment-security-risks` | Which of the assessed risks arise from the software environment |
| `cybersecurity-risk-management` | `security-risk-scoring-and-transfer` | The risk scoring method, the acceptance criteria, and the transfer of security risks into the safety risk assessment |
| `cybersecurity-verification-and-maintenance` | `post-market-security-review-findings` | The findings of lifecycle maintenance and post-market review |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-036-AC-1 | The four sections each select `cybersecurity-risk-assessment` once, no section has a client item `software-environment-security-risk-assessment`, `software-security-risk-assessment`, `cybersecurity-risk-assessment` or `cybersecurity-lifecycle-risk-assessment`, and each item of the table is in its section. The description of `post-market-security-review-findings` names lifecycle maintenance and post-market review. | Test |
| FR-036-AC-2 | A package generated from a repository with one security risk writes that risk in `DOS-CRA` and asks, in each section of the table, for that section's item. | Test |

## Dependencies

The generator of the `cybersecurity-risk-assessment` document owns its content.
