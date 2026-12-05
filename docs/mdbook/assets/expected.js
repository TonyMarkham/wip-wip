"use strict";

/*
 * Expected-result blocks for mdBook.
 *
 * Gives two kinds of expected result the same box: a coloured header holding a
 * collapse chevron, a tick icon and the label "Expected result", above a tinted
 * body.
 *
 * - A code block carrying the `expected-result` class: literal output the
 *   reader compares against, as in ```text expected-result.
 * - A blockquote whose first line is `[!EXPECTED]`: an expected result
 *   described in prose. mdBook does not know this tag, so it renders a plain
 *   blockquote with the tag as its first paragraph; this script removes the
 *   tag and builds the box around the rest.
 *
 * Neither gets a copy button: an expected result is read, not reused.
 *
 * An empty code block means the command prints nothing; its body shows a muted
 * "No output" in place of the output.
 *
 * A code block that also carries the `__unverified__` class holds output
 * worked out from the source rather than captured from a run, as in
 * ```text expected-result __unverified__. Its header says so, and a red
 * dashed border marches around it, until a tester replaces the output with
 * what a run printed and removes the class.
 *
 * Wrapped in a function so nothing leaks into the page's global scope.
 */
(() => {
  const CODE_CLASS = "expected-result";
  const PROSE_MARKER = "[!EXPECTED]";
  const LABEL = "Expected result";
  const NO_OUTPUT = "No output";
  const UNVERIFIED_CLASS = "__unverified__";
  const UNVERIFIED_NOTE = "Unverified: worked out from the source, not captured from a run";
  const SVG_NAMESPACE = "http://www.w3.org/2000/svg";
  // How far the marching border sits outside the box, in pixels. Must match
  // the inset of `.expected-ants` in expected.css.
  const ANTS_OUTSET = 2;

  let blockCount = 0;

  // A circled tick, drawn inline so it also shows when the book is opened
  // straight from disk.
  function createIcon() {
    const wrapper = document.createElement("span");
    wrapper.className = "expected-icon";
    wrapper.setAttribute("aria-hidden", "true");

    const svg = document.createElementNS(SVG_NAMESPACE, "svg");
    svg.setAttribute("viewBox", "0 0 16 16");
    svg.setAttribute("focusable", "false");

    const circle = document.createElementNS(SVG_NAMESPACE, "circle");
    circle.setAttribute("cx", "8");
    circle.setAttribute("cy", "8");
    circle.setAttribute("r", "7");

    const tick = document.createElementNS(SVG_NAMESPACE, "path");
    tick.setAttribute("d", "M4.6 8.3l2.2 2.2 4.6-4.8");

    svg.append(circle, tick);
    wrapper.append(svg);
    return wrapper;
  }

  function createToggle(target, container) {
    blockCount += 1;

    if (!target.id) {
      target.id = `expected-block-${blockCount}`;
    }

    const button = document.createElement("button");
    button.className = "expected-toggle";
    button.type = "button";
    button.setAttribute("aria-controls", target.id);
    button.setAttribute("aria-expanded", "true");
    button.setAttribute("aria-label", `Collapse ${LABEL.toLowerCase()}`);
    button.title = `Collapse ${LABEL.toLowerCase()}`;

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
      button.setAttribute("aria-label", `${action} ${LABEL.toLowerCase()}`);
      button.title = `${action} ${LABEL.toLowerCase()}`;
      icon.textContent = collapse ? "▸" : "▾";
    });

    return button;
  }

  // The note sits in the header, not the body, so it still shows when the
  // block is collapsed.
  function createUnverifiedNote() {
    const note = document.createElement("span");
    note.className = "expected-unverified";
    note.textContent = UNVERIFIED_NOTE;
    return note;
  }

  function createHeader(target, container, unverified) {
    const header = document.createElement("div");
    header.className = "expected-header";

    const label = document.createElement("span");
    label.className = "expected-label";
    label.textContent = LABEL;

    // The icon, label and any note wrap within this group on a narrow page,
    // so the toggle still runs the full height of the header.
    const title = document.createElement("span");
    title.className = "expected-title";
    title.append(createIcon(), label);

    if (unverified) {
      title.append(createUnverifiedNote());
    }

    header.append(createToggle(target, container), title);
    return header;
  }

  // The marching border of an unverified box: a dashed, rounded rectangle
  // just outside the box, whose dashes expected.css animates. An SVG rather
  // than a CSS border, because only an SVG stroke can be dashed, animated and
  // follow the box's rounded corners. Sized in percentages, so it follows the
  // box as it collapses, expands or wraps.
  function createAnts(container) {
    const svg = document.createElementNS(SVG_NAMESPACE, "svg");
    svg.setAttribute("class", "expected-ants");
    svg.setAttribute("aria-hidden", "true");
    svg.setAttribute("focusable", "false");

    const rect = document.createElementNS(SVG_NAMESPACE, "rect");
    rect.setAttribute("width", "100%");
    rect.setAttribute("height", "100%");

    const style = getComputedStyle(container);
    const radius = parseFloat(style.borderTopLeftRadius) || 0;
    rect.setAttribute("rx", String(radius + ANTS_OUTSET));

    svg.append(rect);
    return svg;
  }

  function initializeCodeBlocks() {
    for (const code of document.querySelectorAll(`pre > code.${CODE_CLASS}`)) {
      const pre = code.parentElement;

      if (!pre || pre.closest(".expected-container")) {
        continue;
      }

      const unverified = code.classList.contains(UNVERIFIED_CLASS);

      // An empty block: the command prints nothing.
      if (code.textContent.trim() === "") {
        const empty = document.createElement("span");
        empty.className = "expected-no-output";
        empty.textContent = NO_OUTPUT;
        code.replaceChildren(empty);
      }

      const container = document.createElement("div");
      container.className = "expected-container expected-container--code";

      if (unverified) {
        container.classList.add("expected-container--unverified");
      }

      pre.before(container);
      container.append(createHeader(pre, container, unverified), pre);

      // Added once the container is in the page, so its corner radius can be
      // read.
      if (unverified) {
        container.append(createAnts(container));
      }
    }
  }

  function initializeProseBlocks() {
    for (const quote of document.querySelectorAll("main blockquote")) {
      const marker = quote.firstElementChild;

      if (!marker || marker.textContent.trim() !== PROSE_MARKER) {
        continue;
      }

      marker.remove();

      const content = document.createElement("div");
      content.className = "expected-content";

      while (quote.firstChild) {
        content.append(quote.firstChild);
      }

      quote.className = "expected-container expected-container--prose";
      quote.append(createHeader(content, quote, false), content);
    }
  }

  try {
    initializeCodeBlocks();
    initializeProseBlocks();
  } catch (error) {
    console.error("Expected-result blocks could not be initialized.", error);
  }
})();
