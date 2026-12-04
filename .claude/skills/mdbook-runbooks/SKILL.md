---
name: mdbook-runbooks
description: Set up, write, edit and check mdBook runbooks that use the runbook theme — semantic command fences (runbook-command with a command-<context> class), coloured execution-context headers, copy and collapse buttons, failure-message discipline and admonition placement. Use when creating an mdBook for operational docs, adding the runbook theme to an existing book, adding or changing execution contexts, writing or editing any page in a book that has a runbook/ directory beside book.toml, or checking such a book.
---

# mdBook runbooks

This skill carries a runbook theme for mdBook and the conventions that go with
it. A book that uses it has a `runbook/` directory next to its `book.toml`:

| File | Role |
| --- | --- |
| `runbook/runbook.css` | Theme. Copied from this skill; not edited per book. |
| `runbook/runbook.js` | Page enhancements. Copied from this skill; not edited per book. |
| `runbook/runbook-contexts.json` | The book's execution contexts. Edited per book. |
| `runbook/runbook-contexts.js` | Generated from the JSON. Never edited by hand. |

Files in this skill, relative to this `SKILL.md`:

- `assets/` holds the theme files above, plus `book.toml` (the settings the
  theme adds to a book) and a starter `runbook-contexts.json`.
- `reference/authoring.md` holds the authoring conventions. **Read it before
  writing or editing any runbook page.**
- `bin/runbook` is the `generate` and `check` tool. `install.sh` puts it there;
  from the repository root it is `.claude/skills/mdbook-runbooks/bin/runbook`.

## Set up the theme in a book

Confirm with the user which book directory to use, and whether to create a new
book or convert an existing one, before changing anything.

1. **Book.** Set the book up with the mdbook-base skill first, following its
   `SKILL.md`: it creates a new book, or brings an existing one up to the base
   settings and the wide layout. Then merge in the settings from
   `assets/book.toml` and show the user the diff. Keep any `additional-css` and
   `additional-js` entries the book already has. `runbook/runbook-contexts.js`
   must come before `runbook/runbook.js`.
2. **Theme files.** Create `<book>/runbook/` and copy `runbook.css`,
   `runbook.js` and `runbook-contexts.json` into it from `assets/`.
3. **Contexts.** Agree with the user on the machines and accounts their
   commands run on, then edit `runbook/runbook-contexts.json` (see below). The
   starter file defines `local` and `agent`.
4. **Generate.** Run
   `.claude/skills/mdbook-runbooks/bin/runbook generate --book <book>`. Commit the
   generated `runbook-contexts.js`: `mdbook build` does not run `generate`, and
   `check` fails when the file is stale.
5. **Step cards, expected results, source blocks and callouts.** The theme
   draws only command blocks. Numbered steps as cards, expected-result boxes,
   source blocks and callout boxes come from the mdbook-steps, mdbook-expected,
   mdbook-source and mdbook-callouts skills. Set all four up in the same book,
   following each one's `SKILL.md`, unless the user does not want them. Pages
   that show expected output need mdbook-expected, pages that show files or
   configuration need mdbook-source, and pages that use `[!WHY]` or
   `[!ELEVATED]` need mdbook-callouts.
6. **Mermaid (optional).** If the user wants diagrams, run
   `mdbook-mermaid install <book>`. It writes its own JavaScript files and
   `book.toml` entries; do not copy Mermaid files by hand.
7. **Verify.** Run `mdbook build <book>`, then
   `.claude/skills/mdbook-runbooks/bin/runbook check --book <book>`. Both must
   exit 0.
8. **Build integration.** `check` only protects the book if it runs on every
   build. Propose adding it to the repository's build or CI next to
   `mdbook build`. Make that change only once the user agrees.

## Add or change an execution context

Each context in `runbook/runbook-contexts.json` is:

```json
{
  "id": "web-deploy",
  "label": "deploy@WEB-01",
  "colors": {
    "background": "#164b2b",
    "header": "#0d351d",
    "border": "#092c18",
    "text": "#e7f4e4",
    "hover": "#28623d"
  }
}
```

- `id` becomes the fence class `command-<id>`: lowercase letters, digits and
  single hyphens.
- `label` is shown in the block header, so it should name the machine and
  account exactly as the reader would recognise them.
- All five colours are required, as hex values. `header` is usually darker than
  `background`, `hover` lighter, and `text` must stay readable on both. Make
  each context distinct from the others at a glance; the colour is how readers
  tell where a command runs.

After any change, run `generate` and then `check`. Renaming or removing an id
breaks every fence that uses it, and `check` lists each one.

## Write or edit a runbook page

1. Read `reference/authoring.md` first, every time.
2. Follow the existing structure of the book: where the page goes, how
   `SUMMARY.md` is organised, and how chapters chain with `Continue` steps.
3. Add the page to `src/SUMMARY.md`.
4. Run `mdbook build <book>` and
   `.claude/skills/mdbook-runbooks/bin/runbook check --book <book>`.
   Report both exit statuses. Do not report a page as done while either fails.

`check` covers the mechanical rules: fence roles and contexts, links, unlisted
pages, unknown admonitions, `**Run from:**` prose, and the `book.toml` wiring.
It cannot judge whether a failure message names what to inspect, whether an
admonition sits on the right side of its command, or whether expected output
was actually observed. Review those against `reference/authoring.md` yourself
before reporting the page complete.

## Updating the theme in a book

`runbook.css` and `runbook.js` in a book are copies. When this
skill's versions change, copy them over again, then run `generate` and `check`.
Never edit the copies in a book. A change belongs in this skill, or it is lost
on the next update.

The wide layout used to be part of `runbook.css`, and is now the mdbook-base
skill. A book updated from an older copy loses it until mdbook-base is set up
in it, so set that up in the same change.

Step cards, expected results and code blocks used to be part of `runbook.js`
and `runbook.css`, and are now the mdbook-steps, mdbook-expected and
mdbook-source skills. A book updated from those older copies loses all three
until those skills are set up in it, so set them up in the same change, unless
the user does not want them.

Two fence classes also change, and `check` reports each old one left in the
book:

- Every `runbook-expected` becomes `expected-result`, as in
  ```` ```text expected-result ````. `[!EXPECTED]` callouts are unchanged.
- Every `runbook-code` becomes `source`. When the block is a file, or lines to
  append to one, add `path=` and, for appending, `mode=append`, and remove the
  heading or sentence above it that named the file, as in
  ```` ```ini source path=/etc/example.conf ````.
