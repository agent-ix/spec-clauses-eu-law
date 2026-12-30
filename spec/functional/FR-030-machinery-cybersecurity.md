---
id: FR-030
title: "EU machinery software, control system and conformity clause set and submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-030: EU machinery software, control system and conformity clause set and submission profile

## Description

The module SHALL ship original summaries and EU citations for the manufacturer duties, the safety control system and software requirements, the technical documentation and the conformity steps of Regulation (EU) 2023/1230, consolidated to 27 July 2026. The set key is `eu/machinery-2023-1230@2026-07-27-data2`. The citation SHALL identify the general application date of 20 January 2027 in corrected Article 54.

The date is reference information and SHALL NOT change an evaluation. The README section on this profile SHALL say that the provisions apply from that date and that an evaluation and the matrix do not show it.

The version keeps the date of the source text and adds `data2` for the changed clause data. The key without the suffix stays the released set of three clauses.

## Behavior

### Coverage

| Part of the Regulation | Provisions with a clause |
|---|---|
| Duties of the manufacturer | Articles 10(1) to (10), 18 and 19 |
| Declaration, marking and assessment route | Articles 21, 24 and 25(2) to (4); Annex V, Part A; Annex VI |
| Risk assessment and safety integration | Annex III, Part B, point 1, and section 1.1.2 |
| Software, corruption and control systems | Annex III, sections 1.1.6(f) and (g), 1.1.9, and all of 1.2 |
| Autonomous and remote operation | Annex III, section 3.2.4 and the introductory part of section 3.3 |
| Technical documentation | Annex IV, Part A, points (a) to (o) |

- Every part of the Regulation without a clause SHALL be named in `scope.omissions` with the reason. The reason for the other hazards of Annex III SHALL say that the manufacturer needs those requirements in addition to this set.
- `scope.comparison` SHALL say whether the finished clauses were compared with the text. Dossier refuses a `scope` without it.
- A clause that depends on a hazard SHALL NOT claim that the hazard exists. Annex III, Part B, point 2, leaves that to the risk assessment.
- The unnumbered lists of section 1.2.1 SHALL have the suffixes `self-evolving`, `behaviour` and `wireless` in the clause ID, because their point letters repeat those of the first list.

### Scope dimensions

| Dimension | Values | Meaning |
|---|---|---|
| `machinery_annex_iii_applies` | `yes`, `no` | The duties of the manufacturer and Annex III apply to the product and to its placing on the market or putting into service |
| `safety_control_system` | `yes`, `no` | The product has a control system that serves safety |
| `post_market_safety_software_uploads` | `yes`, `no` | Safety software is uploaded after the product is placed on the market or put into service |
| `machinery_conformity_route` | `annex_i_part_a`, `annex_i_part_b`, `not_listed` | The part of Annex I that lists the category of the product |
| `machinery_self_evolving_behaviour` | `yes`, `no` | The product has fully or partially self-evolving behaviour or logic and is designed for varying levels of autonomy |
| `machinery_sensor_remote_or_autonomous` | `yes`, `no` | The product is sensor-fed, remotely driven or autonomous, and sensor data controls safety-related operations |
| `machinery_mobility` | `autonomous`, `other_mobile`, `not_mobile` | Whether the product is mobile, and if so whether it is autonomous |

A person declares each value. Every clause SHALL depend on `machinery_annex_iii_applies`. Without enough context to decide a clause, the clause set SHALL report unresolved applicability.

### Submission profile

The `eu-machinery-cybersecurity` submission profile SHALL place every clause of the set in exactly one section. The clauses of one section SHALL have the same condition, so that a section either applies or does not. It SHALL select the threat model, security controls and verification report for the sections that software records can support. It SHALL map release snapshots and verified signed releases through the release record document. It SHALL ask the manufacturer for what no record of the repository can show, such as the technical documentation, the declaration, the marking and the record of the conformity assessment.

The profile SHALL identify installed software and intervention records the manufacturer supplies. When post-market safety software uploads are in scope, the profile SHALL request evidence before the first upload that tracing is enabled for intervention data and uploaded safety software versions. After an upload, the profile SHALL also request the actual trace and evidence of five-year retention from the date of that upload. A signed release is one form of evidence for an identified version. The profile SHALL leave adequacy and legal conformity decisions to the manufacturer.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-030-AC-1 | The installed source profile selects the Machinery Regulation set. In-scope declarations bind section 1.1.9, and all of section 1.2.1 except its self-evolving part with a safety control system. Section 1.2.1(f) binds when post-market safety software uploads are in scope. With that dimension absent its result is unresolved. With a negative declaration it does not bind, and an out-of-scope product binds none of the rows. | Test |
| FR-030-AC-2 | The staged npm archive contains the clause set, source profile and submission profile. Shared output definitions match the EU pack catalog. | Test |
| FR-030-AC-3 | The submission package from a declared fixture includes the threat model, security controls, verification report and release record. The release record reports missing snapshot and signature verification evidence in the deliberately incomplete fixture. Section 1.2.1(f) alone requests evidence of enabled tracing before the first upload and logs with five-year retention evidence after upload. Neither is a client evidence gap when uploads are out of scope. | Test |
| FR-030-AC-4 | The committed incomplete package exports to a fresh DOCX and exits 1. The exported package shows applicable and non-applicable section rows, a named manufacturer evidence gap, and the release record's missing snapshot and signed release verification gaps. | Test |
| FR-030-AC-5 | The matrix of `dossier` on 19 January 2027 and on 20 January 2027 has the same rows, reports the declared clauses as applicable on both and holds no application date. The clause set identifier and the README section state the date, and the README says that an evaluation does not show it. | Test |
| FR-030-AC-6 | Exactly one of the clauses of Article 25(2), (3) and (4) binds for each declared conformity route, and none is decided without one. The clauses on self-evolving behaviour, supervision and remote control bind only for the declared kind of product. | Test |
| FR-030-AC-7 | Every paragraph of Article 10, every point of Annex IV, Part A, and every section of 1.2 is held by a clause. The scope block states an omission with a reason for the other hazards of Annex III, for the other economic operators and for the module annexes. | Test |
| FR-030-AC-8 | Every clause of the set stands in exactly one section of the submission profile, and the clauses of a section have the same condition. | Test |
| FR-030-AC-9 | `scope` holds the four parts of `clause-pack-scope/v1`: `schema`, `selection`, `omissions` and `comparison`. The status is `not_compared` with a reason until the clauses have been compared, then `compared_by_maintainer` with the edition, method, date, author and a count of clause and omitted ids. | Test |

## Dependencies

The pack supplies the original summaries, applicability predicates and report layout. Dossier and Quire own the evaluation and export mechanics. The manufacturer supplies the technical documentation, the declaration, the marking and the records of installed software and field interventions. A repository release record cannot substitute for them.
