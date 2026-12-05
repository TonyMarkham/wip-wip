"use strict";

/*
 * Step cards for mdBook.
 *
 * Wraps each numbered step in a <section class="step-card">, which steps.css
 * draws as a card: a title bar in the card's colour, holding a collapse
 * chevron and the step heading, above the step's content. A step is a "###"
 * heading whose text starts with a number and a full stop, optionally after a
 * capital letter: "### 1.", "### S1.", "### C1.". It can sit in any section of
 * a page.
 *
 * A blockquote whose first line is [!PURPOSE], [!SETUP], [!TEARDOWN] or
 * [!NEXT] becomes a card of the same kind, titled "Purpose", "Setup",
 * "Teardown" or "Next", each in its own colour. mdBook does not know these tags, so it renders a plain blockquote
 * with the tag as its first paragraph; this script removes the tag. A link in a
 * Setup or Teardown card opens its page in a dialog over this one, when the
 * book is served over HTTP; opened from disk, the link navigates as usual.
 *
 * A step card holds its heading and everything after it, up to the next step,
 * the next h1 or h2, or a Purpose, Setup, Teardown or Next card.
 *
 * mdBook renders a page as flat siblings inside <main>, so this only moves
 * existing elements. It can run before or after other scripts that wrap code
 * blocks or callouts: moving an element keeps its event listeners.
 */

const STEP_HEADING_PATTERN = /^[A-Z]?\d+\./;
const STEP_CARD_CLASS = "step-card";
const CALLOUT_CARDS = {
  "[!PURPOSE]": { kind: "purpose", label: "Purpose" },
  "[!SETUP]": { kind: "setup", label: "Setup" },
  "[!TEARDOWN]": { kind: "teardown", label: "Teardown" },
  "[!NEXT]": { kind: "next", label: "Next" },
};
const DIALOG_KINDS = ["setup", "teardown"];
// Set on the page shown inside the dialog, so steps.css can hide mdBook's
// sidebar, menu bar and page arrows there.
const IN_DIALOG_CLASS = "step-card-in-dialog";
const DIALOG_PARAMETER = "step-card-dialog";
const DIALOG_CLOSE_MESSAGE = "step-card-dialog-close";

let cardCount = 0;

function endsCard(node) {
  if (node.tagName === "H1" || node.tagName === "H2") {
    return true;
  }

  return node.classList.contains("step-card--callout");
}

function isStepHeading(node) {
  return node.tagName === "H3" && STEP_HEADING_PATTERN.test(node.textContent.trim());
}

// Turns each top-level [!PURPOSE], [!SETUP], [!TEARDOWN] and [!NEXT]
// blockquote into a card, with a title element in place of the tag.
function initializeCalloutCards() {
  for (const quote of document.querySelectorAll("main > blockquote")) {
    const marker = quote.firstElementChild;
    const callout = marker && CALLOUT_CARDS[marker.textContent.trim()];

    if (!callout) {
      continue;
    }

    marker.remove();

    const card = document.createElement("section");
    card.className = `${STEP_CARD_CLASS} step-card--callout step-card--${callout.kind}`;
    card.setAttribute("aria-label", callout.label);

    const title = document.createElement("p");
    title.className = "step-card-title";
    title.textContent = callout.label;

    card.append(title);

    while (quote.firstChild) {
      card.append(quote.firstChild);
    }

    quote.replaceWith(card);
  }
}

function initializeStepCards() {
  for (const main of document.querySelectorAll("main")) {
    let card = null;

    for (const node of [...main.children]) {
      if (isStepHeading(node)) {
        card = document.createElement("section");
        card.className = STEP_CARD_CLASS;

        if (node.id) {
          card.setAttribute("aria-labelledby", node.id);
        }

        node.before(card);
      } else if (endsCard(node)) {
        card = null;
      }

      if (card) {
        card.append(node);
      }
    }
  }
}

function createToggle(body, card, name) {
  const button = document.createElement("button");
  button.className = "step-card-toggle";
  button.type = "button";
  button.setAttribute("aria-controls", body.id);
  button.setAttribute("aria-expanded", "true");
  button.setAttribute("aria-label", `Collapse ${name}`);
  button.title = `Collapse ${name}`;

  const chevron = document.createElement("span");
  chevron.setAttribute("aria-hidden", "true");
  chevron.textContent = "▾";
  button.append(chevron);

  button.addEventListener("click", () => {
    const collapse = button.getAttribute("aria-expanded") === "true";
    const action = collapse ? "Expand" : "Collapse";
    body.hidden = collapse;
    card.classList.toggle("is-collapsed", collapse);
    button.setAttribute("aria-expanded", String(!collapse));
    button.setAttribute("aria-label", `${action} ${name}`);
    button.title = `${action} ${name}`;
    chevron.textContent = collapse ? "▸" : "▾";
  });

  return button;
}

// Gives every card a header, holding the chevron and its title, and a body
// holding the rest, which the chevron hides and shows.
function initializeCardHeaders() {
  for (const card of document.querySelectorAll(`main section.${STEP_CARD_CLASS}`)) {
    const title = card.firstElementChild;

    if (!title || card.querySelector(":scope > .step-card-header")) {
      continue;
    }

    cardCount += 1;

    const body = document.createElement("div");
    body.className = "step-card-body";
    body.id = `step-card-body-${cardCount}`;

    while (title.nextSibling) {
      body.append(title.nextSibling);
    }

    const header = document.createElement("div");
    header.className = "step-card-header";
    title.before(header);
    header.append(createToggle(body, card, title.textContent.trim()), title);
    card.append(body);
  }
}

// The dialog Setup and Teardown pages open in: a title bar with a close
// button, above the page in an iframe. Built on first use.
let dialog = null;

function openDialog(href, titleText) {
  if (!dialog) {
    dialog = document.createElement("dialog");
    dialog.className = "step-card-dialog";

    const header = document.createElement("div");
    header.className = "step-card-dialog-header";

    const title = document.createElement("span");
    title.className = "step-card-dialog-title";

    const close = document.createElement("button");
    close.className = "step-card-dialog-close";
    close.type = "button";
    close.setAttribute("aria-label", "Close");
    close.title = "Close";
    close.textContent = "✕";
    close.addEventListener("click", () => dialog.close());

    header.append(title, close);

    const frame = document.createElement("iframe");
    frame.className = "step-card-dialog-frame";

    dialog.append(header, frame);

    // A click on the backdrop, outside the dialog's box, closes it. Escape
    // closes it too, as for any modal <dialog>.
    dialog.addEventListener("click", (event) => {
      if (event.target === dialog) {
        dialog.close();
      }
    });

    // Unload the page when the dialog closes, so nothing keeps running in it.
    dialog.addEventListener("close", () => {
      frame.removeAttribute("src");
    });

    // Escape pressed on the dialog's own title bar or button.
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && dialog.open) {
        event.preventDefault();
        dialog.close();
      }
    });

    // Escape pressed inside the page: see markPageInDialog.
    window.addEventListener("message", (event) => {
      if (
        event.origin === location.origin &&
        event.source === frame.contentWindow &&
        event.data &&
        event.data.type === DIALOG_CLOSE_MESSAGE
      ) {
        dialog.close();
      }
    });

    document.body.append(dialog);
  }

  const url = new URL(href);
  url.searchParams.set(DIALOG_PARAMETER, "");

  dialog.querySelector(".step-card-dialog-title").textContent = titleText;
  dialog.querySelector(".step-card-dialog-frame").src = url.href;
  dialog.showModal();
}

function initializeDialogLinks() {
  // An iframe cannot load pages from disk reliably, so from disk the links
  // navigate as usual.
  if (!location.protocol.startsWith("http") || typeof HTMLDialogElement !== "function") {
    return;
  }

  for (const kind of DIALOG_KINDS) {
    const label = CALLOUT_CARDS[`[!${kind.toUpperCase()}]`].label;

    for (const link of document.querySelectorAll(`main .step-card--${kind} a[href]`)) {
      link.addEventListener("click", (event) => {
        // Let a modified click, such as one opening a new tab, do what it does.
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
          return;
        }

        event.preventDefault();
        openDialog(link.href, `${label}: ${link.textContent.trim()}`);
      });
    }
  }
}

// A page shown inside the dialog: mark it, so steps.css hides mdBook's
// sidebar, menu bar and page arrows. The dialog asks for this with a query
// parameter, so a book embedded in some other site's iframe keeps them.
function markPageInDialog() {
  if (!new URLSearchParams(location.search).has(DIALOG_PARAMETER)) {
    return;
  }

  document.documentElement.classList.add(IN_DIALOG_CLASS);
  document.documentElement.classList.remove("sidebar-visible");

  // Keys pressed inside the page go to the iframe, not to the dialog around
  // it, so pass Escape up to close the dialog.
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && window.parent !== window) {
      window.parent.postMessage({ type: DIALOG_CLOSE_MESSAGE }, location.origin);
    }
  });
}

try {
  markPageInDialog();
  initializeCalloutCards();
  initializeStepCards();
  initializeCardHeaders();
  initializeDialogLinks();
} catch (error) {
  console.error("Step cards could not be initialized.", error);
}
