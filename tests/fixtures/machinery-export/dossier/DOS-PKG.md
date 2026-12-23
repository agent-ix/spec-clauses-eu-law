---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: quoin
  version: "0.54.0"
---

# EU machinery cybersecurity submission

Manufacturer evidence for cybersecurity and safety software traceability under Annex III of Regulation (EU) 2023/1230.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| corruption-protection | Protection against corruption | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.1.9 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps); DOS-REL incomplete (2 gaps) | installed-safety-software-identification: Accessible identification of installed software needed for safe operation, linked to the actual machinery configuration. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; machinery-intervention-records: Evidence collected on the machinery for interventions on the relevant hardware, installed software or configuration. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| control-system-safety | Control system resistance and safety limits | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(a),(d) | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps) | manufacturer-safety-function-limits: Manufacturer risk assessment defining the limits of the product's safety functions. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| post-market-upload-trace | Post-market safety software upload tracing | does not apply | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(f) | DOS-REL incomplete (2 gaps) | post-market-safety-software-log: Manufacturer evidence that tracing is enabled before the first upload and covers intervention data and uploaded safety software versions. Once uploads occur, include field logs and evidence of five-year retention from each upload. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |

## Source-profile evaluation

- Evaluation file: sha256:c170fde25f1a40e4a61f1c59c7d25b7297dd27038dfee0ba79e5f7e27da1db5d
- Source profile: eu-machinery-cybersecurity
- Compared with `.ix/source-profile.yaml`: every value of this file is in the evaluation
- The values that this file does not state were compared with the source profile.

## Clauses not in this package

This page compares the sections with the clause packs below, not with the published sources. A clause that a pack leaves out is not checked here.

### Clause pack eu/machinery-2023-1230@2026-07-27

- Compared: 3 clauses of the evaluation; 2 binding, 1 not binding, 0 unresolved
- Result: 2 of the 2 binding clauses of this pack are in a section
- Installed pack: 3 clauses
- Scope: This pack does not say whether it holds every clause of its source.
- Verification status: the pack states none.

## Gaps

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
