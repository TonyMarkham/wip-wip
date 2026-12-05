# Manual testing conventions

These conventions apply to every page under `src/manual-testing/` in a book.

The examples follow one made-up project: `example`, a command-line tool that
installs a background service and writes a configuration file.

## What a manual test is

A manual test is a procedure a person runs by hand, comparing what they see
against expected results. It is done by hand because it changes the machine:
it starts or stops a service, writes files in the user's home directory, or
changes a setting.

Each test checks one behaviour. It passes when every expected result in it
matches what the tester sees.

## Layout

```text
src/
  SUMMARY.md
  manual-testing/
    README.md                 the summary of all the manual testing
    <feature>/
      README.md               the summary of this feature's tests
      <test>.md               one page per test
      <group>/                a group of related tests, at any depth
        README.md
        <test>.md
    common/
      setup/
        <theme>.md            a setup doc
      teardown/
        <theme>.md            a teardown doc
```

- Every feature has its own directory, even with only one test. A feature is a
  unit of behaviour as the project's users see it, not a module in the code.
- A feature can group its tests in sub-directories, at any depth. A group
  follows the same rules as a feature, and has its own `README.md`.
- No test page sits directly in `manual-testing/`.
- `common/` holds only the setup and teardown docs, and needs no `README.md`.
- Directory and file names are lowercase words joined by hyphens, such as
  `service/disable-the-service.md`.

## SUMMARY.md

`SUMMARY.md` lists the section exactly as the directories are laid out, with
the setup and teardown docs last, under entries that have no page:

```markdown
- [Manual Testing](manual-testing/README.md)
  - [Config File](manual-testing/config-file/README.md)
    - [Create The Default Config](manual-testing/config-file/create-default-config.md)
  - [Service](manual-testing/service/README.md)
    - [Disable The Service](manual-testing/service/disable-the-service.md)
    - [Enable The Service](manual-testing/service/enable-the-service.md)
  - [Common]()
    - [Setup]()
      - [Service Setup](manual-testing/common/setup/service.md)
    - [Teardown]()
      - [Service Teardown](manual-testing/common/teardown/service.md)
```

- Every page in `manual-testing/` is listed, and every listed page exists.
- Features, groups and tests are listed in the order the tester runs them.
- The link text of an entry is the page's `#` title.
- Every page except the setup and teardown docs ends with a `[!NEXT]` card
  holding one link to the page after it in this order, with that page's `#`
  title as its text: from the section `README.md` to the first feature's
  `README.md`, from a feature or group `README.md` to its first test or group,
  and from a test to the next test, group or feature. The last test links to
  the section `README.md`, with `Manual Testing` as its text.
- When a page is added, removed, renamed or moved, the `[!NEXT]` of the page
  before it changes too, and so does the moved page's own.
- The section may sit at the top level of `SUMMARY.md` or nested under another
  entry, but everything in it is nested beneath it as above.

## A test page

Every test page has this shape, and nothing else at its top level: no `##`
headings, and no prose outside the cards and steps.

````markdown
# Disable The Service

> [!PURPOSE]
>
> `example service disable` stops the service from starting at boot, but leaves it running.

> [!SETUP]
>
> [Service](../common/setup/service.md)

### 1. Disable the service

> [!WHY]
>
> Disabling must not stop the running service, so nothing using it is interrupted.

> [!ELEVATED]
>
> ```bash shell-linux
> sudo example service disable
> ```
>
> ```zsh shell-macos
> sudo example service disable
> ```
>
> ```powershell shell-windows
> example service disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the example service; it keeps running until `example service stop` stops it
> ```

### 2. Check what status reports

> [!WHY]
>
> `status` must report both facts: the service is running, and it is disabled.

```bash shell-all
example status
```

```text expected-result __unverified__
running (disabled)
```

> [!TEARDOWN]
>
> [Service](../common/teardown/service.md)

> [!NEXT]
>
> [Enable The Service](enable-the-service.md)
````

### Purpose

- `[!PURPOSE]` holds one sentence naming the one behaviour under test, as the
  user would see it. If it needs "and" to name two behaviours, it is two tests.

### Platforms

A test that applies to fewer of the section's platforms says so in an
`[!IMPORTANT]` directly after `[!PURPOSE]`: which platforms, why, and where
the other platforms go instead:

```markdown
> [!IMPORTANT]
>
> Windows only.
>
> Only Windows services have a startup type.
>
> On Linux and macOS, go straight to [Enable The Service](enable-the-service.md).
```

"Not supported" is not a reason. The platforms named are always among those in
the section `README.md`.

### Setup

`[!SETUP]` holds either one link to a setup doc in `common/setup/`, with the
doc's theme as its text, or the sentence `No setup is needed.` Never a list of
steps, and never more than one link.

### Steps

The test itself is numbered steps, `### 1.`, `### 2.` and on, following
[Steps](#steps).

### Teardown

`[!TEARDOWN]` holds either one link to a teardown doc in `common/teardown/`,
with the doc's theme as its text, or the sentence `No teardown is needed.`

### Next

`[!NEXT]` follows [SUMMARY.md](#summarymd).

## Setup and teardown docs

A setup doc prepares the machine for a test, and a teardown doc puts it back.
Test pages never contain setup or teardown steps of their own: they link to
these docs, whether one test uses a doc or a hundred.

````markdown
# Service Setup

> [!PURPOSE]
>
> Records the service's state and startup type, so the teardown can put them back.

### 1. Record the service's state

> [!WHY]
>
> The teardown puts it back, so each test leaves the service as it found it.

```bash shell-linux
...
```
````

- Each doc covers one theme, named after what it acts on, such as `service`
  or `test-key`, as `common/setup/<theme>.md` and `common/teardown/<theme>.md`.
  Their titles are `<Theme> Setup` and `<Theme> Teardown`.
- A test links one setup doc. When no doc prepares exactly what a test needs,
  write a new one for it.
- A doc is fixed: it does the same thing for every test that links it, and
  never asks the tester to substitute a value. Anything it makes has one fixed
  name, such as a single `example-test` key.
- A doc has a `[!PURPOSE]`, then steps following [Steps](#steps). It has no
  `[!SETUP]`, `[!TEARDOWN]` or `[!NEXT]`.
- A theme with nothing to undo has no teardown doc.

A setup doc:

- records the state the test changes before changing anything, with commands
  whose output the tester keeps, such as whether a service is running and how
  it starts, a copy of a file, or the value of a setting;
- never overwrites anything it cannot restore: when something from an earlier
  run is in the way, such as a backup or a test key, it stops with a message
  saying what to run first.

A teardown doc:

- restores everything the setup recorded, in the reverse order it was changed;
- can be run after a failed or abandoned test, not only after a pass;
- never deletes anything it cannot show the setup or the test created; and
- ends by confirming the machine is back as it was, such as by comparing it
  against what the setup recorded.

## Steps

These rules apply to the steps of test pages and of setup and teardown docs.

- Each step does one action, as a `###` heading starting with its number:
  `### 1. Disable the service`.
- Each step opens with a `[!WHY]` saying why it is done.
- Then, in this order: any callout about the command, the command, any callout
  about the result, and the result.
- Every sentence in a step is in a `[!WHY]`, a callout or a result. There is no
  loose prose.
- Every step whose action produces something the tester can see has an expected
  result.

### Commands and platforms

The section `README.md` names the platforms the project is tested on: Linux,
macOS and Windows, or some of them. A test is written once; only what really
differs between platforms is written per platform.

Every command is an mdbook-os-shells block, following that skill's `SKILL.md`:

- A command that is the same on Linux, macOS and Windows is one `shell-all`
  block, but only when the test applies to all three. It must behave the same,
  and print the same, in bash, zsh and PowerShell.
- Every other command gets one block per platform the test applies to,
  `shell-linux`, `shell-macos` and `shell-windows`, in that order. A command
  that is the same on two platforms is repeated in each one's block.
- A step that leaves out one of the test's platforms says why, in a `[!NOTE]`
  where that platform's block would be.
- Files and configuration the tester writes by hand use mdbook-source blocks.

### Elevated commands

Every command that needs administrator rights on Windows, or `sudo` or root on
Linux and macOS, is wrapped in an `[!ELEVATED]` box, together with its expected
result, following the mdbook-callouts `SKILL.md`.

- One `[!ELEVATED]` box holds all of a step's elevated commands and their
  results. Commands that need no elevation stay outside it.
- The box says the commands need elevation, so no other callout does. A callout
  inside it says only how to elevate, such as which console to open.

### Callouts

- Every sentence in a callout is its own line in the built book. Put a blank
  `>` line between sentences, so that no two sentences form a paragraph.
- Anything that qualifies a command or a result goes in a callout directly
  before it, never after: `[!NOTE]` for anything to know first, `[!WARNING]`
  for what to do when it fails or differs, `[!CAUTION]` for a step that is
  destructive or hard to undo.

## Expected results

Expected results use the mdbook-expected blocks: an `expected-result` code
block for literal output, and an `[!EXPECTED]` callout for a result described
in prose.

- Claude never runs a test, so every literal result it writes carries the
  `__unverified__` class, as in ```` ```text expected-result __unverified__ ````.
  The box then has a marching red border and a header note saying so, so no
  prose does.
- When a step did what it should, the tester replaces the block's contents with
  exactly what the run printed and removes the class, in the same edit, or
  reports the output to Claude, who does. The class is never removed alone.
- Output from a run where the step failed is never captured: the tester reports
  the failure, and the block keeps its class.
- Captured output is never replaced, and never given the class again.
- When a command prints nothing, its result is an empty block, which renders
  as a muted "No output". Never describe it in words, such as "Nothing is
  printed." Anything that qualifies it, such as a line printed only in some
  cases, goes in a callout before it:

  ````markdown
  > [!NOTE]
  >
  > If there is no record, a `WARNING:` line says so.

  ```text expected-result __unverified__
  ```
  ````
- When output contains a value that varies between runs or machines, such as a
  fingerprint, a path or a time, the result is an `[!EXPECTED]` callout that
  describes it. Never invent a value, and never use placeholder syntax.
- When a step can show one of several results depending on the machine, each
  result has its own block, with a line directly above it saying when it
  applies, such as "If step 1 printed `backed-up`:".
- An expected result is never vague. "It works" or "No errors" is not one; name
  the output, file, permission or state to look for.

## The section README.md

`manual-testing/README.md` summarises the testing, not the project:

````markdown
# Manual Testing

> [!PURPOSE]
>
> These tests check `example`'s commands by hand, because each one changes the machine.

## Platforms

Linux, macOS and Windows.

## Before You Start

What every test needs, and the warning that the tests change the machine.

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [Config File](config-file/README.md) | Creating the default configuration file. | All |
| [Service](service/README.md) | Disabling and enabling the service. | All |

> [!NEXT]
>
> [Config File](config-file/README.md)
````

- Platforms names the platforms, and nothing else.
- Before You Start lists what every test needs, such as the build under test,
  accounts and privileges, and anything the tester runs first as `### 1.`
  steps following [Steps](#steps). It tells the tester what a result with a
  marching red border means and what to do with it.
- The Features table lists every feature in test order. Its Platforms column
  says `All`, or the platforms the feature's tests cover between them,
  followed by each test that applies to fewer, such as
  `All; Set The Startup Type is Windows only`.

## A feature or group README.md

`<feature>/README.md` summarises the testing of one feature, and a group's
`README.md` the testing of that group:

````markdown
# Service

> [!PURPOSE]
>
> These tests check that the service can be disabled and enabled without stopping it.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [Disable The Service](disable-the-service.md) | The service stops starting at boot but keeps running. | All |
| [Enable The Service](enable-the-service.md) | The service starts at boot again. | All |

> [!NEXT]
>
> [Disable The Service](disable-the-service.md)
````

- The Tests table lists every test and group directly in the directory, in run
  order. A group's row links to its `README.md`.
- Its Platforms column says `All`, or the platforms the test applies to and, in
  a few words, why.

## Links

The tester reads the built book, so every link must work there. The
mdbook-base settings publish each `README.md` as `README.html`, and a link to a
`README.md` as a link to that page.

- A link to a summary page names its `README.md`, such as
  `config-file/README.md` or `../README.md#before-you-start`.
- A link to any other page names its file, such as `enable-the-service.md`.
- A link never names a directory alone, such as `config-file/`: the built book
  has no page there.
- An `#anchor` is the id mdBook gives the heading: lowercase, spaces as hyphens,
  other punctuation dropped.

These links work only with the mdbook-base settings
`use-default-preprocessors = false` and `[preprocessor.links]`. A book without
them is set up with the mdbook-base skill first; the links are not changed to
work around it.

## Writing style

- Write to the tester in the second person, in plain words.
- Name exact commands, paths, settings and output. Never "check the config";
  say which file and which line.
- In prose, every command, option, path, key and piece of output is in inline
  code, so smart punctuation never changes what the tester copies.
- Do not explain how the project implements a behaviour. A page says what to do
  and what to see.
- Every command, option, path and output comes from the project's code or
  documentation, from the user, or is a standard operating-system command.
- Never invent behaviour. When the code does not settle a result, ask the user.

## Bringing existing pages up to these conventions

When existing pages are rewritten to follow these conventions, the rewrite
moves and reshapes what is there. It never loses what the tester needs.

- Keep every command, expected result, callout, file and link the tester uses,
  unless a rule here removes it. If a rule seems to remove something the tester
  needs, ask the user.
- Setup and cleanup steps on test pages move into setup and teardown docs in
  `common/`, one per theme, and the pages link to them.
- A `## Purpose` section becomes a `[!PURPOSE]` card, and a Next step becomes a
  `[!NEXT]` card.
- An expected result with the old `__reconstructed__` class gets
  `__unverified__` instead.
- Keep output the tester captured exactly as it is.
- Before reporting the rewrite done, compare each page with its version before
  the change, such as with `git diff`, and account for every line removed:
  each was removed by a rule here, moved to where it now is, or removed with the
  user's agreement.

## In a book that uses the mdbook-runbooks theme

A runbook book's pages also follow the mdbook-runbooks `reference/authoring.md`.
Where the two differ, these conventions decide for pages under
`src/manual-testing/`:

- Commands are mdbook-os-shells blocks, including `shell-all`, never
  `runbook-command` blocks. They carry no execution context: their header
  already says where they run, which is the tester's own machine.
- Every page ends with the `[!NEXT]` card, in place of the `Continue` step of
  `authoring.md`. Do not add a `Continue` step as well.
- The `PASS:` and `FAIL:` lines of `authoring.md` are not required, but a
  command that wraps several actions in a script follows its rules on failing
  loudly.

Everything else in `authoring.md` applies as written, and `runbook check` must
pass.
