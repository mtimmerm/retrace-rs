/*
 * Bridges the Web Awesome events that widgets report, which Dioxus can't listen for, to
 * standard ones that it can.
 *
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
