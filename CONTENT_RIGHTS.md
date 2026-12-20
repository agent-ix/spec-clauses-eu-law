# Content Rights Policy

Code and documentation authored for this project may be committed under the repository
license. External material is prohibited by default.

## Allowed

- Original project code, tests, schemas, examples, and documentation.
- Short factual citations or links to public law and official eCFR pages that identify
  the source without reproducing its text. This includes citations authorized for the
  21 CFR Part 11 specification.
- Material covered by a compatible license when its license, attribution, and provenance
  are recorded and a human has approved its inclusion.

## Not allowed in Git or GitHub

- Source text, tables, clause inventories, or close paraphrases whose distribution rights
  have not been confirmed.
- Counsel communications, legal-review packets, or material awaiting a rights decision.
- Private research files, internal scratch paths, or local workstation paths.
- Protected source documents or exports, including PDF, office-document, and spreadsheet
  files, unless a documented human approval explicitly permits the exact file.

These exclusions apply to ignored files, Git LFS, branches, issues, pull requests, commit
messages, CI artifacts, and private repositories as well as the default branch.

The project preflight rejects unreviewed file types by default. Add a format to its text
allowlist only after deciding how its contents will be inspected; separately review any
original binary asset before admitting its exact format.

## Review

Project owner: `agent-ix maintainers`

Record each approved external item with its source, license or permission basis,
attribution requirement, approver, approval date, and allowed distribution scope. Keep
unapproved source material outside the Git working tree.

## Publication gate

The release workflow (`.github/workflows/release-npm.yml`) publishes only when
both checks pass:

1. `quire publish-check --module spec_clauses_eu_law` (`make publish-check`)
   accepts the module: no clause set declares restricted (`licensed`) text.
2. engineering-assurance `content-rights-tree`, at the revision the workflow
   pins, scans every file of the npm archive `npm pack` builds (extracted and
   added to a fresh Git index, so no ignore file hides one) and returns
   protocol `engineering-assurance.content-rights-tree-result/v1` with outcome
   `accepted`. A withheld archive fails the release; its findings are reported
   by path, line and category only, never the matched text.

Quire has no equivalent of the second check, so it runs the engineering-assurance
CLI directly. The Rust tests (`make test`) cover the first check, not the second.
