---
id: FR-038
title: "README usage commands run as written"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-027"
    type: "depends_on"
---
# FR-038: README usage commands run as written

## Description

A user follows the README by copying its commands. The section `Use it` SHALL
name Dossier and the build that its commands were run with. Each `sh` block of
that section SHALL run as written, in the order of the page, in one shell in a new git
repository with an empty home directory in which the pack and the modules that
it needs are installed; the commands under `Example` start in a repository of
their own, as that text says. A `text` block that follows a `sh` block SHALL hold what
those commands print: every line of the block is a line of their output, in the
same order. Lines that the page leaves out are marked by the words
`Trimmed output` before the block.

`dossier export` to DOCX runs on Linux only, so the test runs the blocks that
export on Linux and prints that it left them out on other systems. The commands
of the `Install` section, which fetch from the network, and those of the
development section are not part of this requirement. The block that installs
the current `spec-artifacts-process` module from its default branch is not run
by the test, which fetches nothing: the commit that the Makefile pins as
`PROCESS_MODULE_REV` is installed in its place.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-038-AC-1 | A test takes every `sh` block of the section `Use it` from the README, except on a system other than Linux those that run `dossier export`, runs it unchanged in the order of the page without the network, except the block that installs the process module, in whose place it installs the pinned one, and fails when one exits with a status other than 0 or when a line of a following `text` block is not in the output in order. | Test |
| FR-038-AC-2 | The section `Use it` names Dossier with its version and the commit of the build, which is the `DOSSIER_REV` that `make test` runs. | Test |

## Dependencies

The test needs the private `dossier` program, Pandoc and Engineering Assurance,
as the other tests of generated submissions do.
