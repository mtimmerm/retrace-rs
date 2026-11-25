/*
 * Bridges the Web Awesome events that widgets report, which Dioxus can't read, to
 * standard ones that it can.
 */

/*
 * An accordion reports the user expanding or collapsing one of its items with
 * `wa-expand` or `wa-collapse`, on the accordion, with the item in `detail.item`.  The
 * item's widget renders a hidden check box, with the `data-retrace-expanded` attribute,
 * as the item's child: it is checked if the item is expanding, and dispatches `change`,
 * which the widget reports as it would for any check box.  The events don't bubble, so
 * they are caught on their way down to the accordion.
 */
for (const type of ["wa-expand", "wa-collapse"]) {
  document.addEventListener(
    type,
    (event) => {
      const state = event.detail?.item?.querySelector(":scope > input[data-retrace-expanded]");
      if (state) {
        state.checked = type === "wa-expand";
        state.dispatchEvent(new Event("change", { bubbles: true }));
      }
    },
    true,
  );
}

/*
 * A form control, like `<wa-input>` or `<wa-checkbox>`, reports the user's input with
 * an `input` event, but Dioxus only reads the value of a native `<input>`.  The
 * control's widget renders a hidden native input, with the `data-retrace-value`
 * attribute, as the control's child: it takes the control's value (or, if it is a check
 * box, whether the control is checked), and dispatches `input`, which the widget reports
 * as it would for any input.  A check box only dispatches it when its state changes.
 *
 * A radio group reports the input, so each of its radios that has such an input does
 * the same: the one the user checked, and the one that was checked before.
 */
function reportInput(control) {
  const state = control.querySelector(":scope > input[data-retrace-value]");
  if (!state) {
    return;
  }
  if (state.type === "checkbox") {
    if (state.checked === control.checked) {
      return;
    }
    state.checked = control.checked;
  } else {
    state.value = String(control.value ?? "");
  }
  state.dispatchEvent(new Event("input", { bubbles: true }));
}

document.addEventListener(
  "input",
  (event) => {
    const control = event.target;
    if (control instanceof Element && control.localName.startsWith("wa-")) {
      reportInput(control);
      if (control.localName === "wa-radio-group") {
        const radios = [...control.querySelectorAll(":scope > wa-radio")];
        radios.filter((radio) => radio.checked).forEach(reportInput);
        radios.filter((radio) => !radio.checked).forEach(reportInput);
      }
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

new MutationObserver((mutations) => {
  const groups = new Set();
  for (const mutation of mutations) {
    if (mutation.type === "attributes") {
      const group = mutation.target.closest("wa-radio-group");
      if (group) {
        groups.add(group);
      }
    } else {
      for (const node of mutation.addedNodes) {
        if (node instanceof Element) {
          const group = node.closest("wa-radio-group");
          if (group) {
            groups.add(group);
          }
          node.querySelectorAll("wa-radio-group").forEach((group) => groups.add(group));
        }
      }
    }
  }
  groups.forEach(syncRadioGroup);
}).observe(document.documentElement, {
  subtree: true,
  childList: true,
  attributes: true,
  attributeFilter: ["data-retrace-checked", "value"],
});
