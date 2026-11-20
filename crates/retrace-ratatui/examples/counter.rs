//! A counter: a number with buttons to change it.
//!
//! The count is the application's own state: no control holds it.  It is kept in a
//! `Mutex` and locked with `refresh_lock`, so that changing it during a build asks for
//! another build, which shows the new count.
//!
//! Run with `cargo run -p retrace-ratatui --example counter`.  Tab (or the arrow keys)
//! moves between the buttons, Enter or Space presses the focused one, the mouse works
//! too, and Escape or Ctrl+C exits: the app's renderer listens for keys on the root,
//! and closes the app by returning `false`.

use std::error::Error;
use std::sync::{Arc, Weak};

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::{
    BuildContext, BuildResult, ChildPosition, ComponentBase, ComponentImpl, ComponentImplDelegate,
    ContainerControl, DisplayControlExt, ElementUiHost, ErrorReporter, Fragment, MSG_KEY,
    Observable, PROP_TITLE, RetraceElementAppHandler, RwObservable, StandardDS,
    StandardDSComponents, StandardDSProvider, StandardDSProviderDelegate, StandardElementDS,
    WindowControl, refresh_lock,
};
use retrace_ratatui::RatatuiUiHost;
use retrace_ratatui::default_widgets::register_default_widgets;

//======================================================
// HOW TO APP
//======================================================

//== STEP 1 ============================================
// Define your app's "design system", which include your
// component palette and app state.

// This delegate_trait macro means we promise to implement
// [`StandardDSProvider`] (easy).  In return, we get a free implementation
// of [`StandardDS`], the standard design system
#[delegate_trait::delegate_trait(StandardDSProviderDelegate)]
pub(crate) struct CounterDS {
    // You'll usually want to include the standard element DS.  This gives you
    // Some low-level components to use for situations that aren't covered by
    // specialized custom components.
    elements: StandardElementDS,

    // App state is usually one or more observables.  This allows UI to react
    // to changes in it.
    pub(crate) value: Arc<RwObservable<i32>>,

    // Usually there will be some sort of shutdown flag in the app state that
    // lets any component signal app close
    pub(crate) shutdown_flag: Arc<RwObservable<bool>>,

    // An app's components will often need to access the DS.  The DS will need
    // to be owned by an Arc created with `Arc::new_cyclic`
    this_ds: Weak<CounterDS>,
}

impl StandardDSProvider for CounterDS {
    fn standard_components(&self) -> &StandardDSComponents {
        &self.elements.components()
    }
}

impl CounterDS {
    // Your design system construtor is your application's "composition root".
    // Retrace is designed so that apps can use constructor dependency injection and
    // don't need any globals.
    pub(crate) fn new() -> Arc<Self> {
        Arc::new_cyclic(|this_ds| CounterDS {
            elements: StandardElementDS::new(),
            value: RwObservable::new(0),
            shutdown_flag: RwObservable::new(false),
            this_ds: this_ds.clone(),
        })
    }

    // You create component _objects_ to pass components around.
    // There is no standard type for all components, but there is
    // [`EncapsulatedComponent`] for components that require no parameters and
    // return no controls, and there is a convention that component objects have
    // an `at` method to place them in UIs.  Dependencies, like other components
    // they depend on, would be provided in their constructors.

    // A design system object typically has component *functions* that do the same
    // thing as a component `at` method.  Their dependencies need to be in the
    // DS object.

    // Component objects and component methods both create component *instances*
    // in the UI.  Component instances are retrace nodes.

    /// The component function that renders our app in its main window. This crates
    /// our app's component instance
    pub(crate) fn app(&self, site: &dyn ChildPosition) {
        // `reuse_or_set` is how we carry components across render iterations
        site.reuse_or_set(
            |old: &CounterAppInstance| old.base().reset(),
            |ctx| CounterAppInstance {
                base: ComponentBase::new(ctx.clone()),
                ds: self.this_ds.upgrade().unwrap(),
                count: Mutex::new(0),
            },
        );
    }

    /// The main layout around the app controls, as an example of a DS method that
    /// doesn't need a custom component
    pub(crate) fn main_layout(&self, site: &dyn ChildPosition) -> Arc<dyn ContainerControl> {
        let main_col = self.container(site, "col");
        main_col.init_str("width", ",80,1");
        main_col.init_str("height", ",,1");
        main_col.init_str("justify", "end");
        main_col.init_str("align", "center");
        let dialog = self.container(main_col.content(), "col");
        dialog.init_str("width", ",40,1");
        dialog
    }

    pub(crate) fn button_row(&self, site: &dyn ChildPosition) -> Arc<dyn Fragment> {
        let buttons = self.container(site, "row");
        buttons.init_number("gap", 1.0);
        buttons.init_str("margins", "1,0");
        buttons.init_str("justify", "center");
        buttons.content().fragment()
    }
}

//== STEP 2 ============================================
// App component implementation

// We promise to implement ComponentImpl, and we Node
#[delegate_trait(ComponentImplDelegate)]
struct CounterAppInstance {
    /// Our [`ComponentImpl`] implementation provides this as a delegate for
    /// node operations.  It handles the complex parts of component node implementation.
    base: ComponentBase,
    // Most custom compnents for our app will need to reference our DS (and therefore app state)
    ds: Arc<CounterDS>,
    // Component instances can have local state
    count: Mutex<i64>,
}

impl ComponentImpl for CounterAppInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let ds = &self.ds;

        // For our local state, we can access it via `refresh_lock`.  If we change it
        // before the lock is released, then this component will refresh.`
        let mut local_count = refresh_lock(&self.count, target.context());

        // For the global state, we use the Observable protcol
        let global_count = *ds
            .value
            .lock_read(Some(&target.context().refresh_listener()));

        let frame = ds.main_layout(target).content().fragment();
        {
            frame.next().text(&format!("Local Count: {}", *local_count));

            let cells = ds.button_row(frame.next());

            let up = ds.button(cells.next(), "primary", "up");
            up.label().text("Up");
            if up.is_clicked() {
                *local_count.as_changed() += 1;
            }

            let down = ds.button(cells.next(), "secondary", "down");
            down.label().text("Down");
            if down.is_clicked() {
                *local_count.as_changed() -= 1;
            }
        }
        {
            frame
                .next()
                .text(&format!("Global Count: {}", global_count));

            let cells = ds.button_row(frame.next());

            let up = ds.button(cells.next(), "primary", "up");
            up.label().text("Up");
            if up.is_clicked() {
                *ds.value.lock_change() = global_count + 1;
            }

            let down = ds.button(cells.next(), "secondary", "down");
            down.label().text("Down");
            if down.is_clicked() {
                *ds.value.lock_change() = global_count - 1;
            }
        }

        let close_button = ds.button(ds.button_row(frame.next()).next(), "primary", "close");
        close_button.label().text("Close");
        if close_button.is_clicked() {
            *ds.shutdown_flag.lock_change() = true;
        }

        frame
            .next()
            .text("Tab moves between the buttons; Escape exits.");
        Ok(())
    }
}

//== STEP 3 ============================================
// Entry point

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));
    let ds = CounterDS::new();

    // The application root is a render function that sets the content of the main window
    let renderer = move |ctx: &dyn BuildContext, root: &dyn WindowControl| {
        root.init_prop(PROP_TITLE, "Counter".into());
        ds.app(root.content());
        // The [`WindowControl`] gets events that aren't consumed by other controls in the app.
        // Signal app close if we get an Escape or Control+c key event
        if root
            .take_message(&[MSG_KEY])
            .is_some_and(|(_, key)| matches!(key.as_str(), Some("Escape" | "Control+c")))
        {
            *ds.shutdown_flag.lock_change() = true;
        }
        // If we return false, the app closes
        !*ds.shutdown_flag.lock_read(Some(&ctx.refresh_listener()))
    };

    // The retrace element protocol is separate from the Retrace framework itself.  [`RetraceElementAppHandler`]
    // wraps our window remderer to create an element protocol app implementation
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());

    // Given our ElementAppHandler, we create an element protocol presenter to run it on...
    let mut host = RatatuiUiHost::new(errors);
    register_default_widgets(&mut host);

    // ... and run the app.
    host.run(Box::new(handler));
}
