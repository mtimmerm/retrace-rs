//! The "standard" control interfaces and component types that the Retrace project
//! implements for any presenter that it supports.
//!
//! Each kind of standard control is described by two traits:
//!
//! - A *component* trait (for example [`ButtonComponent`]) with an `at` method that
//!   places the control at a [`ChildPosition`] in the UI, creating a new node there or
//!   reusing the one that is already there.  A component object implements exactly one
//!   of these traits; a *design system* is a collection of such objects, one for each
//!   kind of control, which build procedures call.
//! - A *control* trait (for example [`ButtonControl`]) that `at` returns, through which
//!   the build procedure fills in the control's slots, reads input, and adjusts its
//!   presentation for the rest of the build.
//!
//! The `element` implementations of these traits (which use the element protocol and so
//! work with any element presenter that supports the standard element interfaces) are
//! provided separately.
//!
//! If an application isn't very small, then it should generally define its own design
//! system, which will often be an extension of the standard one: an aggregate of the
//! standard component objects plus the application's own.
//!
//! # Conventions
//!
//! - The `site` parameter of every `at` method is where the control goes.
//! - A `style` selects among the kinds of control of that type that the presenter
//!   supports.  Which values are meaningful depends on the presenter in use.  Styles are
//!   `&'static str` because they are never dynamically constructed.
//! - An `id` identifies an interactive control to the presenter (for automation,
//!   accessibility, and so on).  Controls within a composite control may have IDs that
//!   are derived from it.
//! - Slot accessors on a control (for example `label`) return the [`ChildPosition`] of
//!   that part of the control, which belongs to the control's node and stays valid for
//!   as long as the control does.  Slots that a particular style doesn't display can be
//!   left empty or filled; the content simply won't be shown.
//! - `is_changed` and similar queries report user input received during the previous UI
//!   iteration.  Calling such a query is also what enables the input: a control whose
//!   input isn't read will usually be presented as disabled.
//!
//! # Example
//!
//! A build procedure written against the standard traits, so that it works with any
//! design system:
//!
//! ```
//! use retrace::standard_controls::{ButtonComponent, StringComponent};
//! use retrace::core::ChildPosition;
//!
//! pub struct MyDesignSystem {
//!     pub button: Box<dyn ButtonComponent>,
//!     pub string: Box<dyn StringComponent>,
//! }
//!
//! fn name_form(site: &dyn ChildPosition, ds: &MyDesignSystem, name: &mut String) {
//!     let form = site.fragment();
//!
//!     let input = ds.string.at(form.next(), "text", "name", true, "");
//!     input.label().text("Name");
//!     if input.is_changed() {
//!         *name = input.value();
//!     }
//!
//!     let ok = ds.button.at(form.next(), "primary", "ok");
//!     ok.label().text("OK");
//!     ok.set_enabled(!name.is_empty());
//!     if ok.is_clicked() {
//!         println!("Hello, {name}!");
//!     }
//! }
//! ```

use std::sync::Arc;

use crate::core::{ChildPosition, Fragment};

//=============================================================================
// Icon and Display
//=============================================================================

/// A component that displays an icon.
pub trait IconComponent {
    /// Use an icon.
    ///
    /// * `site`: where to put it.
    /// * `name`: the name that identifies the icon image.
    fn at(&self, site: &dyn ChildPosition, name: &'static str);
}

/// A display-only component that has no children.
pub trait DisplayComponent {
    /// Use a display component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the type of display component to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str);
}

/// A component that displays a datum in a specific format.
///
/// `D` is the type of datum that is formatted, for example `str` or `f64`.
pub trait FormatterComponent<D: ?Sized> {
    /// Use a formatter.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of formatter to use.
    /// * `data`: the data to format.
    fn at(&self, site: &dyn ChildPosition, style: &'static str, data: &D);
}

//=============================================================================
// Simple presentation components
//=============================================================================

/// The control interface for a simple container component that displays its children.
pub trait ContainerControl {
    /// Get the site of the container title.  Not all containers will display this.
    fn title(&self) -> &dyn ChildPosition;

    /// Get the site of the container contents.
    fn content(&self) -> &dyn ChildPosition;
}

/// A simple container component that displays its children.
pub trait ContainerComponent {
    /// Use a container.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of container to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl>;
}

/// The control interface for an image.
pub trait ImageControl {
    /// Get the site for the image description, which will be read by assistive devices,
    /// shown in tool tips, and used for other similar purposes.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site for alternative content that will be shown if the image can't be
    /// shown for some reason.
    fn alt(&self) -> &dyn ChildPosition;
}

/// An image component.
pub trait ImageComponent {
    /// Use an image.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of image (determines cropping, scaling, etc.).  Which
    ///   values are supported depends on the presenter being used.
    /// * `src`: the image source or identifier.  The presenter must know how to
    ///   interpret this based on the style; an HTML presenter would use a URL here.  If
    ///   this is `None`, or if an image can't be determined, the `alt` content will be
    ///   displayed instead.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl>;
}

/// A sequential list component.
pub trait ListComponent {
    /// Use a sequential list.
    ///
    /// Use the returned fragment to add each list item in turn.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of list to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment>;
}

/// Control interface for a paginated UI.
///
/// Page numbers are zero-based.
pub trait PageControl {
    /// Set the number of available pages and the current page number.
    ///
    /// The current page is *moved* to its new page number.  Calling this method doesn't
    /// affect the current page display.  It just changes the presentation of *which*
    /// page it is.
    ///
    /// * `page_count`: number of pages.  Must be >= 1.
    /// * `page_number`: current page number.  Must be < `page_count`.
    fn set_pages(&self, page_count: usize, page_number: usize);

    /// Get the current page count.
    fn page_count(&self) -> usize;

    /// Get the current page number.
    fn page_number(&self) -> usize;

    /// Set the current page number.
    ///
    /// * `page_number`: new page number.  This will be clamped into range if it is less
    ///   than 0 or not less than [`page_count`](Self::page_count), which is why it is
    ///   signed: the caller may simply add or subtract from the current page number.
    fn change_page(&self, page_number: isize);

    /// Get the site of the current page contents.
    fn current_page(&self) -> &dyn ChildPosition;

    /// Get the site of the previous page's contents.  Many implementations won't display
    /// this, but some will use it to show a smooth transition when changing pages.
    fn prev_page(&self) -> &dyn ChildPosition;

    /// Get the site of the next page's contents.  Many implementations won't display
    /// this, but some will use it to show a smooth transition when changing pages.
    fn next_page(&self) -> &dyn ChildPosition;

    /// Determine whether or not the current page number has been changed by the user.
    fn is_changed(&self) -> bool;

    /// Set the pagination controls to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);
}

/// A component that displays one page among more available pages.
pub trait PageComponent {
    /// Use a page component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of page component to use.
    /// * `id`: the ID of the page component.  Pagination controls within the component
    ///   may have IDs that are derived from this.
    /// * `page_count`: initial count of pages.  Must be >= 1.
    /// * `initial_page`: initial page number.  Must be < `page_count`.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl>;
}

/// Control interface for expandable content.
pub trait ExpanderControl {
    /// Get the site of the component's label area, which is displayed whether or not the
    /// content is visible.
    fn label(&self) -> &dyn ChildPosition;

    /// Get a site for the description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site of the contents, whether or not they're shown.
    ///
    /// Note that you don't need to call this method if
    /// [`is_expanded`](Self::is_expanded) is false.  If `is_expanded` is false, and you
    /// don't call this method, then the current contents will be remembered.
    fn content(&self) -> &dyn ChildPosition;

    /// Set whether or not the content is displayed.
    fn set_expanded(&self, expanded: bool);

    /// Determine whether or not the content is displayed.
    fn is_expanded(&self) -> bool;

    /// Determine whether or not the user has expanded or collapsed the content.
    fn is_changed(&self) -> bool;

    /// Enable or disable expansion.
    fn set_enabled(&self, enabled: bool);
}

/// A component that can be toggled to display or hide its contents.
pub trait ExpanderComponent {
    /// Use an expander component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of expander component to use.
    /// * `id`: the ID of the expander component.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl>;
}

//=============================================================================
// Buttons
//=============================================================================

/// The control interface for a button.
pub trait ButtonControl {
    /// Get the site of the button label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the button's badge, if any.  Not all types of button can display
    /// this.
    fn badge(&self) -> &dyn ChildPosition;

    /// Get the site of the button's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the button description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Was the button clicked?
    ///
    /// For common button styles, if this is not called, then the button will be
    /// disabled in the UI.
    fn is_clicked(&self) -> bool;

    /// Set the button to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);
}

/// A button component.
pub trait ButtonComponent {
    /// Use a button.
    ///
    /// * `site`: where to put it.
    /// * `style`: the button style.
    /// * `id`: the button ID.
    fn at(&self, site: &dyn ChildPosition, style: &'static str, id: &str)
    -> Arc<dyn ButtonControl>;
}

//=============================================================================
// Input/Form controls
//=============================================================================

/// Control interface for a component that collects input.
///
/// Note that, unless [`set_enabled`](Self::set_enabled) is called, the enabled/disabled
/// state of an input control is usually determined automatically.  The control will be
/// enabled if [`is_changed`](Self::is_changed), [`value`](Self::value), or another
/// method that responds to input is called.
///
/// `V` is the type of value collected.
pub trait InputControl<V> {
    /// Get the site of the component's label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get a site for the description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site of the help text that is displayed for the component.
    fn help(&self) -> &dyn ChildPosition;

    /// Get the site of the error message.  Populating this changes the control to an
    /// error state.
    fn error(&self) -> &dyn ChildPosition;

    /// Get the current input value.
    fn value(&self) -> V;

    /// Set the current value.
    fn set_value(&self, value: V);

    /// Determine whether or not the control has a determined (non-empty) value.  What
    /// that means depends on `V`; see the component that creates the control.
    fn is_set(&self) -> bool;

    /// Determine if the control has been changed by the user.
    fn is_changed(&self) -> bool;

    /// Set the control to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);
}

/// A component that accepts Boolean or tri-state (`Some(true)`/`Some(false)`/`None`)
/// input.  The control [is set](InputControl::is_set) when its value is not `None`.
pub trait BooleanComponent {
    /// Use a Boolean component.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of Boolean component.
    /// * `id`: the component ID.
    /// * `required`: change the presentation to require a non-`None` value.  Note that
    ///   for some kinds of control, this doesn't actually make sure that a value is
    ///   entered.  If the default value is `None`, and the user does not enter one, then
    ///   the caller should check for a value and show an error if it is missing.  If
    ///   this is set and the default value is *not* `None`, then the UI may not have a
    ///   `None` state at all.
    /// * `default_value`: the initial value to use when the component is first created.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>>;
}

/// A component that accepts a numeric value.  A missing value is represented by NaN,
/// so the control [is set](InputControl::is_set) when its value is not NaN.
pub trait NumberComponent {
    /// Use a number component.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of number component.
    /// * `id`: the component ID.
    /// * `required`: change the presentation to require a non-NaN value.  Note that for
    ///   some kinds of control, this doesn't actually make sure that a value is entered.
    ///   If the default value is NaN, and the user does not enter one, then the caller
    ///   should check for a value and show an error if it is missing.  If this is set
    ///   and the default value is *not* NaN, then the UI may not have an empty state at
    ///   all.
    /// * `min_value`: the smallest value that the control can hold.
    /// * `max_value`: the largest value that the control can hold.
    /// * `default_value`: the initial value to use when the component is first created.
    #[allow(clippy::too_many_arguments)]
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>>;
}

/// The control interface for string input.  The control
/// [is set](InputControl::is_set) when its value is not empty.
pub trait StringControl: InputControl<String> {
    /// Get the site of the component's placeholder text.
    ///
    /// The content in here will be displayed in place of the input value if the input is
    /// empty.  Some kinds of controls will ignore all content except text in here.
    fn placeholder(&self) -> &dyn ChildPosition;
}

/// A component that accepts a string value.
pub trait StringComponent {
    /// Use a string input component.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of string input component.
    /// * `id`: the component ID.
    /// * `required`: change the presentation to require a non-empty value.  Note that
    ///   this doesn't actually make sure that a value is entered.
    /// * `default_value`: the initial value to use when the component is first created.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl>;
}

// TODO select/radio options with icons and individual disable, instructions

// TODO resize observer

// TODO split panel/image comparer

// TODO table
