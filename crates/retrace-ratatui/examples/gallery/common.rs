//! What every demo shares: the [`Demo`] trait that each implements, and [`GalleryDS`], the
//! design system together with helpers for the controls the demos use over and over.
//!
//! Start here if you are new to Retrace: the helpers show the basic patterns, above
//! all the *controlled input* pattern of [`GalleryDS::text_prop`], where the application
//! owns a value, shows it in an input, and takes the input's value back when the user
//! changes it.

use std::sync::Arc;

use retrace::core::{ChildPosition, Fragment};
use retrace::prop_value::PropValue;
use retrace::standard_controls::{
    StandardDS, StandardDSComponents, StandardDSProvider, StandardDSProviderDelegate,
};
use retrace::standard_elements::StandardElementDS;

/// One page of the gallery: a demonstration of one element interface.
///
/// A demo is built again from scratch on every change (that is how Retrace works: the
/// build procedure describes the whole UI, and Retrace reuses the elements that are
/// already there), so a demo keeps whatever it needs to remember in its own state,
/// behind a `Mutex` since `build` takes `&self`.
pub trait Demo: Send + Sync {
    /// The interface demonstrated, as shown in the sidebar.
    fn iface(&self) -> &'static str;

    /// A sentence about the interface, shown above the demo.
    fn blurb(&self) -> &'static str;

    /// Build the demo into `site`.  Demos put a column of sections there.
    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition);
}

/// The design system the gallery is built with, plus helpers.
#[delegate_trait::delegate_trait(StandardDSProviderDelegate)]
pub struct GalleryDS {
    /// The standard element design system, whose components this one provides: its
    /// elements are shown by the ratatui presenter's default widgets.
    elements: StandardElementDS,
}

impl StandardDSProvider for GalleryDS {
    fn standard_components(&self) -> &StandardDSComponents {
        self.elements.standard_components()
    }
}

impl GalleryDS {
    pub fn new() -> Self {
        Self {
            elements: StandardElementDS::new(),
        }
    }

    /// Ask for the UI to be built again.  A demo calls this when a change it made
    /// during the build affects something that was already built above it.
    pub fn refresh(site: &dyn ChildPosition) {
        (site.context().refresh_proc())();
    }

    /// A property value for a text the user typed: null when it is blank, so that the
    /// property is cleared rather than set to an empty string.
    pub fn prop(text: &str) -> PropValue<'_> {
        if text.trim().is_empty() {
            PropValue::Null
        } else {
            PropValue::Str(text.trim())
        }
    }

    /// A titled box whose content is a column with a gap between its items.  Returns
    /// the column, to put the items in.
    pub fn section(&self, site: &dyn ChildPosition, title: &str) -> Arc<dyn Fragment> {
        let container = self.container(site, "box");
        container.title().text(title);
        container.set_prop("padding", "0,1".into());
        container.set_prop("gap", 1.into());
        container.set_prop("width", ",".into()); // As wide as the panel.
        container.content().fragment()
    }

    /// A row of items with a gap between them.  Returns the row, to put the items in.
    pub fn row(&self, site: &dyn ChildPosition, gap: u16) -> Arc<dyn Fragment> {
        let row = self.container(site, "row");
        row.set_prop("gap", f64::from(gap).into());
        row.content().fragment()
    }

    /// A line of secondary text.
    pub fn note(&self, site: &dyn ChildPosition, text: &str) {
        self.string_formatter(site, "dim", text);
    }

    /// A line of ordinary text.
    pub fn text(&self, site: &dyn ChildPosition, text: &str) {
        self.string_formatter(site, "text", text);
    }

    /// A secondary button; returns whether it was just clicked.
    pub fn sec_button(&self, site: &dyn ChildPosition, id: &str, label: &str) -> bool {
        let button = self.button(site, "secondary", id);
        button.label().text(label);
        button.is_clicked()
    }

    /// A text field editing `value`.  Returns whether the user just changed it.
    ///
    /// This is the controlled input pattern: the application's `value` is the truth.
    /// When the user changed the field, the value is taken from it; otherwise the field
    /// is set to the value, in case the application changed it (setting the value it
    /// already has costs nothing).
    pub fn text_prop(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        value: &mut String,
    ) -> bool {
        let input = self.string_input(site, "text", id, false, value);
        input.label().text(label);
        if input.is_changed() {
            *value = input.value();
            true
        } else {
            input.set_value(value.clone());
            false
        }
    }

    /// A spinner editing `value` between `min` and `max`.  Returns whether the user
    /// just changed it.
    pub fn number_prop(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        value: &mut f64,
        min: f64,
        max: f64,
    ) -> bool {
        let input = self.number_input(site, "spinner", id, false, min, max, *value);
        input.label().text(label);
        if input.is_changed() {
            *value = input.value();
            true
        } else {
            input.set_value(*value);
            false
        }
    }

    /// A check box editing `value`.  Returns whether the user just changed it.
    pub fn bool_prop(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        value: &mut bool,
    ) -> bool {
        let input = self.boolean_input(site, "checkbox", id, false, Some(*value));
        input.label().text(label);
        if input.is_changed() {
            *value = input.value().unwrap_or(false);
            true
        } else {
            input.set_value(Some(*value));
            false
        }
    }

    /// A segmented control choosing `value` among `choices`.  Returns whether the user
    /// just changed it.
    pub fn choice_prop(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        choices: &[&'static str],
        value: &mut &'static str,
    ) -> bool {
        let group = self.selection(site, "segmented", id);
        group.label().text(label);
        let options: Vec<_> = choices
            .iter()
            .map(|choice| {
                let option = group.add_option(choice);
                option.label().text(choice);
                option
            })
            .collect();
        let mut changed = false;
        for (option, choice) in options.iter().zip(choices) {
            if option.is_changed() && option.value() {
                *value = choice;
                changed = true;
            }
        }
        // Show the choice, whether the user or the application made it.
        for (option, choice) in options.iter().zip(choices) {
            option.set_value(choice == value);
        }
        changed
    }
}
