---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: dossier
  version: "0.2.0-199-g6819a1d4"
produced_by:
  name: dossier
  version: "0.2.0-199-g6819a1d4"
  commit: "6819a1d461d99e5ae43a1393e09f8781088107fc"
engine:
  name: quoin
  version: "0.54.0"
---

# EU machinery cybersecurity submission

Manufacturer evidence for cybersecurity and safety software traceability under Annex III of Regulation (EU) 2023/1230.

## Scope and period

This scope is the client's own statement in `.ix/package-scope.yaml`. Dossier compares it with the asset records and the inputs of the run, and does not confirm it.

Entity: not stated

Sites: not stated

Equipment: not stated

Products: not stated

Period: not stated

### Left out

Not stated.

### Equipment and sites on record and not covered

None.

## What healthy does not show

Healthy describes evidence present in this project's current store. Removed suites and their violations may be absent. Verify the expected suite list, source project, revision and collection history independently. Review deletions and check coverage end times before relying on this result.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| corruption-protection | Protection against corruption | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.1.9 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps); DOS-REL incomplete (2 gaps) | installed-safety-software-identification: Accessible identification of installed software needed for safe operation, linked to the actual machinery configuration. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; machinery-intervention-records: Evidence collected on the machinery for interventions on the relevant hardware, installed software or configuration. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| control-system-safety | Control system resistance and safety limits | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(a),(d) | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps) | manufacturer-safety-function-limits: Manufacturer risk assessment defining the limits of the product's safety functions. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| post-market-upload-trace | Post-market safety software upload tracing | does not apply | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(f) | DOS-REL incomplete (2 gaps) | post-market-safety-software-log: Manufacturer evidence that tracing is enabled before the first upload and covers intervention data and uploaded safety software versions. Once uploads occur, include field logs and evidence of five-year retention from each upload. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |

### Clauses in these sections that are not binding

- Section post-market-upload-trace, does not bind: eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(f): post_market_safety_software_uploads is "no"

## Source-profile evaluation

- Evaluation file: sha256:20c5550aaaf88689eb34c349c3a2759d4e08c4cc0cdf337411d6017918edb7e0
- Source profile: eu-machinery-cybersecurity
- Compared with `.ix/source-profile.yaml`: every value of this file is in the evaluation
- The values that this file does not state were compared with the source profile.

### Scope inputs that decided on clauses

Each count is over every clause set of the evaluation.

| Input | Answer | Clauses not binding because of it |
|---|---|---|
| post_market_safety_software_uploads | no | 1 (eu/machinery-2023-1230@2026-07-27: 1) |

## Clauses not in this package

This page compares the sections with the clause packs below, not with the published sources. A clause that a pack leaves out is not checked here.

### Clause pack eu/machinery-2023-1230@2026-07-27

- Compared: 3 clauses of the evaluation; 2 binding, 1 not binding, 0 unresolved
- Result: 2 of the 2 binding clauses of this pack are in a section
- Installed pack: 3 clauses
- Scope: This pack does not say whether it holds every clause of its source.
- Verification status: the pack states none.

## Gaps

- `package_scope_not_stated` DOS-PKG entity: .ix/package-scope.yaml states no legal entity
- `package_scope_not_stated` DOS-PKG sites: .ix/package-scope.yaml states no site
- `package_scope_not_stated` DOS-PKG equipment or product: .ix/package-scope.yaml states no equipment and no product
- `package_scope_not_stated` DOS-PKG period: .ix/package-scope.yaml states no period of the evidence
- `package_scope_not_stated` DOS-PKG exclusions: .ix/package-scope.yaml states no list of what is left out
- `section_document_incomplete` control-system-safety: DOS-SEC carries 7 gap(s)
- `section_document_incomplete` control-system-safety: DOS-TM carries 1 gap(s)
- `section_document_incomplete` control-system-safety: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` control-system-safety: manufacturer-safety-function-limits is not confirmed: no client confirmation was recorded
- `section_document_incomplete` corruption-protection: DOS-REL carries 2 gap(s)
- `section_document_incomplete` corruption-protection: DOS-SEC carries 7 gap(s)
- `section_document_incomplete` corruption-protection: DOS-TM carries 1 gap(s)
- `section_document_incomplete` corruption-protection: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` corruption-protection: installed-safety-software-identification is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` corruption-protection: machinery-intervention-records is not confirmed: no client confirmation was recorded
