//! What every demo shares: [`GalleryDS`], the design system together with helpers for
//! the controls the demos use over and over.
//!
//! Each demo is a component: a struct implementing
//! [`EncapsulatedComponent`](retrace::components::EncapsulatedComponent), made with the
//! design system it builds with.  A component is a factory: its `at` method puts UI at
//! a site, and since the component is shared, it holds no state of the UI it makes.
//! Most demos need none, so `at` builds their UI directly: a fragment holding a
//! sentence about the interface, then a column of sections.  A demo with state of its
//! own (the button, number input, and page demos) puts a component *instance* at the
//! site instead: a node implementing
//! [`ComponentImpl`](retrace::components::ComponentImpl), which holds the state and
//! whose `build` procedure builds the UI.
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
//! # Retrace for React developers
//!
//! Retrace looks a lot like React: a component's build procedure describes its UI, and
//! runs again when something changes.  These are the differences that surprise people
//! most.  Comments in the demos point back to them by name.
//!
//! - **Sites, not a virtual DOM.**  A build procedure doesn't return a description of
//!   the UI to be diffed.  It puts things at *sites* (`&dyn ChildPosition`) directly,
//!   and each site reuses the node already there if it is the same kind of thing,
//!   resetting it, or replaces it if not.  No tree of descriptions is compared, so
//!   there is no diffing cost.
//! - **Identity is the site.**  The sites of a fragment are identified by their order,
//!   like React children without keys: a control built in the middle of a fragment only
//!   some of the time shifts the ones after it, which are then made again, and lose
//!   their state.  Something conditional is safe at the end of a fragment, or in a site
//!   of its own; for lists that change, use `mapped()`, whose sites are identified by
//!   key.  A standard control is also only reused if its style (and, for an
//!   interactive control, its `id`) is the same.
//! - **Controls hold their own state.**  There is no `useState` for the value of an
//!   input: the input keeps it, and the build procedure reads it.  Input arrives as
//!   state too, not as events with callbacks: `is_clicked()` is true in the build that
//!   follows a click.
//! - **Asking is listening.**  Reading an action, like `is_clicked()`, is also what
//!   enables it: a button whose clicks aren't read can't be pressed.  Ask even if the
//!   answer doesn't matter yet.
//! - **Defaults only apply once.**  The value a control is made with (`default_value`,
//!   `is_default`, a page component's initial page) is only used when it is created,
//!   like React's `defaultValue`.  To change a value from the application, call
//!   `set_value` (or `set_expanded`, or `set_pages`).
//! - **Build order isn't render order.**  Things are rendered in the order of their
//!   sites, and a container's slot stays valid for the whole build, so a build
//!   procedure can reserve a place, build and read the controls that configure it (even
//!   if they are rendered below it), and then fill it in.  Where React would lift state
//!   up to a common parent, Retrace just reads the control first.  That is why the
//!   demos build their "Properties" sections before their showcases.
//! - **Your own state, and when to refresh.**  When a control receives input, the
//!   build procedure that made it runs again, to see it.  State that no control holds,
//!   like a count of clicks, belongs to a component *instance* (see above), in a
//!   `Mutex` locked with [`refresh_lock`](retrace::mutex_refresh::refresh_lock).
//!   Changing it through the lock asks for another build, which is only needed because
//!   whatever was built from it earlier in this build is out of date.
//! - **Properties are sent, not compared.**  `set_prop` (or `set_str`, and so on)
//!   sends its value on every build; `init_prop` only when the element is created.  Use
//!   `init_*` for properties that never change.
//! - **Slots keep their content.**  A slot that a build doesn't fill keeps what it had,
//!   so to empty one, `blank()` it.
//! - **Hidden isn't unmounted.**  `select(value)` shows the site for one value, and
//!   keeps the others, with their state, for when their values are selected again.  The
//!   gallery's demo panel uses it, so a demo keeps its state while another is shown.
//! - **Components are objects.**  A component (an `EncapsulatedComponent`) is a shared
//!   factory, like a React function component without hooks.  What it needs, like the
//!   design system, is given to it when it is made, rather than through a context.
//!   State belongs to the component *instance* it puts at a site, which lives as long
//!   as the site keeps it.
//!
//! [`container`]: crate::container

use std::sync::Arc;

use retrace::core::{ChildPosition, Fragment};
use retrace::standard_controls::{
    ButtonControl, DisplayControlExt, InputControl, SelectionControl, StandardDS,
    StandardDSComponents, StandardDSProvider, StandardDSProviderDelegate, StringControl,
};
use retrace::standard_elements::StandardElementDS;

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

    // ---- Layout -----------------------------------------------------------------

    /// A titled box whose content is a column with a gap between its items.  Returns
    /// the column, to put the items in.  It can be filled in at any time during the
    /// build.
    pub fn section(&self, site: &dyn ChildPosition, title: &str) -> Arc<dyn Fragment> {
        let container = self.container(site, "box");
        container.title().text(title);
        // These never change, so they only need setting when the box is created.
        container.init_str("padding", "0,1");
        container.init_number("gap", 1.0);
        container.init_str("width", ","); // As wide as the panel.
        container.content().fragment()
    }

    /// A row of items with a gap between them.  Returns the row, to put the items in.
    pub fn row(&self, site: &dyn ChildPosition, gap: u16) -> Arc<dyn Fragment> {
        let row = self.container(site, "row");
        row.init_number("gap", f64::from(gap));
        row.content().fragment()
    }

    /// A column of items with a gap between them.  Returns the column, to put the
    /// items in.  Like any container, it reserves its place, so it can be filled in
    /// later in the build.
    pub fn column(&self, site: &dyn ChildPosition, gap: u16) -> Arc<dyn Fragment> {
        let column = self.container(site, "col");
        column.init_number("gap", f64::from(gap));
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

    /// A secondary button with a text label.  Call `is_clicked` on it to find out
    /// whether it was just clicked; asking is also what makes it live.
    pub fn sec_button(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
    ) -> Arc<dyn ButtonControl> {
        let button = self.button(site, "secondary", id);
        button.label().text(label);
        button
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
    /// [`first_chosen`](retrace::standard_controls::SelectionControlExt::first_chosen).
    pub fn choice_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        choices: &[&'static str],
        default_value: &str,
    ) -> Arc<dyn SelectionControl> {
        // One choice at a time: selecting one turns the previous one off.
        let group = self.selection(site, "segmented", id, false);
        group.label().text(label);
        for choice in choices {
            let option = group.add_option(choice, *choice == default_value);
            option.label().text(choice);
        }
        group
    }
}
