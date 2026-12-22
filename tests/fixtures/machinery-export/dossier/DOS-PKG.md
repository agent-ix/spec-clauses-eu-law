---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: quoin
  version: "0.45.1"
---

# EU machinery cybersecurity submission

Manufacturer evidence for cybersecurity and safety software traceability under Annex III of Regulation (EU) 2023/1230.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| corruption-protection | Protection against corruption | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.1.9 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps); DOS-REL incomplete (2 gaps) | installed-safety-software-identification: Accessible identification of installed software needed for safe operation, linked to the actual machinery configuration.; machinery-intervention-records: Evidence collected on the machinery for interventions on the relevant hardware, installed software or configuration. |
| control-system-safety | Control system resistance and safety limits | applies | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(a),(d) | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (7 gaps); DOS-VR incomplete (1 gaps) | manufacturer-safety-function-limits: Manufacturer risk assessment defining the limits of the product's safety functions. |
| post-market-upload-trace | Post-market safety software upload tracing | does not apply | eu/machinery-2023-1230@2026-07-27 annex-iii-1.2.1(f) | DOS-REL incomplete (2 gaps) | post-market-safety-software-log: Manufacturer evidence that tracing is enabled before the first upload and covers intervention data and uploaded safety software versions. Once uploads occur, include field logs and evidence of five-year retention from each upload. |

## Clauses not in this package

None: every binding clause of the named clause sets is in a section.

## Gaps

- `section_document_incomplete` control-system-safety: DOS-SEC carries 7 gap(s)
- `section_document_incomplete` control-system-safety: DOS-TM carries 1 gap(s)
- `section_document_incomplete` control-system-safety: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` control-system-safety: manufacturer-safety-function-limits is provided by the client and is not checked here
- `section_document_incomplete` corruption-protection: DOS-REL carries 2 gap(s)
- `section_document_incomplete` corruption-protection: DOS-SEC carries 7 gap(s)
- `section_document_incomplete` corruption-protection: DOS-TM carries 1 gap(s)
- `section_document_incomplete` corruption-protection: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` corruption-protection: installed-safety-software-identification is provided by the client and is not checked here
- `client_item_unconfirmed` corruption-protection: machinery-intervention-records is provided by the client and is not checked here
