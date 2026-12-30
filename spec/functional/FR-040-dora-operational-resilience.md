---
id: FR-040
title: "DORA digital operational resilience clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-034"
    type: "depends_on"
---

# FR-040: DORA digital operational resilience clause set

## Description

The set `eu/dora-2022-2554@2022-12-27-data2` SHALL hold the duties that Chapters II to V of Regulation (EU) 2022/2554 (DORA) put on a financial entity, as original summaries with EU citations. It SHALL also hold Article 25(1), (2) and (5) of Delegated Regulation (EU) 2024/1774. [FR-034](./FR-034-reporting-deadlines.md) defines its reporting records.

A person selects the set for an entity that DORA binds. The set does not decide whether DORA binds an entity, whether a measure is proportionate, or whether evidence is sufficient.

## Behavior

### Coverage

| Part of DORA | Provisions with a clause |
|---|---|
| Governance and ICT risk management | Articles 5 to 9, 10(1) to (3), 11(1) to (8) and (10), 12(1) to (4), (6) and (7), 13 and 14 |
| Simplified ICT risk management | Article 16(1), points (a) to (h), and 16(2) |
| Incidents | Articles 17, 18(1) and (2), 19(1), (3) and (4) |
| Resilience testing | Articles 24, 25(1) and (3), 26(1) to (3) and (5) to (8), and 27 |
| ICT third-party risk | Articles 28(1) to (8), 29, 30(1) to (4), 31(12) and 42(3) |

- A clause SHALL be one numbered paragraph, or a point where the points need separate evidence or have a condition of their own. Each contract term of Article 30(2) and (3) SHALL be a clause, because a contract is checked term by term.
- Every provision of the Regulation without a clause SHALL be named in `scope.omissions` with the reason.
- The omission of a provision that binds only some entities, or of an act that adds binding detail, SHALL say so.
- `scope.comparison` SHALL say whether the finished clauses were compared with the text. Dossier refuses a `scope` without it.

### Scope dimensions

| Dimension | Values | Meaning |
|---|---|---|
| `dora_ict_risk_framework` | `full`, `simplified` | `simplified` for an entity that Article 16(1), first subparagraph, lists; `full` for any other |
| `dora_microenterprise` | `yes`, `no` | The definition in Article 3, point (60). It excludes a trading venue, a central counterparty, a trade repository and a central securities depository |
| `dora_tlpt_identified` | `yes`, `no` | `yes` when the competent authority has identified the entity for threat-led penetration testing under Article 26(8), third subparagraph |
| `dora_ict_third_party_services` | `critical_or_important`, `other`, `none` | `critical_or_important` when any contracted ICT service supports a critical or important function; `other` when ICT services are contracted and none does; `none` when no ICT service is contracted. Services from a provider in the same group count, because recital 31 puts them under the same rules |

- Articles 5 to 14 SHALL bind only under `full`, and Article 16 only under `simplified`, because Article 16(1) excludes Articles 5 to 15 for the entities it lists.
- A paragraph that binds only entities "other than microenterprises" SHALL depend on `dora_microenterprise`. Where one paragraph sets one duty for all entities and more for the others, the clause text SHALL say which part is which.
- Article 24 excludes microenterprises and not the entities of Article 16(1). Recital 43 describes relief for those entities as well, but a recital does not change the article. The testing clauses SHALL follow the article.
- Articles 17 to 19 SHALL have no condition.
- A clause whose context is missing SHALL be unresolved.

### Evidence

- Every expected output SHALL be a document or record that the customer owns. No command of the toolchain proves a duty of a financial entity.
- A clause that asks for a test, an assessment, an audit or a review SHALL expect a record of it. A policy or a procedure alone SHALL NOT answer it.

### Version

The version keeps the date of the source text and adds `data2` for the changed clause data. The key `eu/dora-2022-2554@2022-12-27` stays the released set of four incident clauses. The README SHALL say that facts under the old key do not count for the new one.

## Sources

- Regulation (EU) 2022/2554, Official Journal text of 27 December 2022, read on 27 December 2026 at the address in the comparison table of [FR-033](./FR-033-sets-agree-with-tables-and-source.md).
- Not read for this set: the delegated and implementing acts under DORA other than Article 25 of Delegated Regulation (EU) 2024/1774 and Articles 1 to 5 of Delegated Regulation (EU) 2025/301.
- Compared again on 29 December 2026 with the English texts; `scope.comparison` of the set says how.
- Not checked: whether a later act amends Regulation (EU) 2022/2554.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-040-AC-1 | Every article from 5 to 30, and every paragraph of those that have clauses, is held by a clause or named in `scope.omissions`, and no provision is both. A copy of the set without one clause fails. | Test |
| FR-040-AC-2 | With a full framework, no clause of Article 16 binds; with a simplified framework, no clause of Articles 5 to 14 and no clause of the Delegated Regulation binds, and Articles 17 to 19, 24 and 28 still do. | Test |
| FR-040-AC-3 | Without ICT services from third parties, no clause of Articles 28 to 31 and 42 binds, except the strategy of Article 28(2). With services that support no critical or important function, the clauses of Articles 28(8), 29 and 30(3) do not bind. | Test |
| FR-040-AC-4 | A clause with the subject `testing`, `audit`, `review`, `due-diligence`, `records` or `classification` expects at least one output that is not a procedure. | Test |
| FR-040-AC-5 | The README names the coverage, the inputs, what the set leaves out, and the change of the set key. | Test |
| FR-040-AC-6 | `scope` holds the four parts of `clause-pack-scope/v1`: `schema`, `selection`, `omissions` and `comparison`. The status is `not_compared` with a reason until the clauses have been compared, then `compared_by_maintainer` with the edition, method, date, author and a count of clause and omitted ids. | Test |

## Dependencies

Quire evaluates the conditions. The pack supplies the summaries, conditions and output names. The financial entity supplies the evidence and the decisions.
