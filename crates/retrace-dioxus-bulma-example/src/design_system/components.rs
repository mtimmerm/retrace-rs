//! The design system's own components: the layouts and controls that the app uses
//! over and over, made of the standard components.

use std::sync::Arc;

use retrace_core::{
    ButtonControl, ButtonGroupControl, DisplayControlExt, Fragment, InputControl, SelectionControl,
    SiteRef, StandardDS, StringControl,
};
use retrace_dioxus::{PROP_ALIGN, PROP_CLASS, PROP_GAP};

use super::{
    AppDS, BOOLEAN_STYLE_CHECKBOX, BUTTON_GROUP_STYLE_MENU, BUTTON_STYLE_DEFAULT_SMALL,
    CARD_SLOT_HEADER, CONTAINER_STYLE_CARD, INPUT_PROP_SIZE, NUMBER_PROP_SIZE,
    NUMBER_STYLE_SPINNER, SEGMENTED_GROUP_PROP_SIZE, SELECTION_GROUP_STYLE_SEGMENTED,
    STRING_STYLE_TEXT,
};

impl AppDS {
    // ---- Layout -----------------------------------------------------------------

    /// A card with a title in its header, whose content is a column with a gap between
    /// its items.  Returns the column, to put the items in.  It can be filled in at any
    /// time during the build.
    pub fn section(&self, site: SiteRef, title: &str) -> Arc<dyn Fragment> {
        let card = self.container(site, CONTAINER_STYLE_CARD);
        card.slot(CARD_SLOT_HEADER).text(title);
        self.column(card.content(), 16.0)
    }

    /// A row of items with a gap of `gap` pixels between them, centered across the row,
    /// which wraps onto more lines when it is too wide.  Returns the row, to put the
    /// items in.
    pub fn row(&self, site: SiteRef, gap: f64) -> Arc<dyn Fragment> {
        let row = self.container(site, "row");
        // These never change, so they only need setting when the row is created.
        row.init_number(PROP_GAP, gap);
        row.init_str(PROP_ALIGN, "center");
        row.init_str(PROP_CLASS, "app-wrap app-fields");
        row.content().fragment()
    }

    /// A column of items with a gap of `gap` pixels between them.  Returns the column,
    /// to put the items in.  Like any container, it reserves its place, so it can be
    /// filled in later in the build.
    pub fn column(&self, site: SiteRef, gap: f64) -> Arc<dyn Fragment> {
        let column = self.container(site, "col");
        column.init_number(PROP_GAP, gap);
        column.init_str(PROP_CLASS, "app-fields");
        column.content().fragment()
    }

    /// A paragraph of secondary text, in the theme's weak text color.
    pub fn note(&self, site: SiteRef, text: &str) {
        let para = self.container(site, "para");
        para.init_str(PROP_CLASS, "app-note");
        para.content().text(text);
    }

    /// A list of a menu, with the label `label` above its items, which are added to
    /// the returned group, in the `menu` style.  The list's items are numbered by their
    /// keys, as in `{id}-{key}`.
    pub fn menu_list(&self, site: SiteRef, id: &str, label: &str) -> Arc<dyn ButtonGroupControl> {
        let list = self.button_group(site, BUTTON_GROUP_STYLE_MENU, id);
        list.label().text(label);
        list
    }

    // ---- Controls ---------------------------------------------------------------
    //
    // Each of these creates a small control with a label and returns it.  The control
    // keeps its value between builds; `default_value` is only its value when it is
    // created.

    /// A small button, without a color, with a text label.  Call `is_clicked` on it to
    /// find out whether it was just clicked; asking is also what makes it live.
    pub fn sec_button(&self, site: SiteRef, id: &str, label: &str) -> Arc<dyn ButtonControl> {
        let button = self.button(site, BUTTON_STYLE_DEFAULT_SMALL, id);
        button.label().text(label);
        button
    }

    /// A small text field.
    pub fn text_field(
        &self,
        site: SiteRef,
        id: &str,
        label: &str,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        let input = self.string_input(site, STRING_STYLE_TEXT, id, false, default_value);
        input.label().text(label);
        input.init_str(INPUT_PROP_SIZE, "small");
        input
    }

    /// A small field for a number between `min` and `max`, typed in, or stepped up and
    /// down.
    pub fn number_field(
        &self,
        site: SiteRef,
        id: &str,
        label: &str,
        min: f64,
        max: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        let input = self.number_input(
            site,
            NUMBER_STYLE_SPINNER,
            id,
            false,
            min,
            max,
            default_value,
        );
        input.label().text(label);
        input.init_str(NUMBER_PROP_SIZE, "small");
        input
    }

    /// A check box.  Read it with `value() == Some(true)`.
    pub fn checkbox_field(
        &self,
        site: SiteRef,
        id: &str,
        label: &str,
        default_value: bool,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        let input =
            self.boolean_input(site, BOOLEAN_STYLE_CHECKBOX, id, false, Some(default_value));
        input.label().text(label);
        input
    }

    /// A row of small buttons choosing one of `choices`.  Read the choice with
    /// [`first_chosen`](retrace_core::SelectionControlExt::first_chosen).
    pub fn choice_field(
        &self,
        site: SiteRef,
        id: &str,
        label: &str,
        choices: &[&'static str],
        default_value: &str,
    ) -> Arc<dyn SelectionControl> {
        // One choice at a time: selecting one turns the previous one off.
        let group = self.selection(site, SELECTION_GROUP_STYLE_SEGMENTED, id, false);
        group.label().text(label);
        group.init_str(SEGMENTED_GROUP_PROP_SIZE, "small");
        for choice in choices {
            let option = group.add_option(choice, *choice == default_value);
            option.label().text(choice);
            // Asking whether it changed is what makes it live.
            option.is_changed();
        }
        group
    }
}
