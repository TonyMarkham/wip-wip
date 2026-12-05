"use strict";

/*
 * Runbook enhancements for mdBook.
 *
 * - Gives every `runbook-command` block a header naming its execution context,
 *   coloured from that context's definition, plus copy and collapse buttons.
 *
 * Execution contexts come from window.RUNBOOK_CONTEXTS, which runbook-contexts.js
 * defines. That file is generated from runbook-contexts.json by
 * `runbook generate`, and must be listed before this file in `additional-js`.
 */

const CONTEXT_CLASS_PREFIX = "command-";
const CONTEXT_COLOR_KEYS = ["background", "header", "border", "text", "hover"];

let collapsibleBlockCount = 0;

function loadContexts() {
  const definitions = window.RUNBOOK_CONTEXTS;

  if (!Array.isArray(definitions)) {
    console.error(
      "Runbook execution contexts are not loaded. List runbook-contexts.js " +
        "before runbook.js in book.toml additional-js.",
    );
    return null;
  }

  return new Map(definitions.map((context) => [CONTEXT_CLASS_PREFIX + context.id, context]));
}

function createCollapseButton(target, label, container) {
  collapsibleBlockCount += 1;

  if (!target.id) {
    target.id = `runbook-collapsible-${collapsibleBlockCount}`;
  }

  const button = document.createElement("button");
  button.className = "runbook-block-toggle";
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

function createHeader(labelText, target, container, copyButton = null) {
  const header = document.createElement("div");
  header.className = "runbook-block-header";

  const heading = document.createElement("div");
  heading.className = "runbook-block-heading";

  const label = document.createElement("span");
  label.className = "runbook-block-label";
  label.textContent = labelText;

  heading.append(createCollapseButton(target, labelText, container), label);
  header.append(heading);

  if (copyButton) {
    header.append(copyButton);
  }

  return header;
}

// Tries the Clipboard API first. When it is missing or refused, as it is in a
// frame without clipboard permission, falls back to a hidden textarea.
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
  button.className = "runbook-copy";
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

// Returns the context definition, or an error label when the block has no
// context, an unknown one, or more than one. Never guesses between several.
function resolveContext(code, contexts) {
  const classes = [...code.classList].filter((name) => name.startsWith(CONTEXT_CLASS_PREFIX));

  if (contexts === null) {
    return { error: "Execution contexts not loaded" };
  }

  if (classes.length === 0) {
    return { error: "Execution context missing" };
  }

  if (classes.length > 1) {
    return { error: `More than one execution context: ${classes.join(", ")}` };
  }

  const context = contexts.get(classes[0]);
  return context ? { context } : { error: `Unknown execution context: ${classes[0]}` };
}

function initializeCommands(contexts) {
  for (const code of document.querySelectorAll("pre > code.runbook-command")) {
    const pre = code.parentElement;

    if (!pre || pre.closest(".runbook-command-container")) {
      continue;
    }

    const { context, error } = resolveContext(code, contexts);
    const container = document.createElement("div");
    container.className = "runbook-command-container";

    if (context) {
      container.classList.add(`runbook-command-container--${context.id}`);

      for (const key of CONTEXT_COLOR_KEYS) {
        const value = context.colors?.[key];

        if (value) {
          container.style.setProperty(`--runbook-context-${key}`, value);
        }
      }
    } else {
      container.classList.add("runbook-command-container--invalid");
    }

    pre.classList.add("runbook-console");
    pre.before(container);
    container.append(
      createHeader(context ? context.label : error, pre, container, createCopyButton(code)),
      pre,
    );
  }
}

try {
  initializeCommands(loadContexts());
} catch (error) {
  console.error("Runbook enhancements could not be initialized.", error);
}
