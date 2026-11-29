//! Navbars: Bulma's `navbar`, in the `navbar` container style, with its links, buttons
//! in the `navbar` style, a dropdown, an expander in the `navbar` style, and an item of
//! other content, in the `navbar-item` container style.
//!
//! A navbar with a brand, links, a dropdown of more links, and a button at its end.
//! The link to the page that is shown is active: which one that is is the text field's
//! state, which the links set, so the demo needs none.

use std::sync::Arc;

use retrace_core::{
    ButtonControl, DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt,
    SiteRef, StandardDS, StringControl,
};

use super::COLORS;
use crate::design_system::{
    AppDS, BUTTON_STYLE_NAVBAR, BUTTON_STYLE_PRIMARY_NORMAL, CONTAINER_STYLE_B,
    CONTAINER_STYLE_NAVBAR, CONTAINER_STYLE_NAVBAR_ITEM, EXPANDER_STYLE_NAVBAR,
    NAVBAR_LINK_PROP_ACTIVE, NAVBAR_PROP_COLOR, NAVBAR_PROP_SHADOW, NAVBAR_PROP_SPACED,
    NAVBAR_SLOT_BRAND, NAVBAR_SLOT_END,
};

/// The navbar's links, and then its dropdown's.
const LINKS: [&str; 2] = ["Home", "Documentation"];
const MORE: [&str; 3] = ["About", "Jobs", "Contact"];

/// The navbar demo.
pub struct NavbarDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl NavbarDemo {
    /// A navbar demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for NavbarDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A navbar is a bar across the top of a page: its brand, then its links and \
             dropdowns, and the items in its end slot, at its right.  On a narrow screen, \
             its menu is below its brand.",
        );
        let showcase = ds.section(column.next(), "The navbar");

        let props = ds.section(column.next(), "Properties");
        let active = ds.text_field(props.next(), "active", "Active link", "Home");
        let color = ds.choice_field(props.next(), "color", "Color", &COLORS, "default");
        let row = ds.row(props.next(), 24.0);
        let shadow = ds.checkbox_field(row.next(), "shadow", "Shadow", false);
        let spaced = ds.checkbox_field(row.next(), "spaced", "Spaced", false);

        let navbar = ds.container(showcase.next(), CONTAINER_STYLE_NAVBAR);
        match color.first_chosen(&COLORS).unwrap_or("default") {
            "default" => navbar.set_prop(NAVBAR_PROP_COLOR, PropValue::Null),
            color => navbar.set_str(NAVBAR_PROP_COLOR, color),
        }
        navbar.set_bool(NAVBAR_PROP_SHADOW, shadow.value() == Some(true));
        navbar.set_bool(NAVBAR_PROP_SPACED, spaced.value() == Some(true));

        // The brand: the app's name, as an item that isn't a link.
        let brand = ds.container(navbar.slot(NAVBAR_SLOT_BRAND), CONTAINER_STYLE_NAVBAR_ITEM);
        ds.container(brand.content(), CONTAINER_STYLE_B)
            .content()
            .text("Retrace");

        // The links, and a dropdown of more.  A link that is clicked becomes the active
        // one: the application sets the text field, which holds which one that is.
        // Every link's click is read first, and then each link is marked with whether it
        // is the active one.
        let items = navbar.content().fragment();
        let mut links: Vec<_> = LINKS
            .iter()
            .map(|name| link(ds, items.next(), name, &*active))
            .collect();
        let more = ds.expander(items.next(), EXPANDER_STYLE_NAVBAR, "more");
        more.label().text("More");
        // Asking whether the user expanded or collapsed it is what makes it live.
        more.is_changed();
        let dropdown = more.content().fragment();
        for name in MORE {
            let (clicked, link) = link(ds, dropdown.next(), name, &*active);
            if clicked {
                // Picking a link closes the dropdown.
                more.set_expanded(false);
            }
            links.push((clicked, link));
        }
        for (_, link) in links {
            let mut is_active = false;
            active.with_value(&mut |active| is_active = active.as_str() == link.1);
            link.0.set_bool(NAVBAR_LINK_PROP_ACTIVE, is_active);
        }

        // A button, at the navbar's end, in an item.
        let end = ds.container(navbar.slot(NAVBAR_SLOT_END), CONTAINER_STYLE_NAVBAR_ITEM);
        let button = ds.button(end.content(), BUTTON_STYLE_PRIMARY_NORMAL, "log-in");
        button.label().text("Log in");
        button.is_clicked();
    }
}

/// The navbar link `name`, at `site`.  When it is clicked, it becomes the active one:
/// `active` is set to its name.  Returns whether it was clicked, and the link, with its
/// name, to be marked with whether it is the active one once every link's click has
/// been read.
fn link<'a>(
    ds: &AppDS,
    site: SiteRef,
    name: &'a str,
    active: &dyn StringControl,
) -> (bool, (Arc<dyn ButtonControl>, &'a str)) {
    let link = ds.button(site, BUTTON_STYLE_NAVBAR, &name.to_lowercase());
    link.label().text(name);
    let clicked = link.is_clicked();
    if clicked {
        active.set_value(name.to_owned());
    }
    (clicked, (link, name))
}
