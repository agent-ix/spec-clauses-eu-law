---
id: FR-030
title: "EU machinery cybersecurity clause set and submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-030: EU machinery cybersecurity clause set and submission profile

## Description

The module SHALL ship original summaries and EU citations for the cybersecurity and software traceability portions of Annex III sections 1.1.9 and 1.2.1 of Regulation (EU) 2023/1230, consolidated to 27 July 2026. The citation SHALL identify the general application date of 20 January 2027 in corrected Article 54.

The date is reference information and SHALL NOT change an evaluation. The README section on this profile SHALL say that the selected provisions apply from that date and that an evaluation and the matrix do not show it.

When a manufacturer declares whether these Annex III requirements apply to the product and placing on the market or putting into service, the clause set SHALL use that declaration. The selected control system provisions SHALL also use the declared safety control system scope. The selected post-market tracing provision SHALL also use the declared scope of post-market safety software uploads. Without enough context to decide a clause, the clause set SHALL report unresolved applicability.

The `eu-machinery-cybersecurity` submission profile SHALL select the threat model, security controls and verification report for the applicable cybersecurity sections. It SHALL map release snapshots and verified signed releases through the release record document. It SHALL identify installed software and intervention records the manufacturer supplies. When post-market safety software uploads are in scope, the profile SHALL request evidence before the first upload that tracing is enabled for intervention data and uploaded safety software versions. After an upload, the profile SHALL also request the actual trace and evidence of five-year retention from the date of that upload. A signed release is one form of evidence for an identified version. The profile SHALL leave adequacy and legal conformity decisions to the manufacturer.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-030-AC-1 | The installed source profile selects the Machinery Regulation set. In-scope declarations bind sections 1.1.9 and 1.2.1(a),(d) with a safety control system. Section 1.2.1(f) binds when post-market safety software uploads are in scope. With that dimension absent its result is unresolved. With a negative declaration it does not bind, and an out-of-scope product binds none of the rows. | Test |
| FR-030-AC-2 | The staged npm archive contains the clause set, source profile and submission profile. Shared output definitions match the EU pack catalog. | Test |
| FR-030-AC-3 | The submission package from a declared fixture includes the threat model, security controls, verification report and release record. The release record reports missing snapshot and signature verification evidence in the deliberately incomplete fixture. Section 1.2.1(f) alone requests evidence of enabled tracing before the first upload and logs with five-year retention evidence after upload. Neither is a client evidence gap when uploads are out of scope. | Test |
| FR-030-AC-4 | The committed incomplete package exports to a fresh DOCX and exits 1. The exported package shows applicable and non-applicable section rows, a named manufacturer evidence gap, and the release record's missing snapshot and signed release verification gaps. | Test |
| FR-030-AC-5 | The package consumer's matrix on 19 January 2027 and on 20 January 2027 has the same rows, reports the declared clauses as applicable on both and holds no application date. The clause set identifier and the README section state the date, and the README says that an evaluation does not show it. | Test |

## Dependencies

The pack supplies the original summaries, applicability predicates and report layout. Quoin and Quire own the evaluation and export mechanics. Installed software and field records belong to the manufacturer. A repository release record cannot substitute for them.
