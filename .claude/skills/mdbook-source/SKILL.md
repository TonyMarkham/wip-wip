---
name: mdbook-source
description: Add, write and edit source blocks in an mdBook — file contents, lines to append to a file, and code snippets, in code blocks marked with the source class and an optional path= and mode=append, each rendered with a header holding a collapse chevron, an icon, the file path and a copy button, above syntax-highlighted code. Use when adding these blocks to a book, or writing or editing a page that shows a file, configuration, or code the reader reproduces by hand.
---

# mdBook source blocks

This skill adds a code block for source the reader reproduces by hand: a whole
file, lines to append to a file, or a snippet. Each renders with a header
holding a collapse chevron, an icon, a label and a copy button, above code that
keeps mdBook's syntax highlighting.

| Fence | Header |
| --- | --- |
| ```` ```ini source path=/etc/example.conf ```` | Teal, file icon, the path |
| ```` ```bash source path=~/.bashrc mode=append ```` | Lavender, file-plus icon, "APPEND TO" and the path |
| ```` ```rust source ```` | Teal, code icon, "SOURCE" |

Files in this skill, relative to this `SKILL.md`:

- `assets/source.css` — the block styles and colours.
- `assets/source.js` — builds the headers.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/source.css` and `assets/source.js` into the book's `assets/`
   directory, next to its `book.toml`.
2. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   additional-css = ["assets/source.css"]
   additional-js = ["assets/source.js"]
   ```

   The order among other entries does not matter.
3. Run `mdbook build <book>`. It must exit 0.

A book that uses the mdbook-runbooks theme needs this skill for its source
blocks; the runbook theme does not draw them itself.

## Write a source block

Put the fence language first, then the `source` class, then any options:

````markdown
```ini source path=/etc/systemd/system/example.service
[Service]
ExecStart=/usr/local/bin/example
```

```bash source path=/home/deploy/.bashrc mode=append
export C_GREEN=$'\033[1;32m'
```
````

- `path=` names the file. Use it whenever the block is a file or part of one,
  instead of naming the file in a heading or a sentence above the block.
- `mode=append` means the lines go at the end of the file, which already
  exists. It needs a `path=`. Without it, the block is the whole file.
- A block with no `path=` is a snippet: code that does not belong to one file.
- Choose the fence language for syntax highlighting: `ini` for systemd units,
  `bash` for shell files, `yaml`, `json`, `toml` and so on. Use `text` only
  when nothing better applies.
- Commands the reader runs and output they compare against do not go in a
  source block.

mdBook turns each word after the fence language into a class, so a path cannot
contain spaces or commas. For such a file, leave out `path=` and name the file
in the sentence above the block.

A block with an unknown mode, such as `mode=prepend`, more than one `path=` or
`mode=`, or `mode=append` without a path, renders with a red header naming the
problem. Check every page you change in the built book before reporting it
done.

## Change the colours

The colours are CSS properties in `source.css`:

- `--source-file-header`, `-header-text`, `-border` and `-hover` for whole
  files and snippets.
- `--source-append-header`, `-header-text`, `-border` and `-hover` for lines
  to append.
- `--source-background` for the code body. It follows the mdBook theme: light
  by default, dark under `coal`, `navy` and `ayu`.
- `--source-radius` for the corner radius.

To change them for one book, override those properties in the book's own
stylesheet rather than editing `source.css`, so a later update of the skill's
files does not lose the change. Keep the header text readable against its
background.

## Update a book

The CSS and JavaScript in a book are copies. When this skill's versions change,
copy them over again and rebuild. Never edit the copies in a book.
