# EU Law Compliance Pack

A clause-set module for [Quoin](https://github.com/agent-ix/quoin) and Quire
for teams building medical-device, health or pharma software and critical
electricity infrastructure or machinery for the EU. It
helps you record, clause by clause, the evidence you hold against EU law
obligations, and render the result as a requirements mapping matrix (RMM).

The pack records evidence. It does not decide whether you comply. See
[What the tool does not do](#what-the-tool-does-not-do).

## What is in the pack

Thirteen clause sets. Every clause is a short summary in our own words with a
citation to the public source, following each set's rights metadata (source,
licence, attribution). No set reproduces paywalled standard text. Read each
clause as a pointer to the source, not a replacement for it. See
[CONTENT_RIGHTS.md](CONTENT_RIGHTS.md).

| Clause set | Source |
| --- | --- |
| `eu/mdr-2017-745` | MDR, Regulation (EU) 2017/745, Annexes I and II (software-related requirements) |
| `eu-mdcg/mdcg-2019-16` | MDCG 2019-16 rev. 1, cybersecurity guidance for medical devices |
| `eu/gdpr-2016-679` | GDPR, Regulation (EU) 2016/679: Articles 25, 30, 32 and 35 |
| `eu/ai-act-2024-1689` | AI Act, Regulation (EU) 2024/1689: Articles 9 to 20, 26, 43, 47, 72 and 73 |
| `eu/ai-act-2024-1689-annex-iv` | AI Act Annex IV, technical documentation elements |
| `eu/eu-gmp-annex-11` | EudraLex Volume 4, Annex 11, computerised systems |
| `eu/electricity-cybersecurity-2024-1366` | Commission Delegated Regulation (EU) 2024/1366, selected paragraphs of Articles 26, 27, 28, 32, 33, 35 and 38; consolidated 2025-09-14 with the corrigendum of 2026-05-19 |
| `eu/machinery-2023-1230` | Machinery Regulation (EU) 2023/1230, consolidated 2026-07-27: duties of the manufacturer, control systems and software, technical documentation and conformity; see [what it leaves out](#machinery-cybersecurity-submission) |
| `unece/vehicle-cybersecurity-r155` | UN Regulation No. 155, the duties of a vehicle manufacturer in section 7 and paragraph 3.3: management system, vehicle type and reporting |
| `unece/vehicle-software-updates-r156` | UN Regulation No. 156, 01 series, the duties of a vehicle manufacturer in section 7 and paragraph 3.7: update processes, records, security and over-the-air updates |
| `eu/dora-2022-2554` | DORA, Regulation (EU) 2022/2554: duties of financial entities in Articles 5 to 14, 16 to 19 and 24 to 30, with the time limits of Delegated Regulation (EU) 2025/301; see [what it leaves out](#dora-digital-operational-resilience) |
| `eu/mdr-2017-745-vigilance` | MDR, Regulation (EU) 2017/745: vigilance reports of the manufacturer in Articles 87 and 89 |
| `unece/vehicle-cybersecurity-r155-notices` | UN Regulation No. 155, paragraphs 6.9, 6.10 and 8.1, notices to the approval authority |

Each clause carries an identifier, a force (mandatory or recommended), an
applicability rule over context you declare, and the named outputs that would
back it. The pack maps no clause to another law or framework.

## Verification status

The entries below have not been independently checked against their cited
sources. Status: `not independently verified; authored and reviewed by AI agents`.
The status date is 2026-12-22, unless a row gives another.

### Clause sets

| Clause set | Source edition and date | Status | Date |
| --- | --- | --- | --- |
| `eu/mdr-2017-745@2026-07-19` | Regulation (EU) 2017/745, Annexes I and II; source version dated 2026-07-19 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-mdcg/mdcg-2019-16@rev1` | MDCG 2019-16, December 2019; July 2020, Rev. 1 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/gdpr-2016-679@2016-05-04` | Regulation (EU) 2016/679; source version dated 2016-05-04 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/ai-act-2024-1689@2026-07-27` | Regulation (EU) 2024/1689; source version dated 2026-07-27 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/ai-act-2024-1689-annex-iv@2026-07-27` | Regulation (EU) 2024/1689, Annex IV; source version dated 2026-07-27 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/eu-gmp-annex-11@2011-01` | EudraLex Volume 4, Annex 11, January 2011 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/electricity-cybersecurity-2024-1366@2026-05-19` | Commission Delegated Regulation (EU) 2024/1366, consolidated to 14 September 2025, with the corrigendum of 19 May 2026; Commission Delegated Regulation (EU) 2025/1759 corrects specified language versions, not the English one | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu/machinery-2023-1230@2026-07-27-data2` | Regulation (EU) 2023/1230, consolidated to 27 July 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `unece/vehicle-cybersecurity-r155@2025-01-10-data2` | UN Regulation No. 155 [2025/5], Supplement 3 to the original version, in force 10 January 2025 | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `unece/vehicle-software-updates-r156@2026-06-04-data2` | UN Regulation No. 156 as amended by the 01 series, effective 4 June 2026; ECE/TRANS/WP.29/2025/142 as amended by paragraph 78(c) of ECE/TRANS/WP.29/1188 | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `eu/dora-2022-2554@2022-12-27-data2` | Regulation (EU) 2022/2554, Article 25 of Delegated Regulation (EU) 2024/1774 and Delegated Regulation (EU) 2025/301, Official Journal texts | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `eu/mdr-2017-745-vigilance@2026-07-19` | Regulation (EU) 2017/745, Articles 87 and 89; source version dated 2026-07-19 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `unece/vehicle-cybersecurity-r155-notices@2025-01-10` | UN Regulation No. 155 [2025/5], Supplement 3 to the original version, in force 10 January 2025 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |

**Not checked in `unece/vehicle-software-updates-r156@2026-06-04-data2`:** the
clauses added in this version were not compared with the document of the 01
series, ECE/TRANS/WP.29/2025/142, which could not be opened. They were read in
the base text of UN Regulation No. 156. For section 7, the numbers
(7.1.1.4 to 7.1.1.13, 7.1.5.1 and 7.1.5.2 are new in the 01 series) and the
quoted words were then found in the test forms TRIAS 99-R156-02 and 17(2)-R156-02 of Japan's
approval authority, which hold the text of the 01 series. Those forms do not
hold paragraph 3.7. The clauses 7.1.1.3, 7.1.2.2, 7.1.2.3, 7.1.2.5, 7.1.4 and
7.2.1.2 are those of the earlier version.

### Source profiles

| Profile | Source edition and date | Status | Date |
| --- | --- | --- | --- |
| `eu-ai-act-annex-iv` | Regulation (EU) 2024/1689, Annex IV; source version dated 2026-07-27 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-electricity-cybersecurity` | Commission Delegated Regulation (EU) 2024/1366, consolidated to 14 September 2025, with the corrigendum of 19 May 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-gdpr-records-and-dpia` | Regulation (EU) 2016/679; source version dated 2016-05-04 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-machinery-cybersecurity` | Regulation (EU) 2023/1230, consolidated to 27 July 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `eu-mdr-software` | Regulation (EU) 2017/745, Annexes I and II; source version dated 2026-07-19; MDCG 2019-16, December 2019; July 2020, Rev. 1 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `unece-vehicle-cybersecurity-updates` | UN Regulation No. 155 [2025/5], Supplement 3, in force 10 January 2025; UN Regulation No. 156, 01 series effective 4 June 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |

### Submission profiles

| Profile | Source edition and date | Status | Date |
| --- | --- | --- | --- |
| `eu-ai-act-annex-iv` | Regulation (EU) 2024/1689, Annex IV; source version dated 2026-07-27 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-electricity-cybersecurity` | Commission Delegated Regulation (EU) 2024/1366, consolidated to 14 September 2025, with the corrigendum of 19 May 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-gdpr-records-and-dpia` | Regulation (EU) 2016/679; source version dated 2016-05-04 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-machinery-cybersecurity` | Regulation (EU) 2023/1230, consolidated to 27 July 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-27 |
| `eu-mdr-annex-ii-iii` | MDR Regulation (EU) 2017/745, Annexes II and III; source version dated 2026-07-19; MDCG 2019-16, December 2019; July 2020, Rev. 1 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `eu-mdr-software` | Regulation (EU) 2017/745, Annexes I and II; source version dated 2026-07-19; MDCG 2019-16, December 2019; July 2020, Rev. 1 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| `unece-vehicle-cybersecurity-updates` | UN Regulation No. 155 [2025/5], Supplement 3, in force 10 January 2025; UN Regulation No. 156, 01 series effective 4 June 2026 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |

## Before you install or update

This version of the pack needs a program that applies this rule when it
evaluates the clause matrix: a clause is met only when every expected output has
its own evidence.

- **Quoin 0.46.0 and earlier do not apply it.** Their `quoin discharge`, and the
  matrix in the submission packages they generate, show a clause as "Compliant"
  when one record fits one of its outputs.
- **Quoin 0.47.0 and later do not evaluate the matrix.** The program that took
  this over applies the rule from release 0.3.0 onward.

With an older version, one customer document can show these clauses as
"Compliant" although evidence is missing:

- 12 clauses that must stay open, because another of their outputs accepts
  no evidence yet, for example `art-16` of the AI Act;
- 38 clauses that need more than that one record, such as a second customer
  document or a typed record of your repository, for example `art-38(3)` of the
  electricity cybersecurity set.

An older version also shows 41 clauses as "Compliant" on a test run alone. That
has nothing to do with the customer documents, and earlier versions of the pack
have such clauses too.

Do not update the pack before you use a release with the rule. The git command
below installs the current default branch. To stay on the last release, name its
tag:

```sh
quoin module install github:agent-ix/spec-clauses-eu-law//spec_clauses_eu_law@v0.2.0
```

### The MDR software profile

`eu-mdr-software` now names the generated cybersecurity risk assessment
(`DOS-CRA`), which a `dossier` program built after 0.2.0 renders from your
security `risk` and `control` records. Dossier 0.2.0 and earlier and Quoin
refuse the profile. If you supplied one of these client items, change it:

| Section | Item you supplied | Now |
| --- | --- | --- |
| `risk-management` | `software-environment-security-risk-assessment` | The assessment, from your records; supply `software-environment-security-risks` |
| `software-lifecycle-and-verification` | `software-security-risk-assessment` | The assessment, from your records; no client item |
| `cybersecurity-risk-management` | `cybersecurity-risk-assessment` | The assessment, from your records; supply `security-risk-scoring-and-transfer` |
| `cybersecurity-verification-and-maintenance` | `cybersecurity-lifecycle-risk-assessment` | The assessment, from your records; supply `post-market-security-review-findings`, the findings of lifecycle maintenance and post-market review |

Write your risks and controls as records, with the residual risk and the
decision rationale in each risk. A file that you attached to a removed item no
longer counts; attach the part that is still asked for to the new item.

## Install

From npm, once the package is published:

```sh
quoin module install package:@agent-ix/spec-clauses-eu-law
```

From git, which works today:

```sh
quoin module ensure-defaults
quoin module install github:agent-ix/spec-clauses-eu-law//spec_clauses_eu_law
```

The electricity submission under [Use it](#use-it) also needs two modules that
`ensure-defaults` does not install:

```sh
quoin module install package:@agent-ix/spec-objects-enterprise@0.11.0
quoin module install github:agent-ix/spec-objects-governance//spec_objects_governance@v0.4.0
```

`spec-objects-governance` 0.4.0 is not on npm, and its repository is private, so
only readers with access to it can run the second command.

Check it with `quoin module list`. The default modules provide the record
types behind commands such as `dossier risk-summary`.

Several commands in the tables below are `engineering-assurance` commands.
That CLI is a native binary and is not part of the npm toolchain.
On Linux x86-64, download the latest release binary and put it on your `PATH`:

```sh
curl -fsSL -o engineering-assurance \
  https://github.com/agent-ix/engineering-assurance/releases/latest/download/engineering-assurance
chmod +x engineering-assurance
```

Move `engineering-assurance` into a directory on your `PATH`.

On other platforms, build it with Cargo:

```sh
cargo install --git https://github.com/agent-ix/engineering-assurance \
  --locked --features full --bin engineering-assurance
```

## Use it

Use Dossier `0.5.0`, Quoin 0.54.1 and Quire CLI 0.62.1 for these commands.
The first commands need the modules of [Install](#install), Pandoc and Git.

The package also ships the `eu-electricity-cybersecurity` submission profile.
Install the module and select its electricity clause set in the project's
`.ix/source-profile.yaml`, including the entity's classifications. The package
ships the selected source profile at
`profiles/eu-electricity-cybersecurity.yaml`. From the consumer repository,
write this selection file (replace the sample context values with the entity's
classifications):

```sh
mkdir -p .ix
cat > .ix/source-profile.yaml <<'YAML'
profile: eu-electricity-cybersecurity
context:
  entity_impact: critical
  supplier_supports_perimeter: no
  critical_impact_processes: no
  provider_serves_critical_impact_process: no
  procurement_scope: other
YAML

IX_ROOT="${IX_HOME:-$HOME/.ix}"
MODULE="$IX_ROOT/filament/modules/spec_clauses_eu_law"
PROCESS_MODULE="$IX_ROOT/filament/modules/spec-artifacts-process"
ISO_MODULE="$IX_ROOT/filament/modules/spec-artifacts-iso"
ARCHITECTURE_MODULE="$IX_ROOT/filament/modules/spec-objects-architecture"
BUSINESS_MODULE="$IX_ROOT/filament/modules/spec-objects-business"
SAFETY_MODULE="$IX_ROOT/filament/modules/spec-objects-safety"
SECURITY_MODULE="$IX_ROOT/filament/modules/spec-objects-security"
ENTERPRISE_MODULE="$IX_ROOT/filament/modules/spec-objects-enterprise"
GOVERNANCE_MODULE="$IX_ROOT/filament/modules/spec-objects-governance"
OPERATIONAL_MODULE="$IX_ROOT/filament/modules/spec-objects-operational"
EXPORT_MODULES=(--module "$MODULE" --module "$PROCESS_MODULE" --module "$ISO_MODULE"
  --module "$ARCHITECTURE_MODULE" --module "$BUSINESS_MODULE"
  --module "$SAFETY_MODULE" --module "$SECURITY_MODULE"
  --module "$ENTERPRISE_MODULE" --module "$GOVERNANCE_MODULE"
  --module "$OPERATIONAL_MODULE")
SCOPE="$PWD"
mkdir -p "$SCOPE/spec"
git add .ix
git commit -qm "Select the electricity profile"
dossier profile evaluate --out-dir electricity-bindings > electricity-applicability.json
LOG_DIR="$(mktemp -d)"
generate_status=0
dossier generate --version 1.0 --as-of 2026-12-21T00:00:00Z --scope "$SCOPE" \
  "${EXPORT_MODULES[@]}" \
  --submission eu-electricity-cybersecurity \
  --applicability electricity-applicability.json \
  --clause-binding electricity-bindings/01-electricity-cybersecurity-2024-1366.json \
  --out "$SCOPE/dossier" > "$LOG_DIR/electricity-generate.log" 2>&1 || generate_status=$?
cat "$LOG_DIR/electricity-generate.log"
grep -q '^wrote DOS-PKG ' "$LOG_DIR/electricity-generate.log" || exit 4
grep -q '^wrote DOS-RMM ' "$LOG_DIR/electricity-generate.log" || exit 4
test -s "$SCOPE/dossier/DOS-PKG.md" || exit 4
test -s "$SCOPE/dossier/DOS-RMM.md" || exit 4
test "$generate_status" -eq 1 || exit 4
```

`quoin module install` stores modules in the managed `${IX_HOME:-$HOME/.ix}/filament/modules`
tree; `MODULE` and `PROCESS_MODULE` point at the pack and process modules there.
The per-set report is produced by `dossier profile evaluate --out-dir` and supplies
the clause mappings used by DOS-RMM; `--applicability` supplies the separate
source-profile evaluation used by DOS-PKG. The process module supplies the
matrix/traceability model used by the selected verification-report document.
The example scope contains an empty `spec/` root; in a consuming project,
keep `SCOPE` set to its root to include its records and requirements. Before
exporting, commit the generated dossier documents and the applicability and
binding files they were generated from. The export refuses a repository with
files that differ from `HEAD`, so keep logs and the DOCX outside it. The resulting DOS-PKG
reports section applicability and client-evidence gaps. Applicable control
sections select the registered DOS-SEC (`security-controls`) and DOS-RMM
documents. DOS-SEC renders available security records and reports missing
controls, roles, permissions, audit events and flows, plus binding clauses
without control mappings, as gaps; DOS-RMM receives the per-set binding
report. The profile separately lists client-supplied component-inventory/SBOM
and vulnerability evidence.
It does not decide legal applicability or control adequacy, make approval
decisions or submit materials to an authority.

The documents name Dossier as their producer, and clauses of this pack name
evidence kinds that the process and operational modules declare.
`spec-artifacts-process` 0.45.0 and earlier refuse that name, so an export fails
with them. Install version 0.46.0:

```sh
quoin module install github:agent-ix/spec-artifacts-process//spec_artifacts_process@14625b5ef02e74c12af17a6f28e6c718feaae700
```

The export to DOCX needs an `engineering-assurance` that can contain the
document converter. On macOS arm64, 0.22.0 does and 0.14.1 does not. The export
uses each schema and registry root:

```sh
git add dossier electricity-applicability.json electricity-bindings
git commit -qm "Add the electricity dossier"
OUTPUT_DIR="$(mktemp -d)"
DOCX="$OUTPUT_DIR/electricity-dossier.docx"
export_status=0
dossier export --scope "$SCOPE" --out "$SCOPE/dossier" \
  "${EXPORT_MODULES[@]}" \
  --submission eu-electricity-cybersecurity --version 1.0 \
  --as-of 2026-12-21T00:00:00Z \
  --applicability electricity-applicability.json \
  --clause-binding electricity-bindings/01-electricity-cybersecurity-2024-1366.json \
  --to docx --output "$DOCX" > "$LOG_DIR/electricity-export.log" 2>&1 || export_status=$?
cat "$LOG_DIR/electricity-export.log"
test -s "$DOCX" || exit 4
test "$export_status" -eq 1 || exit 4
```

The example checks that generation wrote DOS-PKG and DOS-RMM and that export
wrote the DOCX before accepting exit 1 as the expected profile gap result.
Exit codes 2, 3 and 4 indicate command, source or export failure.

### Machinery cybersecurity submission

Use `eu-machinery-cybersecurity` for the duties of the manufacturer, the
requirements on safety control systems and software, the technical documentation
and the conformity steps in the [27 July 2026 consolidation of Regulation (EU) 2023/1230](https://eur-lex.europa.eu/eli/reg/2023/1230/2026-07-27/eng).
The [Article 54 corrigendum](https://eur-lex.europa.eu/eli/reg/2023/1230/corrigendum/2023-07-04/oj/eng)
sets the general application date at 20 January 2027. The manufacturer
determines product scope and any transitional treatment under Article 52.

**An evaluation and the matrix do not show this date.** The provisions
apply from 20 January 2027, but they are reported as binding from the context
that you declare, also before that day. The date is not independently verified.

Save a declaration in `.ix/source-profile.yaml` at the consumer repository
root. Set each value from the manufacturer assessment. Omit an unknown
value to preserve unresolved applicability.

```sh
cat > .ix/source-profile.yaml <<'YAML'
profile: eu-machinery-cybersecurity
context:
  machinery_annex_iii_applies: yes
  safety_control_system: yes
  post_market_safety_software_uploads: no
  machinery_conformity_route: not_listed
  machinery_self_evolving_behaviour: no
  machinery_sensor_remote_or_autonomous: no
  machinery_mobility: not_mobile
YAML
```

In this example the manufacturer duties and Annex III apply, and the product has
a safety control system. Annex I does not list its category, so internal
production control is the assessment procedure. Declare `annex_i_part_a` or
`annex_i_part_b` if Annex I lists it. `machinery_mobility` is `autonomous`,
`other_mobile` or `not_mobile`. Post-market uploads of safety software are outside
the declared scope. Declare `post_market_safety_software_uploads: yes` if the product
has in-scope post-market uploads, even if none has occurred yet.

Use the same `EXPORT_MODULES` paths and process module as the
electricity example. Set the report version and date appropriate for the
release. Run `dossier profile evaluate` from the consumer repository root.

```sh
dossier profile evaluate --out-dir machinery-bindings > machinery-applicability.json
MACHINERY_ARGS=(--scope "$PWD" --out "$PWD/dossier"
  "${EXPORT_MODULES[@]}" --submission eu-machinery-cybersecurity
  --version 1.0 --as-of 2027-01-20T00:00:00Z
  --applicability machinery-applicability.json
  --clause-binding machinery-bindings/01-machinery-2023-1230.json)
dossier generate "${MACHINERY_ARGS[@]}" || test $? -eq 1
```

To include release evidence, append `--snapshot PATH` for the committed release
snapshot and `--release-verify PATH` for the Engineering Assurance release
verification result to `MACHINERY_ARGS` before both generation and export. DOS-REL
reports gaps for missing inputs. Review the generated DOS-PKG, DOS-TM, DOS-SEC,
DOS-VR and DOS-REL. Commit the generated documents, the declaration, and the
applicability and binding files before exporting.

```sh
git add .ix dossier machinery-applicability.json machinery-bindings
git commit -qm "Add the machinery dossier"
OUTPUT_DIR="$(mktemp -d)"
DOCX="$OUTPUT_DIR/machinery-cybersecurity.docx"
status=0
dossier export "${MACHINERY_ARGS[@]}" --to docx --output "$DOCX" || status=$?
test -s "$DOCX" || exit 4
test "$status" -le 1 || exit "$status"
```

Exit 1 with a fresh DOCX means the package has evidence gaps. The manufacturer
supplies the technical documentation, the instructions, the declaration, the
marking, the record of the conformity assessment, identification of installed
safety software, intervention records and, when post-market uploads are in scope, evidence that tracing is enabled for
intervention data and uploaded safety software versions before the first upload.
After an upload, include the field logs and evidence of five-year retention
from that upload.
A release record can support version identification. The manufacturer decides
whether the collected evidence demonstrates conformity.

Not covered:

- **The other hazards of Annex III**: mechanical, electrical, thermal, noise and
  lifting hazards, operating positions, warnings and the contents of the
  instructions. They bind when the hazard exists, so you need them in addition.
  A package with no open item does not show that the machine is safe.
- **The steps of modules B, C, G and H.** The set says when you need a notified
  body, not what the body examines.
- **Partly completed machinery**, authorised representatives, importers and
  distributors.
- **Requirements for high-risk AI systems** that the Commission is to add to
  Annex III.

`scope.omissions` in the clause file lists each part that is left out.

### Evaluate other clauses

1. Declare your context, for example `gdpr_role=controller`. Applicability is
   computed from context you supply. The pack never guesses it, and a clause
   whose context is missing shows as undetermined.
2. Evaluate a clause set to get a binding report with
   `quire clauses evaluate --module <installed module path> --authority <a> --set <s> --version <v> --json --context key=value`.
3. Record your discharge facts with `dossier evidence record-discharge`. A fact is
   either direct (evidence references plus an attestation) or a disposition.
   An evidence reference is an `evidence://` reference to a record in the
   repository's evidence store, such as one made by
   `quoin evidence record-customer-artifact`. Where several expected outputs take
   the same kind of record, `evidenceFor` names the output of each reference.
   A disposition has a `decision` (`delegated`, `accepted_risk` or
   `temporary_exception`), an `owner`, a `rationale` and an `approvalRef`.
   Every fact, direct or disposition, needs an `attestation` object
   (`attestedBy`, `authority`, `attestedAt`, `expiresAt`). A
   `temporary_exception` also needs `decisionExpiresAt`, no later than the
   attestation's `expiresAt`. A clause with an approval role also needs a
   verified approval: an `approvalRef` that names a signed tag, checked by
   passing `--engineering-assurance` and `--allowed-signers`.
4. Render the matrix for every set with
   `dossier discharge --rmm --pack spec_clauses_eu_law --as-of <time>`.
5. For GDPR Article 30, `dossier generate --doc records-of-processing`
   builds the record of processing activities from your declared data flows
   and lists the gaps it finds.

### Example

This is a real run in an empty git repository with a throwaway home
directory. It is a GDPR controller with high-risk processing. It records three
customer documents, one direct fact for `art-32(4)` that cites them and one
accepted-risk disposition for `art-32(2)`, and leaves the rest open.
`art-35(1)` stays open here because it needs a verified approval.

```sh
M=$HOME/.ix/filament/modules/spec_clauses_eu_law   # installed module path

quire clauses evaluate --module $M --authority eu --set gdpr-2016-679 \
  --version 2016-05-04 --json \
  --context gdpr_role=controller --context high_risk_processing=yes \
  --context article_30_records_applicability=applies > binding.json

for id in access-list data-handling training-log; do
  quoin evidence record-customer-artifact --artifact - <<JSON
{"artifactId": "$id", "title": "$id", "location": "urn:example:gdpr-demo:$id",
 "suppliedBy": "qa@example.com", "suppliedAt": "2026-11-20T00:00:00Z"}
JSON
done

cat > facts.json <<'JSON'
[{"kind": "direct", "clauseId": "art-32(4)",
  "evidenceRefs": ["evidence://customer-artifacts/access-list",
                   "evidence://customer-artifacts/data-handling",
                   "evidence://customer-artifacts/training-log"],
  "evidenceFor": {
    "processing-access-control": ["evidence://customer-artifacts/access-list"],
    "written-procedure": ["evidence://customer-artifacts/data-handling"],
    "training-record": ["evidence://customer-artifacts/training-log"]},
  "attestation": {"attestedBy": "qa@example.com", "authority": "quality-lead",
                  "attestedAt": "2026-11-23T00:00:00Z",
                  "expiresAt": "2027-11-23T00:00:00Z"}},
 {"kind": "disposition", "clauseId": "art-32(2)", "decision": "accepted_risk",
  "owner": "privacy-officer@example.com",
  "rationale": "The privacy officer reviewed the risk records and accepted the residual risk.",
  "approvalRef": "risk-acceptance-2026-11",
  "attestation": {"attestedBy": "privacy-officer@example.com", "authority": "dpo",
                  "attestedAt": "2026-11-23T00:00:00Z",
                  "expiresAt": "2027-11-23T00:00:00Z"}}]
JSON

dossier evidence record-discharge --binding binding.json --facts facts.json

dossier discharge --rmm --pack spec_clauses_eu_law --repo . \
  --as-of 2026-11-23T00:00:00Z \
  --context gdpr_role=controller --context high_risk_processing=yes \
  --context article_30_records_applicability=applies \
  --context mobile_platform=no --context ai_high_risk=no \
  --context gmp_regulated_use=no
```

Trimmed output (the other sets' matrices and most GDPR rows are left out; the
rest is verbatim):

```text
# Requirements mapping matrix: eu/gdpr-2016-679@2016-05-04

| Req# | Applicability | Compliance | Evidence | Tailoring Description | Tailoring Rationale | Owner |
| --- | --- | --- | --- | --- | --- | --- |
| art-30(1)(a) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| art-30(2)(a) | Not applicable | Not applicable | - | Not applicable per binding derivation | gdpr_role is "controller" | - |
| art-32(2) | Applicable | Tailored | - | accepted_risk (approval risk-acceptance-2026-11) | The privacy officer reviewed the risk records and accepted the residual risk. | - |
| art-32(4) | Applicable | Attested, not judged | evidence://customer-artifacts/access-list, evidence://customer-artifacts/data-handling, evidence://customer-artifacts/training-log (not judged: evidence://customer-artifacts/access-list: the record exists, and its content is not judged; not judged: evidence://customer-artifacts/data-handling: the record exists, and its content is not judged; not judged: evidence://customer-artifacts/training-log: the record exists, and its content is not judged) | - | - | - |
| art-35(1) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| art-35(11) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
```

"Attested, not judged" means a person attested the fact and the cited records
exist. Their content was not read, so it is not "Compliant".

## What each clause set needs

"Tool produces" lists outputs whose catalog entry names a Quoin, Quire or
engineering-assurance command or capability. "You supply" lists everything
else: records you author, documents, procedures and settings. The tool never
fills these in.

Records you author in the shipped record types (requirements, architecture,
security risk, hazard, data-flow and baseline records) are yours. They are
checked against their schema with `quire validate`, which does not judge their
content. Data flows are also read by `dossier generate`, and a Baseline
document by `engineering-assurance release-verify`. "Nothing" under "Tool
produces" means no command writes a report for that clause. It does not mean
nothing checks your records.

Customer-owned clauses need your own procedures, whatever the tool reports.
Clause groups that share the same columns are merged into one row. In the
GDPR table, art-30 rows also depend on `article_30_records_applicability`.
Annex IV points each have their own applicability setting.

### MDR (Regulation 2017/745)

**An evaluation does not show the transition of Article 120.** It prints
`binding` from the context that you declare, also for a device that does not yet
have to meet the clauses. Read the transition here (Article 120 of the
consolidated text of 19 July 2026).

A device with a certificate of Directive 90/385/EEC or 93/42/EEC that Article
120(2) keeps valid may stay under that Directive, and may be placed on the market
or put into service:

- until **31 December 2027**: class III devices, and class IIb implantable
  devices except sutures, staples, dental fillings, dental braces, tooth crowns,
  screws, wedges, plates, wires, pins, clips and connectors;
- until **31 December 2028**: the other class IIb devices, class IIa devices,
  and class I devices placed on the market sterile or with a measuring function.

Until **31 December 2028** this also holds for a device that needed no notified
body under Directive 93/42/EEC, needs one under the MDR, and had its declaration
of conformity drawn up before 26 May 2021.

Such a device does not yet have to meet the clauses of `eu/mdr-2017-745` (Annex I
and Annex II), if all of this holds (Article 120(3c)):

- it still complies with the Directive;
- it has no significant change in design or intended purpose;
- it presents no unacceptable risk to patients, users, other persons or public
  health;
- a quality management system under Article 10(9) was in place by 26 May 2024;
- a formal application to a notified body was lodged by 26 May 2024, and a
  written agreement with it was signed by 26 September 2024, for the device or
  the device that replaces it.

A certificate counts if it was issued from 25 May 2017, was valid on 26 May 2021
and has not been withdrawn. If it expired before 20 March 2023, it counts only if
a written agreement with a notified body was signed before it expired, or a
competent authority granted a derogation (Article 59(1)) or required the
assessment (Article 97(1)).

**These MDR duties apply to such a device anyway**: post-market surveillance,
market surveillance, vigilance, and registration of economic operators and of
devices (Article 120(3d)), and Article 10a on interruption of supply (Article
120(13)). The set `eu/mdr-2017-745-vigilance` holds the vigilance reports.
Devices that were lawfully placed on the market under these rules may continue to
be made available or put into service (Article 120(4)). The route for class III
custom-made implantable devices without a certificate (Article 120(3f)) ended on
26 May 2026.

The set holds these records under `source.applicationExceptions`. You decide
whether your device meets them.

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| I-1 to I-5, I-8 | `dossier risk-summary` | hazard and failure-mode records | None |
| I-14.2(d) | Nothing | threat, risk and control records; IT requirements statement | None |
| I-17.1 | `quoin matrix`, `quoin evidence record` | requirements records; architecture records; tests tagged to requirements | None |
| I-17.2 | `quoin matrix`, `quoin evidence record` | requirements records; architecture records; threat, risk and control records; tests tagged to requirements | None |
| I-17.3 | `quoin matrix`, `quoin evidence record` | requirements records; architecture records; tests tagged to requirements | Applies when mobile_platform=yes |
| I-17.4 | Nothing | threat, risk and control records; IT requirements statement | None |
| I-18.8 | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | None |
| I-23.4(ab) | Nothing | IT requirements statement | None |
| II-1.1 | Nothing | requirements records; architecture records | None |
| II-4 | `quoin matrix`, `quoin evidence record` | requirements records; architecture records; tests tagged to requirements | None |
| II-5 | `dossier risk-summary`, `quoin matrix`, `quoin evidence record` | hazard and failure-mode records; requirements records; tests tagged to requirements; threat, risk and control records | None |
| II-6.1(b) | `quoin matrix`, `quoin evidence record` | architecture records; tests tagged to requirements | None |

### MDCG 2019-16 cybersecurity guidance

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| 2.1 | `dossier risk-summary` | hazard and failure-mode records; threat, risk and control records | None |
| 2.2 | Nothing | threat, risk and control records | None |
| 2.3 | Nothing | threat, risk and control records; IT requirements statement | None |
| 2.4 | Nothing | threat, risk and control records | None |
| 2.5 to 2.6 | Nothing | threat, risk and control records; IT requirements statement | None |
| 3.1 to 3.2 | Nothing | threat, risk and control records | None |
| 3.3 | Nothing | threat, risk and control records; architecture records | None |
| 3.4 | Nothing | threat, risk and control records; requirements records | None |
| 3.5 | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | None |
| 3.6 | Nothing | IT requirements statement | None |
| 3.7 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements | None |
| 3.8 | `dossier anomaly report`, `dossier release snapshot`, `dossier soup report` | threat, risk and control records | None |
| 4.1 to 4.3 | Nothing | IT requirements statement | None |
| 5.1 | `dossier soup report` | threat, risk and control records; written procedure | None |
| 5.2 | Nothing | written procedure | None |

### GDPR

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| art-25(1) | Nothing | declared data flows; architecture records; threat, risk and control records; default settings record | Applies when gdpr_role=controller |
| art-25(2) | Nothing | declared data flows; default settings record | Applies when gdpr_role=controller |
| art-30(1)(a) to art-30(1)(b) | `dossier generate --doc records-of-processing` | declared data flows | Applies when gdpr_role=controller and article_30_records_applicability=applies |
| art-30(1)(c) | `dossier generate --doc records-of-processing` | Nothing | Applies when gdpr_role=controller and article_30_records_applicability=applies |
| art-30(1)(d) to art-30(1)(g) | `dossier generate --doc records-of-processing` | declared data flows | Applies when gdpr_role=controller and article_30_records_applicability=applies |
| art-30(2)(a) to art-30(2)(d) | `dossier generate --doc records-of-processing` | declared data flows | Applies when gdpr_role=processor and article_30_records_applicability=applies |
| art-30(3) | `dossier generate --doc records-of-processing` | Nothing | Applies when article_30_records_applicability=applies |
| art-30(4) | `dossier generate --doc records-of-processing` | written procedure | Applies when article_30_records_applicability=applies |
| art-32(1)(a) to art-32(1)(b) | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | None |
| art-32(1)(c) | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements; backup and restore evidence | None |
| art-32(1)(d) | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | None |
| art-32(2) | Nothing | threat, risk and control records | None |
| art-32(4) | Nothing | access records for personal-data processing; written procedure; training record | None |
| art-35(1) | Nothing | declared data flows; threat, risk and control records; DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(2) to art-35(7)(a) | Nothing | declared data flows; DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(7)(b) | Nothing | threat, risk and control records; DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(7)(c) | Nothing | declared data flows; DPIA (people write it); default settings record | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(7)(d) | Nothing | threat, risk and control records; DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(9) | Nothing | DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |
| art-35(11) | Nothing | declared data flows; threat, risk and control records; DPIA (people write it) | Applies when gdpr_role=controller and high_risk_processing=yes; Needs approval by the privacy officer |

### AI Act high-risk obligations

**An evaluation gives the dates but does not apply them.** `dossier profile
evaluate` prints `binding` from the context that you declare, also when the duty
starts later. It lists the dates of each clause beside the report, under
`applicationDates`, and the `Applies` cell of a section of a generated package
shows them. The matrix of `dossier discharge` does not. Read the dates here (Article 113, as amended by Regulation (EU) 2026/1744):

- `art-9` to `art-20`, `art-26` and all of Annex IV apply from 2 December 2027
  for systems that are high-risk under Article 6(2) and Annex III, and from
  2 August 2028 for systems that are high-risk under Article 6(1) and Annex I,
  Section A.
- Article 113 gives `art-43`, `art-47`, `art-72` and `art-73` no later date than
  the general one, 2 August 2026. But they bind only for a high-risk system, and
  the rules that make a system high-risk (Article 6) apply only from the two
  dates above. So these four duties take effect only from 2 December 2027
  (Annex III) or 2 August 2028 (Annex I, Section A).

Exceptions:

- **Products under Section B of Annex I (Article 2(2)).** The clauses do not
  apply to a system that is high-risk through a product in Section B of Annex I.
  Regulation (EU) 2026/1744 moved machinery (Regulation (EU) 2023/1230) into
  Section B. Example: for an AI safety component of a machine that is high-risk
  under Article 6(1), the AI Act asks for no Annex IV documentation, conformity
  assessment or declaration; the Machinery Regulation still applies. Section B
  also lists rules for vehicles, civil aviation, marine equipment and rail.
  A system can also be high-risk by its use: a safety component in the
  management and operation of critical infrastructure, for example in the supply
  of electricity, is in Annex III, point 2. Its date is 2 December 2027.
- **Systems already on the market (Article 111(2)).** A high-risk system that is
  on the market or in service before its date above gets these duties only if its
  design changes significantly from that date on. Providers and deployers of
  high-risk systems for use by public authorities must comply by 2 August 2030
  in any case.
- **Large-scale IT systems of Annex X (Article 111(1)).** Their AI components
  that are on the market or in service before 2 August 2027 must comply by
  31 December 2030.

The clause files hold the dates and the exceptions under
`source.applicationDates` and `source.applicationExceptions`. You decide which
Annex and which date apply to your system.

**The two sets are a selection.** They leave out these duties of providers and
deployers. The first six already apply, also when your system is not high-risk:

| Not in the sets | Duty | Applies from |
|---|---|---|
| Article 4 | providers and deployers of any AI system: measures to support the AI literacy of staff and others who operate it for them | 2 February 2025 |
| Article 5 | everyone: no prohibited AI practice; law enforcement: the conditions for real-time remote biometric identification | 2 February 2025; 2 December 2026 for the prohibitions on intimate images made without consent and on child sexual abuse material |
| Article 52(1) | providers of a general-purpose AI model that reaches the threshold for systemic risk: notification to the Commission within two weeks | 2 August 2025 |
| Articles 53 to 55 | providers of general-purpose AI models: documentation, copyright policy, summary of the training content; a representative when outside the Union; more for models with systemic risk | 2 August 2025; for models on the market before that date 2 August 2027 |
| Article 4a | providers and deployers who choose to process special categories of personal data to find and correct bias: only under the conditions of the article, such as access control, deletion and a recorded reason | 27 July 2026 |
| Article 50 | providers: tell people that they deal with an AI system, and mark synthetic content; deployers: tell people about emotion recognition, biometric categorisation, deep fakes and some published texts | 2 August 2026; 2 December 2026 for the marking by systems on the market before 2 August 2026 |
| Articles 6(4) and 49(2) | providers who find that an Annex III system is not high-risk: a documented assessment and registration | 2 December 2027 |
| Article 8 | providers: the system meets Articles 9 to 15, and a product with it also meets the product rules of Annex I, Section A | as `art-9` |
| Article 21 | providers: information, documentation and logs for an authority on a reasoned request | as `art-9` |
| Article 22 | providers outside the Union: an authorised representative before the system is made available | as `art-9` |
| Articles 23 to 25 | importers, distributors, and others who become the provider or supply parts of the system | as `art-9` |
| Article 27 | public bodies, private entities with public services, and deployers for credit scoring or life and health insurance: a fundamental rights impact assessment before the first use of an Annex III system, except in critical infrastructure (Annex III, point 2) | 2 December 2027 |
| Article 48 | providers: CE marking | as `art-47` |
| Articles 49(1), 49(3), 71 and 86 | Annex III systems: registration in the EU database by the provider and by deployers that are public authorities (for critical infrastructure at national level, Article 49(5)); explanation of a decision to the person affected (not for critical infrastructure) | 2 December 2027 |

The sets also leave out duties that depend on a further event or on who you are:

- a justification when you do not follow common specifications (Article 41(5));
- correction when a notified body finds a fault (Article 44(3));
- for a law enforcement or civil protection authority that uses a high-risk
  system without authorisation in an urgent case: ask for the authorisation
  without undue delay; if it is refused, stop at once and discard all results
  (Article 46(2));
- sandboxes and tests in real world conditions (Articles 57 to 61);
- requests, inspections and measures of an authority or the AI Office
  (Articles 74 to 77 and 79 to 83);
- for providers under the competence of the AI Office: report serious incidents
  to the AI Office (Article 75(1a)). This replaces the recipient in Article 73,
  the source of `art-73`; the time limits stay the same. It concerns a high-risk
  system that is, or is part of, a very large online platform or search engine.
  It also concerns one based on a general-purpose AI model of the same provider
  or group, except for Annex I products, critical infrastructure (Annex III,
  point 2) and the other exceptions in Article 75(1)(a);
- for a law enforcement, immigration or asylum authority that is itself the
  provider of a system of Annex III, point 1, 6 or 7: keep the Annex IV
  documentation on its premises, and give the market surveillance authority
  access at once on request (Article 78(3));
- requests of the Commission to a provider of a general-purpose AI model
  (Articles 91 to 93).

These rules apply from 2 August 2026, Article 78 from 2 August 2025. Where they
concern only high-risk systems, they take effect with the dates above.
Articles 41(5), 79 and 91 to 93 also bind without a high-risk system: Article
41(5) and Articles 91 to 93 for general-purpose AI models, Article 79 for any AI
system that presents a risk.

Unless a row says otherwise, clauses apply when ai_high_risk=yes and ai_role=provider.

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| art-9 | `dossier risk-summary` | hazard and failure-mode records | None |
| art-10 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; data lineage record | None |
| art-11 | `quoin matrix`, `quoin evidence record` | architecture records; tests tagged to requirements; AI system description | None |
| art-12 | Nothing | event logging design | None |
| art-13 | Nothing | AI system description; written procedure | None |
| art-14 | Nothing | human oversight design | None |
| art-15 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; threat, risk and control records | None |
| art-16 | `dossier release snapshot` | AI system description; written procedure | None |
| art-17 | `engineering-assurance approval-trail` | written procedure | None |
| art-18 | Nothing | AI system description | None |
| art-19 | Nothing | event logging design | None |
| art-20 | Nothing | written procedure | None |
| art-26 | Nothing | human oversight design; written procedure; event logging design | Applies when ai_high_risk=yes and ai_role=deployer |
| art-43 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; declaration of conformity | None |
| art-47 | Nothing | declaration of conformity | None |
| art-72 | Nothing | post-market monitoring plan; event logging design | None |
| art-73 | Nothing | written procedure | None |

### AI Act Annex IV

The dates of `art-11` in the section above apply to these clauses too.

Clauses apply when ai_high_risk=yes and ai_role=provider, and when you declare the point's own dimension: `ai_annex_iv_1_a_applicable` for IV-1(a), `ai_annex_iv_2_h_applicable` for IV-2(h), `ai_annex_iv_3_applicable` for IV-3, and so on. A point whose dimension is not declared shows as Undetermined.

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| IV-1(a) | Nothing | AI system description | None |
| IV-1(b) | Nothing | architecture records | None |
| IV-1(c) to IV-1(d) | Nothing | AI system description | None |
| IV-1(e) to IV-1(f) | Nothing | architecture records | None |
| IV-1(g) | Nothing | AI system description | None |
| IV-1(h) | Nothing | AI system description; written procedure | None |
| IV-2(a) | `quoin matrix`, `quoin evidence record` | architecture records; tests tagged to requirements | None |
| IV-2(b) | Nothing | architecture records; AI system description | None |
| IV-2(c) | Nothing | architecture records | None |
| IV-2(d) | Nothing | data lineage record | None |
| IV-2(e) | Nothing | human oversight design | None |
| IV-2(f) | `dossier release snapshot`, `quoin matrix`, `quoin evidence record` | tests tagged to requirements | None |
| IV-2(g) | `quoin matrix`, `quoin evidence record` | tests tagged to requirements | None |
| IV-2(h) | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | None |
| IV-3 | Nothing | threat, risk and control records; AI system description; human oversight design | None |
| IV-4 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements | None |
| IV-5 | `dossier risk-summary` | hazard and failure-mode records | None |
| IV-6 | `dossier release snapshot` | Nothing | None |
| IV-7 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; AI system description | None |
| IV-8 | Nothing | declaration of conformity | None |
| IV-9 | Nothing | post-market monitoring plan | None |

### EU GMP Annex 11

Unless a row says otherwise, clauses apply when gmp_regulated_use=yes.

| Clauses | Tool produces | You supply | Limits |
|---|---|---|---|
| 1 | `dossier risk-summary` | hazard and failure-mode records; written procedure | Accepting a risk is a person's decision; The customer owns and supplies this record; Needs approval by the system owner |
| 2 | Nothing | written procedure; training record | The customer owns and supplies this record |
| 3.1 | Nothing | supplier agreement | Applies when third_party_supplier=yes |
| 3.2 | Nothing | supplier assessment | Applies when third_party_supplier=yes; Needs approval by the system owner |
| 3.3 | `dossier soup report` | supplier assessment | Assessing the supplier stays with the customer; Applies when third_party_supplier=yes |
| 3.4 | Nothing | supplier assessment | Applies when third_party_supplier=yes |
| 4.1 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; validation evidence | No command produces validation evidence; the customer supplies it; The matrix and evidence report what ran and do not evaluate validation outcomes; Needs approval by the system owner |
| 4.2 | `quoin change-assurance write-record`, `dossier anomaly report` | Nothing | An anomaly's content is a person's assessment; a change-assurance record is attribution only and does not establish authorisation |
| 4.3 | Nothing | architecture records; declared data flows; system inventory | Needs approval by the system owner |
| 4.4 | Nothing | requirements records | Needs approval by the system owner |
| 4.5 | Nothing | supplier assessment; written procedure | The customer owns and supplies this record; Applies when third_party_supplier=yes |
| 4.6 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; validation evidence | The matrix and evidence report what ran and do not evaluate validation outcomes; No command produces validation evidence; the customer supplies it; Applies when custom_or_customised=yes |
| 4.7 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; validation evidence | The matrix and evidence report what ran and do not evaluate validation outcomes; No command produces validation evidence; the customer supplies it |
| 4.8 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; validation evidence | The matrix and evidence report what ran and do not evaluate validation outcomes; No command produces validation evidence; the customer supplies it; Applies when data_migration=yes |
| 5 | `quoin matrix`, `quoin evidence record` | declared data flows; tests tagged to requirements | The matrix and evidence report what ran and do not evaluate validation outcomes; Applies when data_exchange=yes |
| 6 | `quoin matrix`, `quoin evidence record` | tests tagged to requirements; written procedure | The customer owns and supplies this record; The matrix and evidence report what ran and do not evaluate validation outcomes; Applies when manual_critical_entry=yes; Needs approval by the system owner |
| 7.1 | `engineering-assurance signature-verify` | repository permission settings; written procedure | No command reads repository permissions; the customer supplies them; The signing time is the signer's own claim, neither attested nor checked; The customer owns and supplies this record |
| 7.2 | Nothing | backup and restore evidence; written procedure | The customer owns and supplies this record |
| 8.1 | `quoin matrix`, `quoin evidence audit`, `engineering-assurance approval-trail` | Nothing | The export does not show a record's change history since first entry |
| 8.2 | `quoin matrix`, `quoin evidence audit`, `engineering-assurance approval-trail` | Nothing | The export does not show a record's change history since first entry; deleted tags are invisible, and no reason-for-change field exists for every change; Applies when batch_release_records=yes |
| 9 | `engineering-assurance approval-trail` | written procedure | Deleted tags are invisible, and no reason-for-change field exists for every change; The customer owns and supplies this record; Needs approval by the system owner |
| 10 | `quoin change-assurance write-record` | baseline document; written procedure | The customer owns and supplies this record; a change-assurance record is attribution only and does not establish authorisation |
| 11 | Nothing | periodic evaluation | None |
| 12.1 | Nothing | system access records; written procedure | The customer owns and supplies this record |
| 12.2 | Nothing | threat, risk and control records; system access records | Accepting a risk is a person's decision; Needs approval by the system owner |
| 12.3 | `engineering-assurance approval-trail` | allowed-signers file; repository permission settings | No command reads repository permissions; the customer supplies them; The allowed-signers registry has no audit trail beyond git; Deleted tags are invisible, and no reason-for-change field exists for every change |
| 12.4 | `engineering-assurance approval-trail` | allowed-signers file | Deleted tags are invisible, and no reason-for-change field exists for every change; The allowed-signers registry has no audit trail beyond git |
| 13 | `dossier anomaly report` | written procedure | An anomaly's content is a person's assessment; The customer owns and supplies this record; Needs approval by the system owner |
| 14(a) | `engineering-assurance approval-verify` | allowed-signers file; written procedure | The signing time is the signer's own claim, neither attested nor checked; The allowed-signers registry has no audit trail beyond git; The customer owns and supplies this record; Applies when electronic_signature_use=yes |
| 14(b) to 14(c) | `engineering-assurance signature-verify`, `engineering-assurance approval-trail` | Nothing | The signing time is the signer's own claim, neither attested nor checked; Deleted tags are invisible, and no reason-for-change field exists for every change; Applies when electronic_signature_use=yes |
| 15 | Nothing | batch certification record; written procedure | The customer owns and supplies this record; Applies when batch_certification_in_system=yes |
| 16 | Nothing | continuity plan | Applies when critical_process_support=yes; Needs approval by the system owner |
| 17 | Nothing | archive check; written procedure | The customer owns and supplies this record; Applies when data_archived=yes |

### EU electricity cybersecurity

Clauses apply when `entity_impact` is `high` or `critical`: a competent
authority has identified the entity and notified it under Article 24(6). The
set reports a clause as binding also while its period still runs or while the
controls or the classification scale are not adopted. Every deadline below is
in the text of its clause. No quoin command submits a report to an authority.

**A reportable cyber-attack has a four-hour limit.** The entity informs its
CSIRTs and its competent authority without undue delay and at most four hours
after it knows that the incident is reportable. It is reportable when the
entity's own classification gives `high` or `critical` (Article 38(3) and (4)).

| Clauses | Deadline | Tool produces | You supply | Limits |
|---|---|---|---|---|
| art-26(1) to art-26(6) | All phases every three years; in the first cycle, context, assessment and treatment in time for the report of Article 27, due 12 months after the notification; no date for the first decision of art-26(6) | `dossier risk-summary` | hazard and failure-mode records; threat, risk and control records; written procedure | Accepting a risk is a person's decision; Needs approval by the system owner |
| art-26(7) | None of its own; the perimeters are drawn in the first cycle, in time for the report of Article 27, and again every three years | Nothing | asset inventory | None |
| art-27 | 12 months after the notification, then every three years | `dossier risk-summary` | report to the authority; hazard and failure-mode records | Needs approval by the system owner |
| art-27(3) | In the report of Article 27 | Nothing | report to the authority | Applies when a critical ICT service provider serves a critical-impact process; Needs approval by the system owner |
| art-28(2) | 12 months after the approval of the controls and after each update, while the entity establishes its mitigation plan | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | A critical-impact entity needs it only for a high-impact perimeter; Needs approval by the system owner |
| art-28(3) | As art-28(2) | `quoin matrix`, `quoin evidence record` | threat, risk and control records; tests tagged to requirements | Applies when entity_impact=critical; Needs approval by the system owner |
| art-32(1) | 24 months after the notification, then a review every three years; internal audits and a review of the implementation at planned intervals | `quoin matrix`, `quoin evidence record` | threat, risk and control records; written procedure; tests tagged to requirements | Needs approval by the system owner |
| art-32(2) | As art-32(1) | Nothing | asset inventory; written procedure | Needs approval by the system owner |
| art-33(2) | Procurement that starts six months or more after the minimum and advanced controls of Article 29 were adopted or updated | Nothing | supplier assessment; supplier evidence; threat, risk and control records | Applies when supplier_supports_perimeter=yes; Needs approval by the system owner |
| art-33(3) | As art-33(2) | Nothing | written procedure | Applies to procurement for a perimeter; Needs approval by the system owner |
| art-33(4) | As art-33(2) | `quoin matrix`, `quoin evidence record` | supplier evidence; supplier assessment; tests tagged to requirements | Applies when entity_impact=critical and procurement_scope=critical-impact-asset; Needs approval by the system owner |
| art-35(1) | None, use is voluntary | Nothing | supplier assessment | Recommended, not binding; Applies to procurement for a perimeter |
| art-38(1) | None of its own; the monitored perimeters are drawn as for art-26(7); the single point of contact does not depend on them | Nothing | record of security monitoring; written procedure | None |
| art-38(3), art-38(4) | Without undue delay and at most four hours after the entity knows that the incident is reportable | Nothing | record of shared information; written procedure | A person classifies the attack |
| art-38(6) | Without undue delay; no number of hours | Nothing | record of shared information; written procedure | The entity decides whether a threat is reportable |
| art-38(7), art-38(9) | With each submission | Nothing | record of shared information; written procedure | None |

If you have shared no information on a cyber-attack or cyber threat, you have no
record of shared information. A program that asks for evidence of every output
then shows `art-38(3)`, `art-38(4)`, `art-38(6)`, `art-38(7)` and `art-38(9)`
"Not compliant" until you record a disposition that says so (see
[Evaluate other clauses](#evaluate-other-clauses)). A record on a cyber threat
alone is no evidence for `art-38(3)` and `art-38(4)`.

The recommendations of Article 33(2), point (a), are not mandatory contract
terms: you take them into account when you conclude contracts.

The set is a selection. The member `scope` of its clause file names every
paragraph of the Regulation that it leaves out, with the reason. A reason that
starts with `Binds` marks a duty that you must check outside this pack. These
are the duties of an entity that no clause holds:

| Paragraphs | Duty |
|---|---|
| Article 2(6) | protection of the personal data processed under the Regulation |
| Article 12(6) | submission of the information that ACER needs for its report |
| Article 15(1) to (3) | only an entity without an establishment in the Union: a representative in the Union, within three months after the notification |
| Article 24(1) and (2) | information for the identification, on request |
| Article 31 | only critical-impact entities: proof of compliance |
| Article 37(1) | point (f), only an entity that reported an attack, on request: passing the information on to other entities |
| Article 39(1) to (3) | handling of cyber-attacks, with a yearly test |
| Article 40(4) | preparation for cross-border crises |
| Article 41(5), (6) and (8) to (10) | crisis management plan, within 12 months after the notification |
| Article 41(13) to (16) | continuity plans: tests, updates and correction of deficiencies |
| Article 43(1), (2) and (4) | only critical-impact entities: an exercise at entity level; also other entities that the authority names: part in a national exercise |
| Article 44(1) | only critical-impact entities: part in the regional exercise; the ENTSO for Electricity with the EU DSO entity: its organisation |
| Article 45(1) | only critical service providers, on request of a critical-impact entity: part in the exercise at entity, national or regional level |
| Article 45(2) to (4) | only the organiser of an exercise: report, sharing of the outcome and follow-up |
| Article 46(1) to (7) | protection of information |
| Article 47(1), (2), (4) to (6) and (8) | professional secrecy |
| Article 48(10) | effort to apply the provisional guidance until the controls are adopted |

The set also leaves out these duties. Of transmission system operators, for some
with the ENTSO for Electricity and the EU DSO entity: Article 6(1) and (4) to
(6); Article 7(6); Article 8(1), (2), (7) and (9) to (11); Article 9; Article 14
(only operators of a region next to a third country); Article 18; Article 22;
Article 23; Article 29(1) to (5); Article 33(1) and (6); Article 34;
Article 35(2) to (4); Article 36(2); Article 37(8). Of transmission and
distribution system operators under tariff regulation: Article 11(3). Of the
ENTSO for Electricity and the EU DSO entity: Article 12(1); Article 16(1) and
(3); Article 19; Article 21; Article 24(5); Article 30(3); Article 37(9) to
(11); Article 43(5); Article 44(3) and (6); Article 48(1), (2) and (6) to (9);
Article 48(4) (also an entity that complies voluntarily: use of the provisional
list).

When a generated package says that every binding clause is in a section, that
covers the clauses of the set only.

The clauses `art-38(3)` and `art-38(6)` also hold their report as data under
`reportingObligations`, for a tool that computes reporting deadlines.

### DORA digital operational resilience

The set is for a financial entity that DORA binds. It covers governance, ICT
risk management, incidents, resilience testing and ICT third-party risk. You
declare four facts:

| Input | Values |
|---|---|
| `dora_ict_risk_framework` | `simplified` for an entity that Article 16(1) lists, such as a small and non-interconnected investment firm; `full` for any other |
| `dora_microenterprise` | `yes` or `no`, by the definition in Article 3, point (60) |
| `dora_tlpt_identified` | `yes` when your competent authority has identified you for threat-led penetration testing |
| `dora_ict_third_party_services` | `critical_or_important` when any ICT service that you contract supports a critical or important function; `other` when none does; `none` when you contract no ICT service. Services from a company in your own group count |

No command produces evidence for these clauses. You supply every document and
record.

| Clauses | You supply | Limits |
|---|---|---|
| art-5(1) to art-5(4) | ICT risk management framework; management body decisions and assigned roles; training record | full framework; art-5(3) not for a microenterprise |
| art-6(1) to art-6(8) | ICT risk management framework and resilience strategy; reviews; internal audits and follow-up; written procedure | full framework; art-6(6) not for a microenterprise |
| art-7, art-9(1) to art-9(4)(f), art-10(1) to art-10(3) | written procedures; evidence that security, detection and change controls operate; test record | full framework |
| art-8(1) to art-8(7) | register of functions, assets and dependencies; ICT risk assessments | full framework; art-8(3) and art-8(7) not for a microenterprise |
| art-11(1) to art-11(10), art-12(1) to art-12(7), delegated-2024-1774-art-25 | continuity policy and plans; business impact analysis; continuity tests; backup and restoration evidence; incident record | full framework; art-11(7) and art-11(10) not for a microenterprise |
| art-13(1) to art-13(7), art-14(1) to art-14(3) | risk assessments and reviews; incident record; training record; written procedures for communication | full framework; art-13(7) not for a microenterprise |
| art-16(1)(a) to art-16(2) | the simplified framework and its reviews; control, incident, continuity and test records; training record | simplified framework |
| art-17(1) to art-19(4)(c) | incident procedure; record of incidents and threats with their classification | None; [reporting deadlines](#reporting-deadlines) |
| art-24(1) to art-25(3) | resilience testing programme; test record with findings and remediation | not for a microenterprise, except art-25(3), which is only for one |
| art-26(1) to art-27(3) | scope and results of threat-led penetration tests; testers' qualifications; tester contracts | only when your authority identified you |
| art-28(1) to art-31(12), art-42(3) | third-party risk strategy; register of ICT contracts; assessments of providers; the contracts; exit plan | ICT services contracted; art-28(8), art-29 and art-30(3) only for services that support critical or important functions; art-28(2) depends on the framework and on microenterprise status instead |

Not covered:

- **Technical detail in other acts.** The delegated and implementing acts under
  DORA add binding requirements on security policies, incident thresholds, ICT
  contracts, the register of information, subcontracting and threat-led
  penetration testing. The set holds only Article 25 of Delegated Regulation
  (EU) 2024/1774 and the reporting time limits. A matrix with no open clause
  does not show that you meet those acts.
- **Duties of particular entities.** The set leaves out what binds only central
  securities depositories, central counterparties or data reporting service
  providers. It does not name payment-related incidents (Article 23).
- **Options.** Outsourced reporting or verification, pooled testing and
  arrangements for sharing threat information.
- **Oversight.** Duties of critical ICT third-party service providers and of
  authorities.

`scope.omissions` in the clause file lists each provision that is left out.

### Reporting deadlines

The pack carries the rules from which a reporting clock computes when a report
is due. You supply the written procedure and the incident record. No command
submits a report, and the pack does not decide whether a law applies.

Status of the deadlines below: `not independently verified; authored and reviewed by AI agents`.
[FR-034](https://github.com/agent-ix/spec-clauses-eu-law/blob/main/spec/functional/FR-034-reporting-deadlines.md)
names the texts that were read.

| Regime | Source | Reports and periods |
|---|---|---|
| `dora-major-incident` | DORA, Article 19(3) and (4); Delegated Regulation (EU) 2025/301, Article 5 | initial notification: 4 hours after the classification as major and at most 24 hours after awareness; intermediate report: 72 hours after the initial notification; final report: one month after the latest intermediate report; notice to clients: no period |
| `ai-act-serious-incident` | AI Act, Article 73(2) and (5) | report: 15 days after awareness; complete report: no period |
| `ai-act-widespread-or-critical-infrastructure` | AI Act, Article 73(3) and (5) | report: 2 days after awareness; complete report: no period |
| `ai-act-death` | AI Act, Article 73(4) and (5) | report: 10 days after awareness; complete report: no period |
| `ai-act-deployer-notice` | AI Act, Article 26(5) | notices to the provider, then to the importer or distributor and to the market surveillance authorities: "immediately", no period |
| `mdr-serious-incident` | MDR, Articles 87(3), 87(6) and 89(5) | report: 15 days after awareness; complete and final report: no period |
| `mdr-serious-public-health-threat` | MDR, Articles 87(4), 87(6) and 89(5) | report: 2 days after awareness; complete and final report: no period |
| `mdr-death-or-serious-deterioration` | MDR, Articles 87(5), 87(6) and 89(5) | report: 10 days after awareness; complete and final report: no period |
| `mdr-field-safety-corrective-action` | MDR, Articles 87(8) and 89(8) | report before the action, notice to users: no period |
| `r155-monitoring` | UN Regulation No. 155, paragraph 7.4.1 | report: at least once a year; the text names no first day |
| `r155-certificate-change` | UN Regulation No. 155, paragraph 6.9 | notice: no period |
| `r155-certificate-renewal` | UN Regulation No. 155, paragraph 6.10 | application before the certificate expires: no period |
| `r155-type-modification` | UN Regulation No. 155, paragraph 8.1 | notice: no period |

"No period" means that the text sets no number of hours, days or months. A
clock shows no date for such a report.

**You need an updated reporting clock.** Each rule has a new required member,
`recipientKinds`: the kinds of incident notice that can answer the report. These
deadline forms are also new: `aware_days`, `determination_hours_within_awareness`,
`after_report_hours` and `after_report_months`. An older clock that reads all installed packs refuses
them together: it then shows no deadline of any law, the NIS2 Directive and the
Cyber Resilience Act included. Update the clock before you install this pack.
The new clock refuses a rule without `recipientKinds` in the same way, so update the
other packs with reporting rules, such as `spec-objects-security`, together with it.

Not covered:

- DORA: the voluntary notice of a significant cyber threat (Article 19(2)), the
  notice to clients about such a threat, and reports on request. The notice
  that an entity cannot submit a report in time, with the reasons, due no later
  than the time limit of that report (Article 5(3) of the Delegated
  Regulation). Article 5(4) of the Delegated Regulation lets an entity report
  by noon of the next working day: for the initial notification and the
  intermediate report not every entity (Article 5(5) and (6)), for the final
  report every entity. The rules give the earlier date.
- AI Act: Article 73(9) and (10) limit the duty for some systems to incidents
  under Article 3, point (49)(c). The rules do not check it, nor the day from
  which Article 73 takes effect for a system (Article 113). The notice of a
  deployer to the provider or distributor and the market surveillance
  authority, without undue delay, when it has reason to consider that a system
  is presenting a risk (Article 26(5), second sentence).
- MDR: trend reports (Article 88(1)) and periodic summary reports
  (Article 87(9)). Article 123(3), point (d), delays Articles 87, 88 and 89(5)
  until six months after a Commission notice. Whether that notice was published was not checked. Until
  then the vigilance rules of the earlier Directives apply.
- UN Regulation No. 155: duties of the approval authority.
- UN Regulation No. 156: the notices of paragraphs 6.8, 8.1 and 11.1. No clause
  set holds them yet.
- National rules, and the forms of the authorities.

## What the tool does not do

- It never assigns an AI Act risk class, risk scores, documentation levels or
  acceptability. You declare `ai_high_risk` and `ai_role` as context. People
  accept risk and approve.
- It never decides compliance. A clause state is a report of the evidence you
  recorded, as of the `--as-of` time you give. The matrix prints these states:
  - **Compliant**: a direct fact is recorded, the results it cites are judged
    good and its attestation is current at `--as-of`.
  - **Attested, not judged**: the cited records exist and a person attests the
    fact, but their content was not judged, as for every customer document.
  - **Tailored**: a disposition is recorded with an owner, rationale and
    approval reference, and its attestation is current.
  - **Not compliant - undischarged: no discharge fact**: nothing is recorded
    for the clause.
  - **Not compliant - undischarged: approval-...**: the clause names an
    approval role, and the fact has no approval reference
    (`approval-missing`), no verifier was supplied
    (`approval-verifier-unavailable`) or the tag did not verify for that role
    (`approval-unverified`).
  - **Not compliant - attestation not current**: a fact exists but its
    attestation has expired at `--as-of` (the matrix says "discharge fact is
    expired"). A `temporary_exception` past its end date prints
    **Not compliant - temporary exception expired**.
  - **Undetermined**: a context value the clause depends on is not declared.
    The applicability column shows Unresolved.
  - **Not applicable**: the declared context excludes the clause.

  "Not compliant" only means nothing current is recorded for that clause. It
  is not a finding that you fail the regulation.
- People approve. The GDPR Article 35 clauses name the privacy officer as the
  approval role for the DPIA. Annex 11 clauses on risk, supplier competence,
  validation, system inventory, requirements, checks on manually entered
  critical data, and audit trail,
  security controls, incident management and continuity name the system owner.
  `dossier` counts such a fact only when the approval verifies.
- Customer-owned clauses, where every expected output is a procedure, need
  your own written procedures. The pack records that you own them, not that
  they exist or have been reviewed.
- It gives no legal opinion and does not certify anything.

## Known limits

- **Evidence checks are shallow.** A reference must name a record in the
  evidence store. For a customer document, the record is a description and a
  location: `dossier discharge` does not open the location, so a document that
  does not exist there is not detected. Check that cited evidence exists, is
  relevant and supports the claim.
- **Some approval references are checked for presence only.** A clause with an
  approval role needs a verified signed tag. On any other disposition the
  `approvalRef` is only required to be non-blank.
- **Your documents prove little by themselves.** An output that lists
  `customer-artifact` under `producers` accepts a document you supply, recorded
  with `quoin evidence record-customer-artifact`. The record shows who supplied
  the document, when, and where it is kept. It does not show that the content
  is adequate or unchanged.
- **Some outputs accept no evidence yet.** Their description says why after
  `No accepted evidence:`. A clause that expects such an output stays open
  unless you record a disposition for it. The most common causes are the output
  of a command and the check of a signature or approval.
  An older program version can show such a clause as "Compliant": see
  [Before you install or update](#before-you-install-or-update).
- **Typed records of your repository need a newer program.** An output that
  lists `repository-record:<type>` under `producers` accepts a record of that
  type, such as a requirement or a risk, cited in `evidenceRefs` as
  `repository-record://<commit>/<path>#sha256:<digest>`: the full commit id, the
  path from the root of the repository and the SHA-256 of the file. The record
  states `type: <type>`. An `FR`, `NFR`, `StR` or `ADR` record states no
  `object`; a record of any other type states `object: <type>` too. A clause
  that rests on it prints as `Attested, not judged`: nothing judges what the
  record says. No release of the program that records discharge facts reads such
  a record yet, so the record closes no clause there. A program version without
  the rule in [Before you install or update](#before-you-install-or-update) can
  still show the clause as "Compliant" on another record, such as a customer
  document.

## Changes to clause sets

A clause set gets a new version when its source edition or its clause ids
change. When the source edition stays, the version keeps its date and gets a
suffix such as `data2`. Evidence facts are stored under the version, so record them again for
the new one. An evaluation that names a replaced version stops with an error.

### `eu/dora-2022-2554@2022-12-27-data2` replaces `eu/dora-2022-2554@2022-12-27`

**The old set held only incident reports.** Its four clauses were `art-19(3)`
and `art-19(4)(a)` to `(c)`. A matrix with no open clause said nothing about ICT
risk management, resilience testing or ICT third-party risk. What to do:

1. Change the version in your `.ix` files and commands.
2. Declare the four inputs in
   [DORA digital operational resilience](#dora-digital-operational-resilience).
3. Record your facts for the four clauses again under the new version. Their
   reports and time limits did not change. `art-19(3)` now also names the
   information that clients get about a significant cyber threat.
4. Record facts for the new clauses. `art-19(1)` holds the duty to report to the
   authority with the prescribed templates.

### `eu/machinery-2023-1230@2026-07-27-data2` replaces `eu/machinery-2023-1230@2026-07-27`

**The old set held only three clauses**, on Annex III sections 1.1.9 and 1.2.1. A
package made from it said nothing about the technical documentation, the
declaration, the CE marking or the conformity assessment. What to do:

1. Change the version in your `.ix` files and commands.
2. Add the four new inputs to `.ix/source-profile.yaml`, as in
   [Machinery cybersecurity submission](#machinery-cybersecurity-submission).
3. Record your facts for `annex-iii-1.1.9`, `annex-iii-1.2.1(a),(d)` and
   `annex-iii-1.2.1(f)` again under the new version. Their texts did not change.
4. Record facts for the new clauses and generate your package again. It has
   twelve new sections.

### `unece/vehicle-cybersecurity-r155@2025-01-10-data2` replaces `unece/vehicle-cybersecurity-r155@2025-01-10`

The source edition stays the same. **The old version held only 3 clauses**, and
its package showed no gap for the duties that it left out: supplier risks,
testing before approval, detection of attacks, forensic data, cryptographic
modules, continual monitoring and the certificate. Change the version in your
`.ix` files and commands, declare `r155_aftermarket_environment_provided`, record
your facts again and generate your packages again. The member `scope.omissions`
names what the set still leaves out.

| Old clause | New clauses |
|---|---|
| `7.2.2.2` | `7.2.2.2(a)` to `7.2.2.2(h)`, one for each process |
| `7.3.3-7.3.4` | `7.3.3-7.3.4`, unchanged |
| `7.4.1` | `7.4.1`, unchanged |
| none | `3.3`, `7.2.2.1`, `7.2.2.3`, `7.2.2.4`, `7.2.2.5`, `7.3.1`, `7.3.2`, `7.3.5`, `7.3.6`, `7.3.7(a)` to `7.3.7(c)`, `7.3.8` |

### `unece/vehicle-software-updates-r156@2026-06-04-data2` replaces `unece/vehicle-software-updates-r156@2026-06-04`

The source edition stays the same. **The old version held only 6 clauses**, and
its package showed no gap for most update processes, for the security of updates
or for over-the-air updates. Change the version, declare
`r156_vehicle_type_has_rxswin` and `r156_over_the_air_updates`, record your facts
again and generate your packages again. Read
[what was not checked](#clause-sets) before you cite the new clauses.

| Old clause | New clauses |
|---|---|
| `7.1.1.3`, `7.1.2.2`, `7.1.2.3`, `7.1.2.5`, `7.1.4`, `7.2.1.2` | the same, unchanged |
| none | `3.7`, `7.1.1.1`, `7.1.1.2`, `7.1.1.4` to `7.1.1.13`, `7.1.2.1`, `7.1.2.4`, `7.1.3.1` to `7.1.3.3`, `7.1.5.1`, `7.1.5.2`, `7.2.1.1`, `7.2.2.1.1` to `7.2.2.1.3`, `7.2.2.2` to `7.2.2.5` |

### `eu/electricity-cybersecurity-2024-1366@2026-05-19` replaces `eu/electricity-cybersecurity-2024-1366@2025-09-14`

**If you used the old version, you did not see a four-hour reporting duty.** It
left out Article 38 without saying so, and a package made from it stated that
no binding clause was missing. What to do:

1. Check now that you can classify a cyber-attack and inform your CSIRTs and
   your competent authority at most four hours after you know that it is
   reportable (`art-38(3)`, `art-38(4)`). Name a single point of contact
   (`art-38(1)`). If a reportable attack happened while you relied on the old
   version, check whether it was reported.
   Also give information on a reportable cyber threat that may have a
   cross-border effect (`art-38(6)`) to your CSIRTs without undue delay.
2. Compare your dates with the deadlines that the old texts did not give:
   - all phases of risk management every three years (`art-26(1)` to
     `art-26(6)`); in the first cycle, context, assessment and treatment in time
     for the first report of Article 27, which holds the risk estimates and the
     controls chosen in the mitigation plan;
   - the first risk assessment report 12 months after the notification under
     Article 24(6) (`art-27`), then every three years;
   - the management system 24 months after the same notification
     (`art-32(1)`), then a review every three years;
   - the minimum and advanced controls 12 months after their approval and after
     each update (`art-28(2)`, `art-28(3)`);
   - the supply-chain controls for procurement that starts six months or more
     after the minimum and advanced controls of Article 29 were adopted or
     updated (`art-33(2)`, `art-33(3)`, `art-33(4)`).
3. Change the version in your `.ix` files and commands, record your facts
   again under the new clause ids, and generate your packages again.
4. Read `scope.omissions` of the clause file for the duties that the set still
   leaves out.

| Old clause | New clauses |
|---|---|
| `art-26(1)-(6)` | `art-26(1)` to `art-26(6)`; new: `art-26(7)`, the asset inventory |
| `art-28(2)-(4)` | `art-28(2)`; `art-28(3)`, now only for a critical-impact entity |
| `art-32` | `art-32(1)`, `art-32(2)` |
| `art-33(2)(a),(b),(d)-(f)` | `art-33(2)`, now with point (c), the coordinated Union assessments of supply chains |
| none | `art-33(3)`, the basis of procurement specifications |
| `art-35(1),(3)` | `art-35(1)` |
| none | `art-38(1)`, `(3)`, `(4)`, `(6)`, `(7)` and `(9)` |

### `eu/ai-act-2024-1689@2026-07-27` and `eu/ai-act-2024-1689-annex-iv@2026-07-27`: dates added

The version stays, because the source edition, the clause ids and the results of
an evaluation do not change. The old data held one application date, for Annex I
systems, and no page showed it. **If your system is high-risk under Annex III,
your date is 2 December 2027, eight months earlier.** If your system is
high-risk through a machine or another product in Section B of Annex I, the
clauses do not apply to it. Check your plan against
[the dates](#ai-act-high-risk-obligations), and read there which duties the sets
leave out. The member `source.applicationDate`
is now the list `source.applicationDates`.

## Development

Specification: [`spec/spec.md`](spec/spec.md). Clause data:
`spec_clauses_eu_law/clauses/`. Content rules:
[`CONTENT_RIGHTS.md`](CONTENT_RIGHTS.md). See
[`CONTRIBUTING.md`](CONTRIBUTING.md). Licensed under the AGPL-3.0-or-later.

The tests are Rust and run the Quire and Quoin CLIs that the `Makefile` pins to commits.
There is no Python.

```bash
make modules        # the pinned modules (npm), and the Quire and Quoin CLIs (cargo install)
make test           # every test; needs DOSSIER_BIN and DOSSIER_GUIDE_BIN
make test-readme    # the published-tool walkthrough; needs DOSSIER_GUIDE_BIN
make test-public    # the tests that need no private program
make publish-check  # quire publish-check on the module
make lint           # cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

The main suites of `cargo test` are these. `clauses` evaluates each case in
`tests/fixtures/evaluate/<set file>/<case>.tsv`, whose `# set:` and
`# context:` lines name the set and context and whose body is the exact
`quire clauses evaluate --format tsv` output, and requires each
`tests/fixtures/invalid/<case>/` (a changed clause-set file, `command.txt`
and `expected-diagnostic.txt`) to fail with its named diagnostic. `publish`
runs `quire publish-check` on the module. `spec` validates `spec/`, the
synthetic corpus in `tests/corpus/` and the records-of-processing fixture. The
Cargo package is test-only: it is never published and is not in the npm
package.

`ai_act` checks the application dates of the AI Act sets and that this page and
the submission profile name them. `electricity` compares the ids of the
electricity set and of its stated omissions with the ids of the Regulation in
`tests/data/clause-source-ids/`.

The electricity profile test compares generated documents with a committed
fixture, then exports that package through Dossier and the pinned Quire CLI as
DOCX. It checks Article 35 applicability, a named DOS-PKG client gap and
DOS-SEC gaps in the file.

`make test` needs two Dossier executables from the private repository. Set
`DOSSIER_BIN` to the build of `DOSSIER_REV` in the [Makefile](Makefile) for the
byte-for-byte export fixtures. Set `DOSSIER_GUIDE_BIN` to the release named by
`DOSSIER_GUIDE_VERSION` for the walkthrough. `make test-readme` runs the
walkthrough on its own. `make test-public` lists the ignored tests that need
private programs. The document tests also need Pandoc 3.14, Engineering
Assurance and `unzip` on `PATH`, and pass the process, ISO and object modules
as registries.

When a clause changes, update its evaluation cases and review the TSV diff:
it shows every outcome the change moves. CI (`.github/workflows/ci.yml`) is
dispatched manually and runs `make test-public`, so it does not check the
generated or exported documents. The release workflow runs the
publication gate in [`CONTENT_RIGHTS.md`](CONTENT_RIGHTS.md#publication-gate)
before publishing.
