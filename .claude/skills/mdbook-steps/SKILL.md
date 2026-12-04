---
name: mdbook-steps
description: Add, write and edit numbered steps in an mdBook — "### 1." headings, or "### S1." and "### C1." with a letter prefix, in any section of a page, each rendered as its own collapsible card with the step heading in a coloured title bar — and [!PURPOSE], [!SETUP], [!TEARDOWN] and [!NEXT] callouts, rendered as cards of the same kind, whose Setup and Teardown links open their page in a dialog. Use when adding step cards to a book, writing or editing a page with numbered steps or any ordered sequence, or when a page needs a purpose, setup, teardown or next card.
---

# mdBook step cards

This skill turns numbered steps into cards. Each `### 1.` step, in any section
of a page, renders as a card with rounded corners, a wide coloured left edge
and a 1px outline in the same colour, its heading in a title bar of that
colour, and everything up to the next step inside it, on a pale tint of that
colour. A chevron at the left of
the title bar collapses and expands the card. Every step gets the same card.

Four callouts render as cards of the same kind, each in its own colour:

| Markdown | Title | Colour | Use for |
| --- | --- | --- | --- |
| `> [!PURPOSE]` | Purpose | Olive | What a page is for. |
| `> [!SETUP]` | Setup | Teal | A link to the page that prepares for this one. |
| `> [!TEARDOWN]` | Teardown | Magenta | A link to the page that undoes the setup. |
| `> [!NEXT]` | Next | Indigo | A link to the page to read after this one. |

A link in a Setup or Teardown card opens its page in a dialog over this one,
so the reader never leaves the page. A link in a Next card navigates as usual. The dialog shows the page without
mdBook's sidebar and menu bar, and closes with its ✕ button, Escape or a click
outside it. This needs the book served over HTTP, such as with `mdbook serve`
or on a web server; opened straight from disk, the link navigates as usual.

Files in this skill, relative to this `SKILL.md`:

- `assets/steps.js` — wraps each step in a `<section class="step-card">`,
  builds the Purpose, Setup, Teardown and Next cards, the chevrons and the
  dialog.
- `assets/steps.css` — draws the cards and the dialog.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/steps.css` and `assets/steps.js` into the book's `assets/`
   directory, next to its `book.toml`.
2. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   additional-css = ["assets/steps.css"]
   additional-js = ["assets/steps.js"]
   ```

   The order among other entries does not matter.
3. Run `mdbook build <book>`. It must exit 0.

A book that uses the mdbook-runbooks theme needs this skill for its step cards;
the runbook theme does not draw them itself.

## Write steps

````markdown
## Procedure

### 1. Create the bucket

What this step does, and why it happens here.

### 2. Continue

[Next page](next-page.md)
````

- Use steps for anything the reader does or reads in order, in whatever
  section it sits: a procedure, a setup, a cleanup, an order to work through.
- Each step is a `###` heading whose text starts with a number and a full
  stop: `### 1. Title`.
- The number may follow one capital letter, such as `### S1.` for setup steps
  and `### C1.` for cleanup steps, to keep two numbered sequences on one page
  apart, in what the reader calls them and in their links.
- A `###` heading that does not start that way is not a step; it stays inside
  the card of the step before it.
- Anything between a section heading and its first step stays outside the
  cards. Use it to give the reader the context they need before the steps:
  what the section does, why, and anything that applies to every step.
- `####` and smaller headings stay inside the step's card.
- A step ends at the next step, at the next `#` or `##` heading, or at a
  Purpose, Setup, Teardown or Next card.

A page with several numbered sequences:

````markdown
## Setup

### S1. Record whether the service is running

What this step records, and why.

## Procedure

### 1. Start the service

What this step does.

## Cleanup

### C1. Stop the service if it was stopped before

What this step restores.
````

## Write a Purpose, Setup, Teardown or Next card

Put the tag on the first line, alone, and keep the `>` marker on every line,
including blank ones:

```markdown
> [!PURPOSE]
>
> `example disable` stops the service from starting at boot, but leaves it running.

> [!SETUP]
>
> [Service](../common/setup/service.md)

### 1. Disable the service

...

> [!TEARDOWN]
>
> [Service](../common/teardown/service.md)

> [!NEXT]
>
> [Enable The Service](enable-the-service.md)
```

- Only a callout at the top level of a page becomes a card; one inside a list
  or another blockquote stays a blockquote.
- The tag must be exactly `[!PURPOSE]`, `[!SETUP]`, `[!TEARDOWN]` or
  `[!NEXT]`, in capitals. Anything else renders as a plain blockquote with the tag left in
  it.

## Check a page

Open every page you change in the built book, and check that:

- each numbered step, in every section, is its own card, with its
  heading as the title bar;
- each Purpose, Setup, Teardown and Next callout is a card, with no tag left
  in it;
- nothing that belongs to a step sits outside its card; and
- nothing after a section's last step, such as the following `##` section,
  sits inside its card.

## Change the look

The cards are set by CSS properties in `steps.css`:

| Property | Default | Sets |
| --- | --- | --- |
| `--step-card-accent` | `#5a6b82` | A step card's title bar, left edge and outline. |
| `--step-card-purpose-accent` | `#5f6f1a` | The same, for a Purpose card. |
| `--step-card-setup-accent` | `#0f8b8d` | The same, for a Setup card. |
| `--step-card-teardown-accent` | `#b0287a` | The same, for a Teardown card. |
| `--step-card-next-accent` | `#3f51b5` | The same, for a Next card. |
| `--step-card-title-text` | `#ffffff` | The title bar's text and chevron. |
| `--step-card-background` | mdBook's `--bg` | The page background each card body's tint is mixed into. |
| `--step-card-tint` | `12%` | How much of the card's colour is mixed into its body. |
| `--step-card-edge` | `10px` | The width of the left edge. |
| `--step-card-radius` | `1.2rem` | The corner radius of the cards and the dialog. |
| `--step-card-margin` | `3.2rem` | The space above and below each card. |
| `--step-card-padding` | `2.4rem` | The space inside each card. |
| `--step-card-title-padding` | `1.2rem` | The space above and below the title. |

Each card's body is a pale tint of its title bar's colour, mixed into mdBook's
`--bg`, so it stays readable in every mdBook theme. Keep the title text readable against each accent colour. To change any
of these for one book, override the property in
the book's own stylesheet rather than editing `steps.css`, so a later update of
the skill's files does not lose the change.

## Update a book

The CSS and JavaScript in a book are copies. When this skill's versions change,
copy them over again and rebuild. Never edit the copies in a book.
