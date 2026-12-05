"use strict";

/*
 * Source blocks for mdBook.
 *
 * Gives every code block carrying the `source` class a header with a collapse
 * chevron, an icon, a label and a copy button. The words after `source` in the
 * fence decide what the header says:
 *
 *   ```ini source path=/etc/example.conf               a whole file, in teal
 *   ```bash source path=~/.bashrc mode=append          lines to append, in lavender
 *   ```rust source                                     a snippet, labelled "Source"
 *
 * mdBook turns each word after the fence language into a class, so `path=` and
 * `mode=` arrive as classes on the <code> element. A path therefore cannot
 * contain spaces or commas. A block with an unknown mode, more than one path or
 * mode, or `mode=append` without a path gets a red header naming the problem.
 *
 * The body keeps mdBook's syntax highlighting.
 *
 * Wrapped in a function so nothing leaks into the page's global scope.
 */
(() => {
  const SOURCE_CLASS = "source";
  const PATH_PREFIX = "path=";
  const MODE_PREFIX = "mode=";
  const APPEND_MODE = "append";
  const SVG_NAMESPACE = "http://www.w3.org/2000/svg";

  // Each icon is a list of path data drawn as 1.5px strokes in a 16px box.
  const ICONS = {
    file: ["M4 1.5h5l3.5 3.5v9.5h-8.5z", "M9 1.5v3.5h3.5"],
    append: ["M4 1.5h5l3.5 3.5v9.5h-8.5z", "M9 1.5v3.5h3.5", "M8.25 8v4.5", "M6 10.25h4.5"],
    snippet: ["M5.5 4.5 2 8l3.5 3.5", "M10.5 4.5 14 8l-3.5 3.5"],
  };

  let blockCount = 0;

  // Drawn inline so the icons also show when the book is opened from disk.
  function createIcon(kind) {
    const wrapper = document.createElement("span");
    wrapper.className = "source-icon";
    wrapper.setAttribute("aria-hidden", "true");

    const svg = document.createElementNS(SVG_NAMESPACE, "svg");
    svg.setAttribute("viewBox", "0 0 16 16");
    svg.setAttribute("focusable", "false");

    for (const data of ICONS[kind]) {
      const path = document.createElementNS(SVG_NAMESPACE, "path");
      path.setAttribute("d", data);
      svg.append(path);
    }

    wrapper.append(svg);
    return wrapper;
  }

  function createToggle(target, description, container) {
    blockCount += 1;

    if (!target.id) {
      target.id = `source-block-${blockCount}`;
    }

    const button = document.createElement("button");
    button.className = "source-toggle";
    button.type = "button";
    button.setAttribute("aria-controls", target.id);
    button.setAttribute("aria-expanded", "true");
    button.setAttribute("aria-label", `Collapse ${description}`);
    button.title = `Collapse ${description}`;

    const icon = document.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.textContent = "▾";
    button.append(icon);

    button.addEventListener("click", () => {
      const collapse = button.getAttribute("aria-expanded") === "true";
      const action = collapse ? "Expand" : "Collapse";
      target.hidden = collapse;
      container.classList.toggle("is-collapsed", collapse);
      button.setAttribute("aria-expanded", String(!collapse));
      button.setAttribute("aria-label", `${action} ${description}`);
      button.title = `${action} ${description}`;
      icon.textContent = collapse ? "▸" : "▾";
    });

    return button;
  }

  // Tries the Clipboard API first. When it is missing or refused, as it is in
  // a frame without clipboard permission, falls back to a hidden textarea.
  async function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(text);
        return;
      } catch {
        // Fall through to the textarea method.
      }
    }

    const helper = document.createElement("textarea");
    helper.value = text;
    helper.setAttribute("aria-hidden", "true");
    helper.style.position = "fixed";
    helper.style.opacity = "0";
    document.body.append(helper);
    helper.select();

    try {
      if (!document.execCommand("copy")) {
        throw new Error("The browser rejected the copy command.");
      }
    } finally {
      helper.remove();
    }
  }

  function createCopyButton(code) {
    const button = document.createElement("button");
    button.className = "source-copy";
    button.type = "button";

    const icon = document.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.textContent = "⧉";

    const label = document.createElement("span");
    label.setAttribute("aria-live", "polite");
    label.textContent = "Copy";
    button.append(icon, label);

    button.addEventListener("click", async () => {
      button.disabled = true;

      try {
        await copyText(code.textContent.replace(/\n$/, ""));
        label.textContent = "Copied";
      } catch (error) {
        label.textContent = "Copy failed";
        console.error("The source could not be copied.", error);
      } finally {
        button.disabled = false;
        window.setTimeout(() => {
          label.textContent = "Copy";
        }, 2000);
      }
    });

    return button;
  }

  // Reads path= and mode= from the block's classes. Returns the kind of block
  // and its path, or an error naming what is wrong.
  function resolveBlock(code) {
    const classes = [...code.classList];
    const paths = classes.filter((name) => name.startsWith(PATH_PREFIX));
    const modes = classes.filter((name) => name.startsWith(MODE_PREFIX));

    if (paths.length > 1) {
      return { error: "More than one path" };
    }
    if (modes.length > 1) {
      return { error: "More than one mode" };
    }

    const path = paths.length ? paths[0].slice(PATH_PREFIX.length) : null;
    const mode = modes.length ? modes[0].slice(MODE_PREFIX.length) : null;

    if (path === "") {
      return { error: "Empty path" };
    }
    if (mode !== null && mode !== APPEND_MODE) {
      return { error: `Unknown mode: ${mode}` };
    }
    if (mode === APPEND_MODE && path === null) {
      return { error: "Append needs a path" };
    }

    if (mode === APPEND_MODE) {
      return { kind: "append", path };
    }
    return path === null ? { kind: "snippet" } : { kind: "file", path };
  }

  function createLabel(block) {
    const label = document.createElement("span");
    label.className = "source-label";

    if (block.error) {
      label.classList.add("source-label--error");
      label.textContent = block.error;
      return label;
    }

    if (block.kind === "snippet") {
      label.classList.add("source-label--caps");
      label.textContent = "Source";
      return label;
    }

    if (block.kind === "append") {
      const mode = document.createElement("span");
      mode.className = "source-mode";
      mode.textContent = "Append to";
      label.append(mode);
    }

    const path = document.createElement("span");
    path.className = "source-path";
    path.textContent = block.path;
    label.append(path);
    return label;
  }

  function describe(block) {
    if (block.error) {
      return "source block";
    }
    if (block.kind === "append") {
      return `lines to append to ${block.path}`;
    }
    return block.kind === "file" ? block.path : "source block";
  }

  function initializeSourceBlocks() {
    for (const code of document.querySelectorAll(`pre > code.${SOURCE_CLASS}`)) {
      const pre = code.parentElement;

      if (!pre || pre.closest(".source-container")) {
        continue;
      }

      const block = resolveBlock(code);
      const container = document.createElement("div");
      container.className = `source-container source-container--${block.error ? "invalid" : block.kind}`;

      const header = document.createElement("div");
      header.className = "source-header";

      const heading = document.createElement("div");
      heading.className = "source-heading";
      heading.append(createToggle(pre, describe(block), container));
      if (!block.error) {
        heading.append(createIcon(block.kind));
      }
      heading.append(createLabel(block));

      header.append(heading, createCopyButton(code));
      pre.before(container);
      container.append(header, pre);
    }
  }

  try {
    initializeSourceBlocks();
  } catch (error) {
    console.error("Source blocks could not be initialized.", error);
  }
})();
