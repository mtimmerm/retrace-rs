//! Notifications: Bulma's `notification`, a colored block that tells the user
//! something, in the `notification` container style, and in a style for each of Bulma's
//! colors.
//!
//! A notification, in the chosen color, with a delete button that dismisses it, until
//! it is shown again.  Whether it is shown is the check box's state, so the demo needs
//! none.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use super::{COLORS, colored, text_or_blank};
use crate::design_system::{
    AppDS, BUTTON_STYLE_DELETE, NOTIFICATION_PROP_LIGHT, NOTIFICATION_SLOT_DELETE,
    NOTIFICATION_STYLES,
};

/// The notification demo.
pub struct NotificationDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl NotificationDemo {
    /// A notification demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for NotificationDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A notification is a colored block that tells the user something, with a \
             delete button in its delete slot.  Its style is its color, like \
             notification-success, or notification, in Bulma's own.",
        );
        let showcase = ds.section(column.next(), "The notification");

        let props = ds.section(column.next(), "Properties");
        let text = ds.text_field(props.next(), "text", "Text", "Your changes were saved.");
        let color = ds.choice_field(props.next(), "color", "Color", &COLORS, "success");
        let row = ds.row(props.next(), 24.0);
        let light = ds.checkbox_field(row.next(), "light", "Light", false);
        let shown = ds.checkbox_field(row.next(), "shown", "Shown", true);

        if shown.value() != Some(true) {
            ds.note(showcase.next(), "The notification was dismissed.");
            return;
        }
        let color = color.first_chosen(&COLORS).unwrap_or("success");
        let notification = ds.container(showcase.next(), colored(&NOTIFICATION_STYLES, color));
        notification.set_bool(NOTIFICATION_PROP_LIGHT, light.value() == Some(true));
        text.with_value(&mut |text| text_or_blank(notification.content(), text));
        // Dismissing it unchecks the check box, which holds whether it is shown.
        let delete = ds.button(
            notification.slot(NOTIFICATION_SLOT_DELETE),
            BUTTON_STYLE_DELETE,
            "delete",
        );
        delete.label().text("Dismiss");
        if delete.is_clicked() {
            shown.set_value(Some(false));
            // The notification was built from the check box's old value: ask for another build,
            // which reads the new one.
            site.context().refresh_listener().fire();
        }
    }
}
