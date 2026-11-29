//! Messages: Bulma's `message`, a colored block of text with a header, in the `message`
//! container style, and in a style for each of Bulma's colors.
//!
//! A message, in the chosen color and size, with a delete button that dismisses it,
//! until it is shown again.  Whether it is shown is the check box's state, so the demo
//! needs none.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use super::{COLORS, colored, text_or_blank};
use crate::design_system::{
    AppDS, BUTTON_STYLE_DELETE, DELETE_PROP_SIZE, MESSAGE_PROP_SIZE, MESSAGE_SLOT_DELETE,
    MESSAGE_SLOT_HEADER, MESSAGE_STYLES,
};

/// Bulma's sizes of a message.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The message demo.
pub struct MessageDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl MessageDemo {
    /// A message demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for MessageDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A message is a colored block of text, with a header, and a delete button in \
             its delete slot.  Its style is its color, like message-warning, or message, in \
             Bulma's own.",
        );
        let showcase = ds.section(column.next(), "The message");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let header = ds.text_field(row.next(), "header", "Header", "Hello");
        let body = ds.text_field(row.next(), "body", "Body", "This is a message.");
        let color = ds.choice_field(props.next(), "color", "Color", &COLORS, "info");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let shown = ds.checkbox_field(props.next(), "shown", "Shown", true);

        if shown.value() != Some(true) {
            ds.note(showcase.next(), "The message was dismissed.");
            return;
        }
        let color = color.first_chosen(&COLORS).unwrap_or("info");
        let size = size.first_chosen(&SIZES).unwrap_or("normal");
        let message = ds.container(showcase.next(), colored(&MESSAGE_STYLES, color));
        message.set_str(MESSAGE_PROP_SIZE, size);
        header.with_value(&mut |text| text_or_blank(message.slot(MESSAGE_SLOT_HEADER), text));
        body.with_value(&mut |text| text_or_blank(message.content(), text));
        // Dismissing it unchecks the check box, which holds whether it is shown.
        let delete = ds.button(
            message.slot(MESSAGE_SLOT_DELETE),
            BUTTON_STYLE_DELETE,
            "delete",
        );
        delete.label().text("Dismiss");
        delete.set_str(DELETE_PROP_SIZE, size);
        if delete.is_clicked() {
            shown.set_value(Some(false));
            // The message was built from the check box's old value: ask for another build,
            // which reads the new one.
            site.context().refresh_listener().fire();
        }
    }
}
