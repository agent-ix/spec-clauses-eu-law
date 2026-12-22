---
id: FR-005
title: "MDCG companion"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---
# FR-005: MDCG companion

## Description

The MDCG set SHALL use the key, source and section IDs in `spec.md`, with recommended force.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | MDCG IDs equal the table exactly. | Test |
| FR-005-AC-3 | All guidance clauses are recommended. | Test |
| FR-005-AC-4 | Security-goal section `2.1` expects `security-risk-records`. Post-market and vigilance sections `5.1` and `5.2` expect the customer-supplied `written-procedure`, and no section outside `3.8` expects `release-record` or `anomaly-list`. Section `3.8` expects `security-risk-records`. | Test |

## Dependencies

Depends on FR-001, FR-002, FR-003, and FR-006.
