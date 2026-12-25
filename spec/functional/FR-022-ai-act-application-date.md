---
id: FR-022
title: "AI Act application dates recorded and shown"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-016"
    type: "depends_on"
---
# FR-022: AI Act application dates recorded and shown

## Description

An evaluation reports a clause as binding from the declared context only, also before the clause applies; no date changes an outcome. Each AI Act set SHALL therefore state the application dates of its clauses by scope, from Article 113 of the consolidated source version in [FR-016](./FR-016-ai-act-sets-declared.md), in the member `source.applicationDates`.

For the version `2026-07-27`, which includes the amendments of Regulation (EU) 2026/1744, the dates SHALL be:

| Date | Systems | Clauses | Source |
|---|---|---|---|
| 2027-12-02 | High-risk under Article 6(2) and Annex III | `art-9` to `art-20`, `art-26`; all of Annex IV | Article 113, third paragraph, point (c)(i) |
| 2028-08-02 | High-risk under Article 6(1) and Annex I, Section A | `art-9` to `art-20`, `art-26`; all of Annex IV | Article 113, third paragraph, point (c)(ii) |
| 2026-08-02 | All high-risk systems; the duties take effect only when a system is high-risk, from 2027-12-02 (Annex III) or 2028-08-02 (Annex I, Section A) | `art-43`, `art-47`, `art-72`, `art-73` | Article 113, second paragraph |

- Point (c) names Chapter III, Sections 1 to 3. `art-43` and `art-47` are in Section 5 and `art-72` and `art-73` in Chapter IX, so the general date applies to them. The classification rules of Article 6 themselves apply from the dates of point (c), so no system is high-risk and none of these four duties takes effect before them. The systems of the record, its member `provisions`, the README and `spec.md` SHALL say so.
- An Annex IV clause applies with Article 11, which requires the technical documentation.
- Each record SHALL name the clauses it covers. Each clause of a set SHALL have a date for Annex III systems and a date for Annex I systems.
- The set SHALL state, in `source.applicationExceptions`, the rules of Article 111(1) and (2) for systems already on the market, and the rule of Article 2(2) for products in Section B of Annex I. The clauses do not apply to a system that is high-risk through such a product, so the systems of the second date are those of Section A. The README SHALL say what each exception means, with machinery, which Regulation (EU) 2026/1744 moved into Section B, as the example.
- The `description` of the `eu-ai-act-annex-iv` submission profile, which the generated package prints, and the README section on the AI Act SHALL name the dates with their systems, and SHALL say that no date applies to a product in Section B of Annex I.
- The README section and the `description` SHALL say that the sets are a selection. The README SHALL name the duties of providers and deployers that they leave out, with the date from which each applies, and SHALL mark those that apply today: Articles 4, 4a, 5 and 50, and Articles 52(1) and 53 to 55 for general-purpose AI models. It SHALL also name the articles whose duties depend on a further event, such as a request of an authority.
- The dates are reference metadata. They SHALL NOT be a clause applicability dimension and SHALL NOT change an evaluation. A person decides which Annex and which date apply to a system.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-022-AC-1 | Both sets of the version `2026-07-27` record exactly the dates, systems, clauses and citations of the table above, and each clause has a date for Annex III and for Annex I systems. | Test |
| FR-022-AC-2 | A missing, changed or uncited date fails the test; no date is a clause applicability dimension or part of a clause expression. | Test |
| FR-022-AC-3 | The README section on the AI Act and the description of the submission profile name 2 December 2027 with Annex III and 2 August 2028 with Annex I, Section A, and say that the clauses do not apply to a product in Section B. The README also names 2 August 2026 with its four clauses and says what the exceptions mean, with machinery as the example and 2 August 2030 for systems for public authorities. It names an AI safety component in the supply of electricity as an example of Annex III, point 2. | Test |
| FR-022-AC-4 | Both sets state the exceptions of Article 111(1), Article 111(2) and Article 2(2) with their citations. | Test |
| FR-022-AC-5 | The record of the general date, the README and `spec.md` say that Articles 43, 47, 72 and 73 take effect only from 2 December 2027 (Annex III) or 2 August 2028 (Annex I, Section A), because Article 6 applies only from then. A record without this limit fails the test. | Test |
| FR-022-AC-6 | The README names each duty that the sets leave out with its date: Articles 4 and 5 from 2 February 2025, Articles 52(1) and 53 to 55 from 2 August 2025, Article 4a from 27 July 2026, Article 50 from 2 August 2026, and Articles 6(4), 8, 21 to 25, 27, 48, 49, 71 and 86 with the high-risk rules. It names Articles 41(5), 44(3), 46(2), 57 to 61, 74 to 77, 78(3), 79 to 83 and 91 to 93 as depending on a further event or on who the provider is, with their dates: 2 August 2026, for Article 78 2 August 2025, and the dates of the high-risk rules where they concern only high-risk systems. It says that Articles 41(5), 79 and 91 to 93 also bind without a high-risk system, and that a provider under the competence of the AI Office (Article 75(1)) reports serious incidents to the AI Office (Article 75(1a)). The description of the submission profile names Articles 4, 5 and 50. | Test |
| FR-022-AC-7 | The matrix of `dossier` of each AI Act set on 1 December 2027 and on 2 August 2028 has the same rows, reports the clauses of the declared context as applicable on both and holds no application date. The sets record the dates, and the README section says that `dossier profile evaluate` and the generated package show them, that they change no outcome and that the discharge matrix does not show them. | Test |

## Dependencies

The dates are source metadata from the EUR-Lex consolidated text in [FR-016](./FR-016-ai-act-sets-declared.md). A later amendment or consolidation requires a new version and reviewed metadata.
