---
name: mdbook-os-shells
description: Add, write and edit cross-platform shell code blocks in an mdBook — Linux, macOS and Windows blocks marked with a shell-linux, shell-macos or shell-windows class, and shell-all for a command that is the same on all three, each rendered with a coloured header holding a collapse chevron, the OS icon (all three for shell-all), a label and a copy button. Use when adding these blocks to a book, or writing or editing a page that shows the same command for different operating systems.
---

# mdBook OS shell blocks

This skill adds four code block types to an mdBook: one per operating system,
and one for a command that is the same on all three. Each renders with a
coloured header: a collapse chevron, the OS icon, a label and a copy button.

| Fence | Header |
| --- | --- |
| ```` ```bash shell-linux ```` | Linux icon, "LINUX" |
| ```` ```zsh shell-macos ```` | Apple icon, "MACOS" |
| ```` ```powershell shell-windows ```` | Windows icon, "WINDOWS" |
| ```` ```bash shell-all ```` | All three icons, "ALL PLATFORMS", in maroon |

Files in this skill, relative to this `SKILL.md`:

- `assets/os-shells.css` — the block styles and the colour for each OS.
- `assets/os-shells.js` — builds the headers, and fetches the icons into them.
- `assets/icons/linux.svg`, `macos.svg`, `windows.svg` — the OS icons.
- `assets/highlight.js` — mdBook 0.5's own highlighter, Highlight.js 10.1.1,
  with the PowerShell language added. mdBook's built-in copy has no PowerShell,
  so without this every `powershell` block logs a console warning.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/os-shells.css` and `assets/os-shells.js` into the book's
   `assets/` directory, next to its `book.toml`.
2. Copy the three files in `assets/icons/` into the book's
   `src/assets/os-shells/` directory. They must be under `src/`: mdBook only
   publishes files from there, plus the CSS and JavaScript `book.toml` lists.
   They are then published in `assets/os-shells/`, next to the script, which is
   where the script looks for them.
3. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   additional-css = ["assets/os-shells.css"]
   additional-js = ["assets/os-shells.js"]
   ```

4. Copy `assets/highlight.js` to the book's `theme/highlight.js`. mdBook uses a
   file there in place of its built-in highlighter. If the book already has a
   `theme/highlight.js`, do not overwrite it: tell the user, because the
   PowerShell language at the end of `assets/highlight.js` would have to be
   added to theirs instead.
5. Run `mdbook build <book>`. It must exit 0.

The script fetches the icons, so they only appear when the book is served over
HTTP (`mdbook serve`, GitHub Pages or any web server). A book opened straight
from disk shows the blocks without icons.

## Write a shell block

- The fence language comes first, then exactly one shell class:
  `shell-linux`, `shell-macos`, `shell-windows` or `shell-all`.
- Use the standard language for the shell: `bash` for Linux, `zsh` or `bash`
  for macOS, and `powershell` for Windows. For `shell-all`, the language only
  sets the highlighting; `bash` is usual.
- When a command differs between operating systems, give one block per OS, in
  the order Linux, macOS, Windows, and leave out any OS the step does not
  apply to.
- When a command is exactly the same on Linux, macOS and Windows, give one
  `shell-all` block instead of three identical ones. It must also behave the
  same, and print the same, in bash, zsh and PowerShell: a glob, a quote or a
  `$variable` often does not. Use it only when the step applies to all three;
  when it applies to two, give their two blocks.
- Only commands go in a shell block. Expected output goes in an
  `expected-result` block from the mdbook-expected skill, and file contents in
  a `source` block from the mdbook-source skill.
- Any prose that qualifies a command goes before its block, in an
  admonition, never after it. A reader reads past a block only once they have
  run it. Use `[!CAUTION]` when the command needs administrator or root
  rights, or is destructive or hard to undo; `[!WARNING]` for what to do when
  it fails; and `[!NOTE]` for anything else to know before running it.

A block with an unknown shell class, such as `shell-mac`, or with more than one,
renders with a red header naming the problem. Check every page you change in the
built book before reporting it done.

## Change the colours

Each block type has six colours, set as CSS properties in `os-shells.css`:
`--os-shell-<os>-header` and `-header-text` for the header,
`-background` and `-text` for the code body, `-border` for the outline and
`-hover` for the header buttons on hover, where `<os>` is `linux`, `macos`,
`windows` or `all`. `--os-shell-radius` sets the corner radius of every block. To change
them for one book, override
those properties in the book's own stylesheet rather than editing
`os-shells.css`, so a later update of the skill's files does not lose the change.

## Update a book

The CSS, JavaScript, icon and highlighter files in a book are copies. When this
skill's versions change, copy them over again and rebuild. Never edit the copies
in a book.

`theme/highlight.js` is tied to the Highlight.js version mdBook bundles. If a
future mdBook bundles a different version, rebuild `assets/highlight.js` from
that version's `highlight.js` plus its PowerShell language module.

## Licence

The OS icons are from Font Awesome Free 6.7.2, licensed CC BY 4.0. Each `.svg`
file carries its attribution comment; keep it. `highlight.js` is Highlight.js,
licensed BSD-3-Clause, and keeps its licence header.
