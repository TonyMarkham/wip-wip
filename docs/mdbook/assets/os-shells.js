"use strict";

/*
 * Cross-platform shell code blocks for mdBook.
 *
 * Gives every code block carrying `shell-linux`, `shell-macos`,
 * `shell-windows` or `shell-all` a coloured header: collapse chevron, OS
 * icon, label and copy button. `shell-all` is for a command that is the same
 * on all three, and shows all three icons. A block with an unknown `shell-*`
 * class, or more than one, gets a red header naming the problem instead.
 *
 * The icons are standalone SVG files in an `os-shells/` directory next to
 * this script in the built book, which is `src/assets/os-shells/` in the book
 * source. Each file is fetched once and injected into every header that uses
 * it. Fetching needs the book served over HTTP; opened straight from disk,
 * the headers render without icons.
 *
 * Wrapped in a function so nothing leaks into the page's global scope.
 */
(() => {
  const SHELL_CLASS_PREFIX = "shell-";
  const ICON_DIRECTORY = "os-shells/";

  const SHELLS = {
    "shell-linux": { id: "linux", label: "Linux", icons: ["linux"] },
    "shell-macos": { id: "macos", label: "macOS", icons: ["macos"] },
    "shell-windows": { id: "windows", label: "Windows", icons: ["windows"] },
    "shell-all": { id: "all", label: "All platforms", icons: ["linux", "macos", "windows"] },
  };

  // Read now: document.currentScript is only set while the script first runs.
  const SCRIPT_URL = document.currentScript ? document.currentScript.src : document.baseURI;
  const iconRequests = new Map();
  let blockCount = 0;

  // Fetches and parses one icon file, once per page. Resolves to an <svg>
  // element, or to null when the file cannot be loaded.
  function loadIcon(id) {
    if (!iconRequests.has(id)) {
      const url = new URL(`${ICON_DIRECTORY}${id}.svg`, SCRIPT_URL);
      const request = fetch(url)
        .then((response) => {
          if (!response.ok) {
            throw new Error(`HTTP ${response.status}`);
          }
          return response.text();
        })
        .then((text) => {
          const svg = new DOMParser().parseFromString(text, "image/svg+xml").documentElement;
          if (svg.nodeName !== "svg") {
            throw new Error("the file is not an SVG document");
          }
          return svg;
        })
        .catch((error) => {
          console.warn(`Shell icon ${url} could not be loaded.`, error);
          return null;
        });
      iconRequests.set(id, request);
    }

    return iconRequests.get(id);
  }

  // Returns the icon slots at once, one per icon in the shell's order, and
  // fills each when its SVG arrives.
  function createIcon(shell) {
    const wrapper = document.createElement("span");
    wrapper.className = "os-shell-icon";
    wrapper.setAttribute("aria-hidden", "true");

    for (const id of shell.icons) {
      const slot = document.createElement("span");
      slot.className = "os-shell-icon-slot";
      wrapper.append(slot);

      loadIcon(id).then((svg) => {
        if (svg) {
          const icon = document.importNode(svg, true);
          icon.setAttribute("focusable", "false");
          slot.append(icon);
        }
      });
    }

    return wrapper;
  }

  function createToggle(target, label, container) {
    blockCount += 1;

    if (!target.id) {
      target.id = `os-shell-block-${blockCount}`;
    }

    const button = document.createElement("button");
    button.className = "os-shell-toggle";
    button.type = "button";
    button.setAttribute("aria-controls", target.id);
    button.setAttribute("aria-expanded", "true");
    button.setAttribute("aria-label", `Collapse ${label}`);
    button.title = `Collapse ${label}`;

    const icon = document.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.textContent = "▾";
    button.append(icon);

    button.addEventListener("click", () => {
      const collapse = button.getAttribute("aria-expanded") === "true";
      target.hidden = collapse;
      container.classList.toggle("is-collapsed", collapse);
      button.setAttribute("aria-expanded", String(!collapse));
      button.setAttribute("aria-label", `${collapse ? "Expand" : "Collapse"} ${label}`);
      button.title = `${collapse ? "Expand" : "Collapse"} ${label}`;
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
    button.className = "os-shell-copy";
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
        console.error("The command could not be copied.", error);
      } finally {
        button.disabled = false;
        window.setTimeout(() => {
          label.textContent = "Copy";
        }, 2000);
      }
    });

    return button;
  }

  // Returns the shell definition, or an error label when the block has an
  // unknown shell class or more than one.
  function resolveShell(code) {
    const classes = [...code.classList].filter((name) => name.startsWith(SHELL_CLASS_PREFIX));

    if (classes.length > 1) {
      return { error: `More than one shell: ${classes.join(", ")}` };
    }

    const shell = SHELLS[classes[0]];
    return shell ? { shell } : { error: `Unknown shell: ${classes[0]}` };
  }

  function initializeShellBlocks() {
    for (const code of document.querySelectorAll("pre > code")) {
      if (![...code.classList].some((name) => name.startsWith(SHELL_CLASS_PREFIX))) {
        continue;
      }

      const pre = code.parentElement;
      if (!pre || pre.closest(".os-shell-container")) {
        continue;
      }

      const { shell, error } = resolveShell(code);
      const label = shell ? shell.label : error;

      const container = document.createElement("div");
      container.className = `os-shell-container os-shell-container--${shell ? shell.id : "invalid"}`;

      const header = document.createElement("div");
      header.className = "os-shell-header";

      const heading = document.createElement("div");
      heading.className = "os-shell-heading";
      heading.append(createToggle(pre, label, container));
      if (shell) {
        heading.append(createIcon(shell));
      }

      const labelElement = document.createElement("span");
      labelElement.className = "os-shell-label";
      labelElement.textContent = label;
      heading.append(labelElement);

      header.append(heading, createCopyButton(code));

      pre.before(container);
      container.append(header, pre);
    }
  }

  try {
    initializeShellBlocks();
  } catch (error) {
    console.error("Shell block enhancements could not be initialized.", error);
  }
})();
