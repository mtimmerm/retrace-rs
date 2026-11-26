//! What every part of the gallery shares: [`GalleryDS`], its design system.
//!
//! A Retrace app is put together the same way whatever its size, and the design system
//! is where it starts.  It is the app's *composition root*: it holds the app's state,
//! and everything the app's components need, and components are given it when they are
//! made, so the app needs no globals.  It offers the components the app builds with:
//! the standard ones, which it gets from the standard element design system, and the
//! app's own, as *component functions* like [`app`](GalleryDS::app), and helpers for
//! the layouts and controls the demos use over and over.
//!
//! Each demo is a component: a struct implementing
//! [`EncapsulatedComponent`](retrace::EncapsulatedComponent), made with the design
//! system it builds with.  A component is a factory: its `at` method puts UI at a site,
//! and since the component is shared, it holds no state of the UI it makes.  Most demos
//! need none, so `at` builds their UI directly: a sentence about the widget, then a
//! column of sections.  A demo with state of its own (the button demo) puts a component
//! *instance* at the site instead: a node implementing
//! [`ComponentImpl`](retrace::ComponentImpl), which holds the state and whose `build`
//! procedure builds the UI.
//!
//! The demos show the widgets of `retrace-dioxus-webawesome`, and the standard
//! containers and typographic containers that the Dioxus presenter has of its own.  The
//! app knows nothing of HTML: it builds standard elements, in styles that the widgets
//! are registered for, like [`BUTTON_STYLE_BRAND_M`](retrace_dioxus_webawesome::BUTTON_STYLE_BRAND_M),
//! and the presenter renders them.  `gallery.css` is the gallery's own stylesheet, for
//! the few classes its layout needs.
//!
//! # How the demos are written
//!
//! Retrace is an *immediate input* UI system.  A build procedure describes the whole UI
//! every time it runs, and reads the user's input from the controls as it goes: an
//! input's `value()`, a button's `is_clicked()`, a selection group's `has_selection()`.
//! The controls keep their own state from one build to the next, so most of a UI needs
//! no application state at all.  The [`layout`] demo is the clearest example: its
//! property controls hold everything it shows.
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
//!   resetting it, or replaces it if not.  (The Dioxus presenter has a virtual DOM of
//!   its own, but that is the presenter's business, not the app's.)
//! - **Identity is the site.**  The sites of a fragment are identified by their order,
//!   like React children without keys: a control built in the middle of a fragment only
//!   some of the time shifts the ones after it, which are then made again, and lose
//!   their state.  Something conditional is safe at the end of a fragment, or in a site
//!   of its own; for lists that change, use `mapped()`, whose sites are identified by
//!   key.  A standard control is also only reused if its style (and, for an interactive
//!   control, its `id`) is the same.
//! - **Controls hold their own state.**  There is no `useState` for the value of an
//!   input: the input keeps it, and the build procedure reads it.  Input arrives as
//!   state too, not as events with callbacks: `is_clicked()` is true in the build that
//!   follows a click.
//! - **Asking is listening.**  Reading an action, like `is_clicked()`, is also what
//!   enables it: a button whose clicks aren't read can't be pressed.  Ask even if the
//!   answer doesn't matter yet.
//! - **Defaults only apply once.**  The value a control is made with (`default_value`,
//!   `is_default`) is only used when it is created, like React's `defaultValue`.  To
//!   change a value from the application, call `set_value` (or `set_expanded`).
//! - **Build order isn't render order.**  Things are rendered in the order of their
//!   sites, and a container's slot stays valid for the whole build, so a build
//!   procedure can reserve a place, build and read the controls that configure it (even
//!   if they are rendered below it), and then fill it in.  Where React would lift state
//!   up to a common parent, Retrace just reads the control first.  That is why the demos
//!   build their "Properties" sections before their showcases.  Reserve the place with a
//!   container, though, not with a fragment's `next()`: the position that returns is
//!   only good until `next` is called again, so filling it later would fill another
//!   position, and the control there would be made again in every build.
//! - **Your own state, and when to refresh.**  When a control receives input, the build
//!   procedure that made it runs again, to see it.  State that no control holds, like a
//!   count of clicks, belongs to a component *instance* (see above), in a `Mutex` locked
//!   with [`refresh_lock`](retrace::refresh_lock).  Changing it through the lock asks
//!   for another build, which is only needed because whatever was built from it earlier
//!   in this build is out of date.  State that the whole app shares, like
//!   [`GalleryDS::dark`], belongs to the design system, as an
//!   [`Observable`](retrace::Observable): a build procedure that reads it with its
//!   context's refresh listener is built again when it changes.
//! - **Properties are sent, not compared.**  `set_prop` (or `set_str`, and so on) sends
//!   its value on every build; `init_prop` only when the element is created.  Use
//!   `init_*` for properties that never change.
//! - **Slots keep their content.**  A slot that a build doesn't fill keeps what it had,
//!   so to empty one, `blank()` it.
//! - **Hidden isn't unmounted.**  `select(value)` shows the site for one value, and
//!   keeps the others, with their state, for when their values are selected again.  The
//!   gallery's demo panel uses it, so a demo keeps its state while another is shown.
//! - **Components are objects.**  A component (an `EncapsulatedComponent`) is a shared
//!   factory, like a React function component without hooks.  What it needs, like the
//!   design system, is given to it when it is made, rather than through a context.
//!   State belongs to the component *instance* it puts at a site, which lives as long as
//!   the site keeps it.
//!
//! [`layout`]: crate::layout

use std::sync::{Arc, Weak};

use retrace::{
    ButtonControl, ChildPosition, ComponentBase, ComponentImpl, DisplayControlExt, Fragment,
    InputControl, RwObservable, SelectionControl, StandardDS, StandardDSComponents,
    StandardDSProvider, StandardDSProviderDelegate, StandardElementDS, StringControl,
};
use retrace_dioxus::{PROP_ALIGN, PROP_CLASS, PROP_GAP, PROP_STYLE};
use retrace_dioxus_webawesome::{
    BOOLEAN_INPUT_STYLE_CHECKBOX, BUTTON_STYLE_NEUTRAL_S, CARD_SLOT_HEADER, CONTAINER_STYLE_CARD,
    INPUT_PROP_SIZE, NUMBER_INPUT_PROP_SIZE, NUMBER_INPUT_STYLE_SPINNER,
    SEGMENTED_GROUP_PROP_ORIENTATION, SEGMENTED_GROUP_PROP_SIZE, SELECTION_GROUP_STYLE_SEGMENTED,
    STRING_INPUT_STYLE_TEXT,
};

use crate::{GalleryAppInstance, demos};

/// The design system the gallery is built with: the app's state, and its components.
///
/// `#[delegate_trait(StandardDSProviderDelegate)]` is a promise to implement
/// [`StandardDSProvider`], which just hands over the standard components, and in return
/// `GalleryDS` is a [`StandardDS`], with every standard component as a method:
/// `ds.button(..)`, `ds.container(..)`, and so on.
#[delegate_trait::delegate_trait(StandardDSProviderDelegate)]
pub struct GalleryDS {
    /// The standard element design system, whose components this one provides: its
    /// elements are shown by the Web Awesome widgets, and the presenter's own.  An app
    /// usually includes it, for whatever its own components don't cover.
    elements: StandardElementDS,

    /// Whether the app is in Web Awesome's dark mode.  App state is usually kept in
    /// observables, like this, so that the UI built from it is built again when it
    /// changes.  The switch in the gallery's header sets it; the app's root renderer,
    /// in `main.rs`, reads it, and gives the root the `wa-dark` class while it is set.
    pub dark: Arc<RwObservable<bool>>,

    /// The design system itself, for the component instances that its component
    /// functions make, which hold on to it.  It is owned by the `Arc` that
    /// [`new`](Self::new) makes.
    this: Weak<GalleryDS>,
}

impl StandardDSProvider for GalleryDS {
    fn standard_components(&self) -> &StandardDSComponents {
        self.elements.standard_components()
    }
}

impl GalleryDS {
    /// Make the design system, and with it the app's state.  This is where everything
    /// the app needs is made and wired together: its composition root.
    /// `Arc::new_cyclic` lets the design system keep a reference to itself.
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            elements: StandardElementDS::new(),
            dark: RwObservable::new(true),
            this: this.clone(),
        })
    }

    // ---- The app's components ------------------------------------------------------
    //
    // A component *function* of the design system does what a component object's `at`
    // method does: it places an instance of the component at a site, reusing the
    // instance already there.  The component's dependencies are the design system's.

    /// The gallery app, showing demo number `initial` when it starts.
    pub fn app(&self, site: &dyn ChildPosition, initial: usize) {
        // The instance already at the site is reused, keeping its state, and reset so
        // that it is built again; otherwise a new one is made.  This is how a
        // component's state carries over from one build of its parent to the next.
        site.reuse_or_set(
            |old: &GalleryAppInstance| old.base().reset(),
            |ctx| {
                // The design system is alive: this is one of its methods.
                let ds = self.this.upgrade().expect("the design system is alive");
                GalleryAppInstance {
                    base: ComponentBase::new(ctx.clone()),
                    demos: demos(&ds),
                    ds,
                    initial,
                }
            },
        );
    }

    // ---- Layout -----------------------------------------------------------------

    /// A card with a title in its header, whose content is a column with a gap between
    /// its items.  Returns the column, to put the items in.  It can be filled in at any
    /// time during the build.
    pub fn section(&self, site: &dyn ChildPosition, title: &str) -> Arc<dyn Fragment> {
        let card = self.container(site, CONTAINER_STYLE_CARD);
        card.slot(CARD_SLOT_HEADER).text(title);
        self.column(card.content(), 16.0)
    }

    /// A row of items with a gap of `gap` pixels between them, centered across the row,
    /// which wraps onto more lines when it is too wide.  Returns the row, to put the
    /// items in.
    pub fn row(&self, site: &dyn ChildPosition, gap: f64) -> Arc<dyn Fragment> {
        let row = self.container(site, "row");
        // These never change, so they only need setting when the row is created.
        row.init_number(PROP_GAP, gap);
        row.init_str(PROP_ALIGN, "center");
        row.init_str(PROP_CLASS, "gallery-wrap");
        row.content().fragment()
    }

    /// A column of items with a gap of `gap` pixels between them.  Returns the column,
    /// to put the items in.  Like any container, it reserves its place, so it can be
    /// filled in later in the build.
    pub fn column(&self, site: &dyn ChildPosition, gap: f64) -> Arc<dyn Fragment> {
        let column = self.container(site, "col");
        column.init_number(PROP_GAP, gap);
        column.content().fragment()
    }

    /// A paragraph of text.
    pub fn text(&self, site: &dyn ChildPosition, text: &str) {
        self.container(site, "para").content().text(text);
    }

    /// A paragraph of secondary text, in the theme's quiet color.
    pub fn note(&self, site: &dyn ChildPosition, text: &str) {
        let para = self.container(site, "para");
        para.init_str(PROP_STYLE, "color: var(--wa-color-text-quiet); margin: 0");
        para.content().text(text);
    }

    // ---- Controls ---------------------------------------------------------------
    //
    // Each of these creates a small control with a label and returns it.  The control
    // keeps its value between builds; `default_value` is only its value when it is
    // created ("Defaults only apply once").

    /// A small neutral button with a text label.  Call `is_clicked` on it to find out
    /// whether it was just clicked; asking is also what makes it live.
    pub fn sec_button(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
    ) -> Arc<dyn ButtonControl> {
        let button = self.button(site, BUTTON_STYLE_NEUTRAL_S, id);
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
        let input = self.string_input(site, STRING_INPUT_STYLE_TEXT, id, false, default_value);
        input.label().text(label);
        input.init_str(INPUT_PROP_SIZE, "s");
        input
    }

    /// A field for a number between `min` and `max`, with buttons that step it up and
    /// down.
    pub fn number_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        min: f64,
        max: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        let input = self.number_input(
            site,
            NUMBER_INPUT_STYLE_SPINNER,
            id,
            false,
            min,
            max,
            default_value,
        );
        input.label().text(label);
        input.init_str(NUMBER_INPUT_PROP_SIZE, "s");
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
        let input = self.boolean_input(
            site,
            BOOLEAN_INPUT_STYLE_CHECKBOX,
            id,
            false,
            Some(default_value),
        );
        input.label().text(label);
        input
    }

    /// A row of buttons choosing one of `choices`.  Read the choice with
    /// [`first_chosen`](retrace::SelectionControlExt::first_chosen).
    pub fn choice_field(
        &self,
        site: &dyn ChildPosition,
        id: &str,
        label: &str,
        choices: &[&'static str],
        default_value: &str,
    ) -> Arc<dyn SelectionControl> {
        // One choice at a time: selecting one turns the previous one off.
        let group = self.selection(site, SELECTION_GROUP_STYLE_SEGMENTED, id, false);
        group.label().text(label);
        group.init_str(SEGMENTED_GROUP_PROP_ORIENTATION, "horizontal");
        group.init_str(SEGMENTED_GROUP_PROP_SIZE, "s");
        for choice in choices {
            let option = group.add_option(choice, *choice == default_value);
            option.label().text(choice);
            // Asking whether it changed is what makes it live ("Asking is listening").
            option.is_changed();
        }
        group
    }
}
