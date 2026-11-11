//! What every demo shares: the [`Demo`] trait that each implements, and [`GalleryDS`], the
//! design system together with helpers for the controls the demos use over and over.
//!
//! # How the demos are written
//!
//! Retrace is an *immediate input* UI system.  A build procedure describes the whole
//! UI every time it runs, and reads the user's input from the controls as it goes:
//! an input's `value()`, a button's `is_clicked()`, a selection group's
//! `has_selection()`.  The controls keep their own state from one build to the next, so
//! most of a UI needs no application state at all.  The [`container`] demo is the
//! clearest example: its property controls hold everything it shows.
//!
//! Controls are rendered in the order of their *sites*, not the order in which they are
//! built.  A site that belongs to a container's slot stays valid for the whole build,
//! so a demo can reserve the place where something goes, build the controls that
//! configure it (even if they are rendered below it), and then fill the place in with
//! everything it needs to know.  That is why the demos build their "Properties"
//! sections before their showcases.
//!
//! A demo that has state no control holds, like a count of clicks, keeps it in a
//! `Mutex` and locks it with [`refresh_lock`](retrace::mutex_refresh::refresh_lock).
//! Changing it through the lock asks for another build, so that anything already built
//! from the old value is brought up to date.
//!
//! [`container`]: crate::container

use std::sync::Arc;

use retrace::core::{ChildPosition, Fragment};
use retrace::prop_value::PropValue;
use retrace::standard_controls::{
    InputControl, SelectionControl, StandardDS, StandardDSComponents, StandardDSProvider,
    StandardDSProviderDelegate, StringControl,
};
use retrace::standard_elements::StandardElementDS;

/// One page of the gallery: a demonstration of one element interface.
///
/// A demo is built again on every change (that is how Retrace works: the build
/// procedure describes the whole UI, and Retrace reuses the elements that are already
/// there).  Its controls keep their own state between builds; a demo only keeps state
/// of its own, behind a `Mutex` since `build` takes `&self`, when no control holds it.
pub trait Demo: Send + Sync {
    /// The interface demonstrated, as shown in the sidebar.
    fn iface(&self) -> &'static str;

    /// A sentence about the interface, shown above the demo.
    fn blurb(&self) -> &'static str;

    /// Build the demo into `site`.  Demos put a column of sections there.
    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition);
}

/// The design system the gallery is built with: the standard element design system,
/// plus helpers.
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

    /// A property value for a text the user typed: null when it is blank, so that the
    /// property is cleared rather than set to an empty string.
    pub fn prop(text: &str) -> PropValue<'_> {
        if text.trim().is_empty() {
            PropValue::Null
        } else {
            PropValue::Str(text.trim())
        }
    }

    // ---- Layout -----------------------------------------------------------------

    /// A titled box whose content is a column with a gap between its items.  Returns
    /// the column, to put the items in.  It can be filled in at any time during the
    /// build.
    pub fn section(&self, site: &dyn ChildPosition, title: &str) -> Arc<dyn Fragment> {
        let container = self.container(site, "box");
        container.title().text(title);
        // These never change, so they only need setting when the box is created.
        container.init_prop("padding", "0,1".into());
        container.init_prop("gap", 1.into());
        container.init_prop("width", ",".into()); // As wide as the panel.
        container.content().fragment()
    }

    /// A row of items with a gap between them.  Returns the row, to put the items in.
    pub fn row(&self, site: &dyn ChildPosition, gap: u16) -> Arc<dyn Fragment> {
        let row = self.container(site, "row");
        row.init_prop("gap", f64::from(gap).into());
        row.content().fragment()
    }

    /// A column of items with a gap between them.  Returns the column, to put the
    /// items in.  Like any container, it reserves its place, so it can be filled in
    /// later in the build.
    pub fn column(&self, site: &dyn ChildPosition, gap: u16) -> Arc<dyn Fragment> {
        let column = self.container(site, "col");
        column.init_prop("gap", f64::from(gap).into());
        column.content().fragment()
    }

    /// A line of secondary text.
    pub fn note(&self, site: &dyn ChildPosition, text: &str) {
        self.string_formatter(site, "dim", text);
    }

    /// A line of ordinary text.
    pub fn text(&self, site: &dyn ChildPosition, text: &str) {
        self.string_formatter(site, "text", text);
    }

    // ---- Controls ---------------------------------------------------------------
    //
    // Each of these creates a control with a label and returns it.  The control keeps
    // its value between builds; `default_value` is only its value when it is created.

    /// A secondary button; returns whether it was just clicked.
    pub fn sec_button(&self, site: &dyn ChildPosition, id: &str, label: &str) -> bool {
        let button = self.button(site, "secondary", id);
        button.label().text(label);
        button.is_clicked()
    }

    /// A text field.
    pub fn text_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        let input = self.string_input(site, "text", id, false, default_value);
        input.label().text(label);
        input
    }

    /// A spinner for a number between `min` and `max`.
    pub fn spinner_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        min: f64,
        max: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        let input = self.number_input(site, "spinner", id, false, min, max, default_value);
        input.label().text(label);
        input
    }

    /// A check box.  Read it with `value() == Some(true)`.
    pub fn checkbox_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        default_value: bool,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        let input = self.boolean_input(site, "checkbox", id, false, Some(default_value));
        input.label().text(label);
        input
    }

    /// A segmented control choosing one of `choices`.  Read the choice with
    /// [`chosen`](Self::chosen).
    pub fn choice_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        choices: &[&'static str],
        default_value: &str,
    ) -> Arc<dyn SelectionControl> {
        let group = self.selection(site, "segmented", id);
        group.label().text(label);
        for choice in choices {
            let option = group.add_option(choice, *choice == default_value);
            option.label().text(choice);
        }
        group
    }

    /// The choice selected in a group made by [`choice_field`](Self::choice_field),
    /// or the first of `choices` if none is.
    pub fn chosen(group: &dyn SelectionControl, choices: &[&'static str]) -> &'static str {
        choices
            .iter()
            .copied()
            .find(|choice| group.has_selection(choice))
            .unwrap_or(choices[0])
    }
}
