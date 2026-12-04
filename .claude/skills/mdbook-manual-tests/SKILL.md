---
name: mdbook-manual-tests
description: Set up, write and edit a Manual Testing section in an mdBook — src/manual-testing/ with a summary README.md, one directory per feature with its own summary README.md and any sub-directories grouping its tests, shared setup and teardown docs in common/setup/ and common/teardown/, and one page per test made of a Purpose card, a Setup card linking one setup doc, numbered steps each opening with a Why callout, a Teardown card and a Next card, each test written once, with every command in an OS shell block, elevated commands wrapped in an Elevated callout, and every result written by Claude marked unverified. Use when writing manual test procedures for a project, adding or changing a feature's tests, or editing any page under a book's src/manual-testing/ directory.
---

# mdBook manual testing

This skill writes manual test procedures into a Manual Testing section of an
mdBook. Claude writes the procedures, from the project's code and what the user
says about it; the user runs them by hand and compares what they see against
the expected results.

`reference/conventions.md`, relative to this `SKILL.md`, holds the layout, page
structure and writing rules. **Read it before writing or editing any page in
the section.**

## What it builds on

The book itself comes from the mdbook-base skill, which creates it or brings
an existing one up to the base settings. They include keeping page headings,
such as every test's numbered steps, out of the sidebar, folding the nested
feature sections, publishing each `README.md` so that the pages' links to the
summaries work in the built book, and no print page.

A test page uses blocks from five other skills. Set up each one in the book
that does not have it yet, following its own `SKILL.md`:

| Skill | Used for |
| --- | --- |
| mdbook-steps | The numbered steps, and the Purpose, Setup, Teardown and Next cards. |
| mdbook-callouts | The `[!WHY]` of every step, `[!ELEVATED]` around elevated commands, and every other callout. |
| mdbook-os-shells | Every command: one `shell-all` block when it is the same on Linux, macOS and Windows, one block per OS otherwise. |
| mdbook-expected | The expected result of each step. |
| mdbook-source | Files and configuration the tester writes by hand. |

A book that uses the mdbook-runbooks theme also follows that skill's
`reference/authoring.md`, and its `runbook check` covers the test pages too.
`reference/conventions.md` says which rule wins where the two differ.

## Never run the tests

Never run a test page, a setup doc or a teardown doc. Their commands change
the machine's state: services, keys, files in the user's home directory,
settings.
The user runs them. Expected results Claude writes are worked out from the
code, and are marked unverified, as `reference/conventions.md` describes.

## Set up the section

Confirm with the user which book to use before changing anything. If the
repository has no mdBook, propose where to create one and create it only once
the user agrees.

1. Create the book, or set up an existing one, with the mdbook-base skill,
   following its `SKILL.md`. For an existing book, it shows the user which
   base settings are missing before adding them; add none they decline. If
   the user declines `use-default-preprocessors = false`, tell them that every
   link to a summary page will be broken in the built book.
2. Set up mdbook-steps, mdbook-callouts, mdbook-os-shells, mdbook-expected and
   mdbook-source in the book, skipping any it already has.
3. Agree with the user on the platforms the project is tested on: Linux, macOS,
   Windows, or some of them.
4. Read the project's code and documentation, and propose the features and the
   tests in each, in test order: one behaviour per test. Write nothing until the
   user agrees to the list.
5. Create `src/manual-testing/README.md`, each feature's directory and
   `README.md`, each group's directory and `README.md`, the setup and teardown
   docs in `common/`, and each test page, following `reference/conventions.md`.
6. Add the section to `src/SUMMARY.md`.
7. Run `mdbook build <book>`. It must exit 0. In a runbook book, also run
   `runbook check`, following the mdbook-runbooks `SKILL.md`.

## Add or change tests

1. Read `reference/conventions.md`, every time.
2. Read the code behind the behaviour under test. Every command, path, option
   and output on the page must come from the code, the project's
   documentation or the user, never from a guess. When the code does not make
   a result clear, ask the user.
3. Keep the summaries in step with the tests: a new, renamed, reordered or
   removed test or group changes the `README.md` of its directory, and a new,
   renamed, reordered or removed feature changes the section `README.md`. Both
   change `src/SUMMARY.md` and the `[!NEXT]` cards of the pages before and
   after the change, so that following Next from the section `README.md` still
   visits every page in `SUMMARY.md` order.
4. Point each test's `[!SETUP]` and `[!TEARDOWN]` at one doc each in
   `common/`, or say that none is needed. When no doc prepares exactly what a
   test needs, write a new one; never put setup or teardown steps on a test
   page.
5. When rewriting or reorganising pages that already exist, follow "Bringing
   existing pages up to these conventions" in `reference/conventions.md`:
   keep everything the tester uses, and before finishing, diff each page
   against its old version and account for every line it lost.
6. Run `mdbook build <book>`. It must exit 0. In a runbook book, also run
   `.claude/skills/mdbook-runbooks/bin/runbook check --book <book>`, which must
   exit 0 too.

When the user reports what a step actually printed, and the step did what it
should, replace the unverified expected result with it and remove the
`__unverified__` class from its block, in the same edit. When the output
shows the step failed, do not capture it: tell the user, and leave the block
as it is.

Testers may also capture output by editing pages themselves, as
`reference/conventions.md` describes. When the user says they did, or a page
changed in a way you did not make, ask which blocks they captured. Never put
the class back on a block the user captured.

## Update

Rerun `install.sh` or `install.ps1` to update the skill. Pages in a book are
not copies of anything, so they need no update. If the mdbook-base settings
change, set the book up again with that skill.
