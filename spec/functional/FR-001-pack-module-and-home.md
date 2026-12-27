---
id: FR-001
title: "Pack module and home"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
---
# FR-001: Pack module and home

## Description

The repository SHALL use `spec/`, package `spec_clauses_eu_law`, and one `clause_sets` module. The module SHALL declare no object types, archetypes or edges. The module manifest SHALL list exactly these clause-set keys:

- `eu/mdr-2017-745@2026-07-19`
- `eu-mdcg/mdcg-2019-16@rev1`
- `eu/gdpr-2016-679@2016-05-04`
- `eu/ai-act-2024-1689@2026-07-27`
- `eu/ai-act-2024-1689-annex-iv@2026-07-27`
- `eu/eu-gmp-annex-11@2011-01`
- `eu/electricity-cybersecurity-2024-1366@2026-05-19`
- `eu/machinery-2023-1230@2026-07-27-data2`
- `unece/vehicle-cybersecurity-r155@2025-01-10-data2`
- `unece/vehicle-software-updates-r156@2026-06-04-data2`
- `eu/dora-2022-2554@2022-12-27-data2`
- `eu/mdr-2017-745-vigilance@2026-07-19`
- `unece/vehicle-cybersecurity-r155-notices@2025-01-10`

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-001-AC-1 | The manifest lists exactly the thirteen clause-set keys in the description, and Quire validates the specification with the module and its upstream registries. | Test |
| FR-001-AC-2 | Module declares no object types, archetypes or edges; install reports `pack: false`. | Test |

## Dependencies

Uses the clause-set, evaluation and publication contracts already implemented by quire and quoin, and the discharge contract of dossier.
