# Runbook authoring conventions

These conventions apply to every page in a book that uses the runbook theme.
`runbook check` enforces the mechanical ones. The rest need judgment
and are your responsibility.

## Page structure

Use only sections that contain real information. A typical operational runbook:

````markdown
# Runbook title

## Purpose

The result this runbook produces, and why it matters.

## Procedure

### 1. Step title

One line saying what this step accomplishes and why it happens here.

```bash runbook-command command-local
printf 'Action\n'
```

```text expected-result
Action
```

### 2. Continue

[Next runbook title](next-runbook.md)
````

- Steps are numbered `### N.` headings, in whatever section needs them. A
  heading that does not start with a number is not a step. The mdbook-steps
  skill draws each step as a card; its `SKILL.md` has the full rules.
- The final step of a chapter that is part of a sequence is `Continue`, holding
  a link to the next chapter.
- Do not add empty prerequisites, metadata, rollback or troubleshooting
  sections to fill a template.

## Semantic code fences

The words after the fence language become HTML classes. The theme reads them.
The language always comes first.

| Class | Meaning | Copy button | Drawn by |
| --- | --- | --- | --- |
| `runbook-command` | A command the reader runs. Needs exactly one execution context class. | Yes | This theme |
| `source` | A file, lines to append to one, or a snippet the reader reproduces by hand. | Yes | mdbook-source |
| `expected-result` | Literal output the reader compares against. | No | mdbook-expected |

A fence has at most one of these classes. `__unverified__` is not one of
them: it only follows `expected-result`, to mark output worked out from the
source. See
[Non-executable blocks](#non-executable-blocks) and
[Expected output](#expected-output).

### Execution contexts

Every `runbook-command` fence carries exactly one `command-<id>` class naming
where it runs. The block renders with a coloured header showing that context's
label, so the reader can tell at a glance which machine and account a command
belongs to.

```bash runbook-command command-local
printf 'Runs on the local workstation\n'
```

The contexts are defined per book in `runbook/runbook-contexts.json`. Each has
an `id` (the class is `command-<id>`), a `label` for the header, and five
colours: `background`, `header`, `border`, `text` and `hover`. Give each
machine-and-account pair its own context and a colour distinct enough to tell
apart. After editing the file, run `runbook generate`.

Do not name the execution context in prose. There is no `**Run from:**` line.
The fence class carries it and the header displays it; a prose label duplicates
the header and drifts out of sync with it.

### Non-executable blocks

Configuration, file contents and code the reader reproduces by hand go in a
fence with the `source` class. Name the file with `path=` rather than in a
heading above the block, and add `mode=append` when the lines go at the end of
an existing file. The mdbook-source skill draws these blocks; its `SKILL.md`
has the full rules.

```ini source path=/etc/systemd/system/example.service
[Service]
ExecStart=/usr/local/libexec/example
```

Pick the fence language for syntax highlighting rather than defaulting to
`text`: `ini` for systemd units, `dotenv` for environment files, `yaml`,
`json`, `toml` and so on. Use `text` only when nothing better applies.

### Expected output

Literal output the reader compares against goes in a fence with the
`expected-result` class, directly below its command. It has no copy button,
because output is read rather than reused. The mdbook-expected skill draws it;
its `SKILL.md` has the full rules.

```text expected-result
Action
```

Prefer output captured from a real run. When a value varies between runs (a
UUID, a timestamp, a fingerprint), say so in a `[!NOTE]` before the block
rather than inventing placeholder syntax.

When the output was worked out from the source rather than captured from a
run, add the `__unverified__` class after `expected-result`. The box then
has a red marching dashed border and a header note saying so. Whoever runs the
step replaces the block's contents with exactly what the run printed and
removes the class in the same edit, never the class alone.

```text expected-result __unverified__
Action
```

Mark illustrative output, such as an example that is not what the command
prints, in a `[!NOTE]` before the block.

When the expected result is a description rather than literal output, use the
`[!EXPECTED]` callout:

```markdown
> [!EXPECTED]
>
> The service reports `active` and listens only on `127.0.0.1:19090`.
```

## Command blocks must not fail silently

A check that fails without saying why is worse than no check. The reader sees
the procedure stop and has nothing to act on.

Wrap multi-command blocks in a subshell with `set -eu`. The subshell keeps an
`exit` from closing the reader's shell, which matters most in an SSH session
that is the only way back into a machine.

```bash
(
  set -eu
  set -o pipefail

  fail() {
    printf '%sFAIL: <what this step verifies>: %s%s\n' \
      "${C_RED:-}" "$1" "${C_RESET:-}" >&2
    exit 1
  }

  STATE="$(systemctl is-active example.service || true)"
  printf '  %-38s %s\n' example.service "$STATE"
  test "$STATE" = active ||
    fail "example.service is $STATE; check journalctl -u example.service."

  printf '%sPASS: example.service is active.%s\n' "${C_GREEN:-}" "${C_RESET:-}"
)
```

- **Say what failed**, specifically: `example.service is failed`, not `check
  failed`.
- **Say what to do next**: the unit, path or command that reveals the cause.
- **End with an explicit result line**: `PASS:` when the step succeeded,
  `SKIP:` when there was nothing to do (state in a note that `SKIP` is a pass),
  `FAIL:` on the failure path.
- **Never print a credential.** Compare digests, byte counts or piped
  comparisons instead of values.
- **Make steps safe to rerun.** Create things only when absent, and verify an
  existing credential rather than replacing it.
- **Retry anything timing-dependent.** A listener checked immediately after
  `systemctl start` races, because `Type=simple` reports `active` as soon as
  the process forks. Poll with a bounded loop and report how long it waited.
- **Mind `&&` at the end of a block.** `set -e` exempts every command in an
  `&&` list except the last, so `A && fail '…'` is a valid "stop if A is true".
  But when that list is the last statement of a block, subshell or function,
  `A` failing (the success case) becomes the block's exit status, and a passing
  check reports failure. `bash -c 'set -eu; ( test 1 = 2 && echo bad ); echo after'`
  exits 1 and never prints `after`. Put an `if A; then …; fi`, or any following
  statement, between an assertion `&&` list and the end of its block. A list
  like `cd "$DIR" && make` is fine: there, a failing left side really is a
  failure.

### Terminal colours

Result lines use `C_RED`, `C_GREEN`, `C_YELLOW` and `C_RESET`, always with a
`:-` fallback so a block works in a shell that does not define them. A reader
who wants colour adds this to their shell profile:

```bash source
export C_RED=$'\033[1;31m'
export C_YELLOW=$'\033[1;33m'
export C_GREEN=$'\033[1;32m'
export C_RESET=$'\033[0m'
```

## Admonitions

| Tag | Use |
| --- | --- |
| `NOTE` | General context or useful background |
| `TIP` | An optional suggestion or easier approach |
| `IMPORTANT` | Information the reader must not overlook |
| `WARNING` | A risky condition that requires attention |
| `CAUTION` | A potentially destructive outcome or a reason to stop |
| `WHY` | Why a step is done (drawn by the mdbook-callouts skill) |
| `ELEVATED` | Commands, and their results, that need administrator or root rights (drawn by the mdbook-callouts skill) |
| `EXPECTED` | A prose expected result (drawn by the mdbook-expected skill) |
| `PURPOSE` | What a page is for (drawn by the mdbook-steps skill) |
| `SETUP` | A link to the page that prepares for this one (drawn by the mdbook-steps skill) |
| `TEARDOWN` | A link to the page that undoes the setup (drawn by the mdbook-steps skill) |
| `NEXT` | A link to the page to read after this one (drawn by the mdbook-steps skill) |

mdBook draws the first five itself; the mdbook-callouts skill restyles them to
match the others. Any other tag renders as a plain blockquote, and the checker
rejects it. Write
the tag as the first line of a blockquote, and keep the `>` marker on every
line, including blank lines and list items:

```markdown
> [!WARNING]
>
> Keep the current SSH session open.
>
> - Verify the new SSH port.
> - Verify the new login.
```

### Placement

Placement decides whether an admonition is read in time to matter.

- **Any prose that qualifies a command or a result goes before its block, in
  an admonition, never after it.** The reader reads past a block only once
  they have run or compared it, so an admonition below the block is read
  after the moment it was meant to inform.
- **Anything that changes whether the reader presses enter goes above the
  command block**: prompts for input, destructive or irreversible actions,
  commands that need administrator or root rights, and steps most readers
  should skip. Use `CAUTION` for administrator or root rights.
- **Anything that interprets the result goes above the result**: what the
  output means and when a value differs in a `NOTE`, and what to do when it
  differs or the step fails in a `WARNING`.
- **A step most readers should skip opens with a `CAUTION`** as the first thing
  under its heading, saying plainly to stop and read, with the test for whether
  the step applies.
- **Never put reassurance directly above a command block.** Next to the copy
  button, "this is safe" reads as permission. Gate first: any reassurance goes
  inside the gating admonition, after the condition that gates the command.

## Links and navigation

- Every page is listed in `src/SUMMARY.md`. A page missing from it is never
  built, so links to it break in the rendered book. The checker reports
  unlisted pages.
- mdBook checks that `SUMMARY.md` entries exist (with `create-missing = false`)
  but never checks links inside page bodies. The checker does, for inline links
  and reference definitions written on one line. It does not check `#anchor`
  fragments.

## Accuracy

- Do not invent provider dashboard paths (menu locations in a web console). If
  a path has not been verified, say so rather than documenting a guess.
- Do not present output you did not observe as captured output.
