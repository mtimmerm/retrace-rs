/*
 * Reports the Web Awesome events that widgets report, but that Dioxus can't read,
 * through the presenter's DOM event channel: `window._RETRACE_REPORT(element, name,
 * value)`, where `element` is the HTML element of a Retrace element, which has its
 * `data-retrace-id` attribute.  The widgets' mappings handle the names reported here.
 */

/** Report `name`, with `value`, for `element`, once the channel is open. */
function report(element, name, value) {
  window._RETRACE_REPORT?.(element, name, value);
}

/*
 * An accordion reports the user expanding or collapsing one of its items with
 * `wa-expand` or `wa-collapse`, on the accordion, with the item in `detail.item`: the
 * item reports `expanded`.  The events don't bubble, so they are caught on their way
 * down to the accordion.
 */
for (const type of ["wa-expand", "wa-collapse"]) {
  document.addEventListener(
    type,
    (event) => {
      const item = event.detail?.item;
      if (item) {
        report(item, "expanded", type === "wa-expand");
      }
    },
    true,
  );
}

/*
 * A form control reports the user's input with an `input` event, whose value Dioxus
 * only reads for a native input.  A control that is checked or not, like `<wa-checkbox>`,
 * reports `checked`; another, like `<wa-input>`, reports its `value`.
 *
 * A radio group reports the input, so each of its radios whose state changed reports
 * `checked`: the one the user checked first, and then the one that was checked before.
 * A radio's state is the one its widget last rendered, in `data-retrace-checked`.
 */
document.addEventListener(
  "input",
  (event) => {
    const control = event.target;
    if (!(control instanceof Element) || !control.localName.startsWith("wa-")) {
      return;
    }
    if (control.localName === "wa-radio-group") {
      const changed = [...control.querySelectorAll(":scope > wa-radio")].filter(
        (radio) => radio.checked !== (radio.getAttribute("data-retrace-checked") === "true"),
      );
      changed.filter((radio) => radio.checked).forEach((radio) => report(radio, "checked", true));
      changed.filter((radio) => !radio.checked).forEach((radio) => report(radio, "checked", false));
    } else if (typeof control.checked === "boolean") {
      report(control, "checked", control.checked);
    } else {
      report(control, "value", control.value ?? null);
    }
  },
  true,
);

/*
 * A radio group checks the radio with its value, so the radios' widgets mark the radio
 * that the application has checked with `data-retrace-checked="true"`, and the group's
 * value is kept the value of the marked radio.  While the user's input is reported, the
 * radio they checked may be marked before the one checked before is unmarked: the
 * group's value, which is already the new one, is kept while its radio is marked.
 */
function syncRadioGroup(group) {
  const marked = [...group.querySelectorAll(':scope > wa-radio[data-retrace-checked="true"]')];
  if (marked.some((radio) => radio.value === group.value)) {
    return;
  }
  const value = marked.length > 0 ? marked[0].value : null;
  if (group.value !== value) {
    group.value = value;
  }
}

/** The radio groups that a radio was marked or unmarked in, or added to, by `mutations`. */
function radioGroups(mutations) {
  const groups = new Set();
  for (const mutation of mutations) {
    if (mutation.type === "attributes") {
      const group = mutation.target.parentElement;
      if (group?.localName === "wa-radio-group") {
        groups.add(group);
      }
      continue;
    }
    for (const node of mutation.addedNodes) {
      if (node.localName === "wa-radio") {
        if (node.parentElement?.localName === "wa-radio-group") {
          groups.add(node.parentElement);
        }
      } else if (node instanceof Element && node.querySelector("wa-radio")) {
        node.querySelectorAll("wa-radio-group").forEach((group) => groups.add(group));
        const group = node.closest("wa-radio-group");
        if (group) {
          groups.add(group);
        }
      }
    }
  }
  return groups;
}

new MutationObserver((mutations) => radioGroups(mutations).forEach(syncRadioGroup)).observe(
  document.documentElement,
  {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["data-retrace-checked"],
  },
);

/*
 * A details reports being expanded or collapsed with `wa-show` and `wa-hide`, whether
 * the user or the application did it.  Its widget marks it with whether its element is
 * expanded, `data-retrace-expanded`, which is what the application last set: a change
 * that differs from that is the user's, and the details reports `expanded`.
 */
for (const type of ["wa-show", "wa-hide"]) {
  document.addEventListener(
    type,
    (event) => {
      const details = event.target;
      if (details instanceof Element && details.localName === "wa-details") {
        const expanded = type === "wa-show";
        if ((details.getAttribute("data-retrace-expanded") === "true") !== expanded) {
          report(details, "expanded", expanded);
        }
      }
    },
    true,
  );
}

/*
 * A dialog or drawer is only opened and closed by the application, so its requests to
 * close, when the user presses Escape, say, are cancelled: it shakes instead.
 */
document.addEventListener(
  "wa-hide",
  (event) => {
    const target = event.target;
    if (target instanceof Element && (target.localName === "wa-dialog" || target.localName === "wa-drawer")) {
      event.preventDefault();
    }
  },
  true,
);

/*
 * A tab group reports the tab the user selects, and the one that was selected before,
 * with `wa-tab-show` and `wa-tab-hide`, by the tabs' panel names, whether the user or
 * the application selected it.  The tabs' widgets mark them with whether their
 * elements are selected, `data-retrace-checked`, which is what the application last
 * set: a change that differs from that is the user's, and the tab reports `checked`.
 */
for (const type of ["wa-tab-hide", "wa-tab-show"]) {
  document.addEventListener(
    type,
    (event) => {
      const group = event.target;
      if (!(group instanceof Element) || group.localName !== "wa-tab-group") {
        return;
      }
      const tab = [...group.querySelectorAll(":scope > wa-tab")].find(
        (tab) => tab.getAttribute("panel") === event.detail?.name,
      );
      const checked = type === "wa-tab-show";
      if (tab && (tab.getAttribute("data-retrace-checked") === "true") !== checked) {
        report(tab, "checked", checked);
      }
    },
    true,
  );
}

/*
 * A pagination reports the page the user goes to with `wa-page-change`, which it only
 * dispatches for the user's changes, with the page in `detail.page`, numbered from 1:
 * the pagination reports `page`, numbered from 0, as its element's page numbers are.
 */
document.addEventListener(
  "wa-page-change",
  (event) => {
    const pagination = event.target;
    const page = event.detail?.page;
    if (pagination instanceof Element && pagination.localName === "wa-pagination" && typeof page === "number") {
      report(pagination, "page", page - 1);
    }
  },
  true,
);
