---
name: mdbook-callouts
description: Add, write and edit callouts in an mdBook — mdBook's NOTE, TIP, IMPORTANT, WARNING and CAUTION admonitions, a [!WHY] callout for why a step is done, and an [!ELEVATED] callout that wraps commands needing administrator or root rights, each rendered as a box with a coloured header holding a collapse chevron, an icon and a label. Use when adding these callouts to a book, or writing or editing a page that uses admonitions, explains why a step is done, or has commands that need administrator rights or sudo.
---

# mdBook callouts

This skill draws every callout as the same kind of box as the mdbook-os-shells
and mdbook-expected blocks: a header in the callout's colour, holding a
collapse chevron, an icon and a label, above a tinted body, with a 1px outline
in the header's colour.

| Markdown | Colour | Use for |
| --- | --- | --- |
| `> [!NOTE]` | Blue | Anything to know before going on. |
| `> [!TIP]` | Green | An optional suggestion or easier approach. |
| `> [!IMPORTANT]` | Purple | Information the reader must not overlook. |
| `> [!WARNING]` | Amber | A risky condition, or what to do when something fails. |
| `> [!CAUTION]` | Red | A destructive outcome, or a reason to stop. |
| `> [!WHY]` | Brown | Why a step is done. |
| `> [!ELEVATED]` | Charcoal | Commands, and their results, that need administrator or root rights. |

The first five are mdBook's own admonitions, which need `admonitions = true`
under `[output.html]` in `book.toml`; the mdbook-base settings include it.
mdBook does not know `[!WHY]` or `[!ELEVATED]`, so without this skill they
render as plain blockquotes with the tag left in them.

Files in this skill, relative to this `SKILL.md`:

- `assets/callouts.css` — the box styles and colours.
- `assets/callouts.js` — builds the boxes.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/callouts.css` and `assets/callouts.js` into the book's
   `assets/` directory, next to its `book.toml`.
2. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   admonitions = true
   additional-css = ["assets/callouts.css"]
   additional-js = ["assets/callouts.js"]
   ```

   The order among other entries does not matter.
3. Run `mdbook build <book>`. It must exit 0.

## Write a callout

Put the tag on the first line, alone, and keep the `>` marker on every line,
including blank ones:

```markdown
> [!WHY]
>
> Disabling must not stop the agent, so `ssh` and `git` can keep using your keys.
```

The tag must be exactly one of those in the table, in capitals. Anything else,
such as `[!REASON]`, renders as a plain blockquote with the tag left in it.

### Elevated commands

`[!ELEVATED]` wraps the command blocks that need administrator rights on
Windows, or `sudo` or root on Linux and macOS, together with their expected
results, so the reader sees at a glance which commands need them:

````markdown
> [!ELEVATED]
>
> ```bash shell-linux
> sudo id -u
> ```
>
> ```text expected-result
> 0
> ```
````

- Wrap every elevated command block, and its result, in one `[!ELEVATED]` box.
  Commands that need no elevation stay outside it.
- The box says that the commands need elevation, so no other callout needs to.
  A callout inside it says only how to elevate, such as which console to open.
- Callouts can nest: a `[!NOTE]` inside an `[!ELEVATED]` box keeps its own box.
  Nest them by adding a `>` for each level.

Check every page you change in the built book before reporting it done.

## Change the colours

The boxes are set by CSS properties in `callouts.css`: `--callout-<kind>` for
each callout's header and outline, and `--callout-<kind>-background` for its
body, where `<kind>` is `note`, `tip`, `important`, `warning`, `caution`, `why`
or `elevated`; `--callout-header-text` and `--callout-text` for the header and
body text; and `--callout-radius` for the corner radius. To change them for one
book, override those properties in the book's own stylesheet rather than
editing `callouts.css`, so a later update of the skill's files does not lose
the change. Keep the header text and body text readable against their
backgrounds.

## Update a book

The CSS and JavaScript in a book are copies. When this skill's versions change,
copy them over again and rebuild. Never edit the copies in a book.
