//! The standard control interfaces and the standard design system.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use delegate_trait::{DelegateProvider, delegate_trait};

use crate::core::{ChildPosition, Fragment};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::prop_value::PropValue;

//=============================================================================
// Display control
//=============================================================================

/// The control interface that every control offers: its properties.
///
/// Properties adjust a control's presentation and behaviour beyond what its slots and
/// its component's `at` parameters express.  Every other control trait extends this
/// one, and the display-only components return it directly.
pub trait DisplayControl {
    /// Set a property on the control.  The set of properties that a control supports is
    /// determined by its kind and style, and by the presenter in use.
    ///
    /// It is not an error to set a property that isn't supported by the targeted
    /// control.  It simply won't have the desired effect.
    ///
    /// It is also not an error to set a property with the wrong type of value.  It may
    /// work, or the property may be cleared.
    ///
    /// Callers must generally know that the properties they use are supported.
    ///
    /// Note that no attempt is made to avoid sending the prop to the presenter
    /// unnecessarily by comparing the new value of the property to the old one.  If this
    /// method is called, then the prop will be sent when the control's node is
    /// completed.
    fn set_prop(&self, name: &'static str, value: PropValue<'_>);

    /// Whether the control is new: not yet in the UI, because it was just created or
    /// it's being reused after being archived.
    fn is_new(&self) -> bool;

    /// Set a default property value on the control.
    ///
    /// This is equivalent to [`set_prop`](Self::set_prop) when the control
    /// [`is_new`](Self::is_new), and does nothing otherwise.
    #[inline]
    fn init_prop(&self, name: &'static str, value: PropValue<'_>) {
        if self.is_new() {
            self.set_prop(name, value);
        }
    }

    /// Send an ad-hoc message to the control's presentation.
    ///
    /// Messages travel to the presenter the same way as properties, when the control's
    /// node is completed, but they don't set any state: every message is sent, in
    /// order, even if another with the same name follows it.
    fn send_message(&self, name: &'static str, value: PropValue<'_>);
}

/// Every [`DelegateProvider`] whose delegate target is a `DisplayControl` is a
/// `DisplayControl` itself: the calls are forwarded to the target.  An implementation
/// trait (such as `ElementNodeImpl`) opts its types in by implementing `DisplayControl`
/// for the `dyn` provider trait that `#[delegate_trait(..)]` declares for it.  The
/// other control traits have the same blanket implementation.
impl<T> DisplayControl for T
where
    T: DelegateProvider,
    T::Target: DisplayControl,
{
    #[inline]
    fn set_prop(&self, name: &'static str, value: PropValue<'_>) {
        self.delegate_ref().set_prop(name, value);
    }

    #[inline]
    fn is_new(&self) -> bool {
        self.delegate_ref().is_new()
    }

    #[inline]
    fn send_message(&self, name: &'static str, value: PropValue<'_>) {
        self.delegate_ref().send_message(name, value);
    }
}

impl DisplayControl for InertControl {
    fn set_prop(&self, name: &'static str, value: PropValue<'_>) {
        let _ = (name, value);
    }
    /// Never in the UI, but never new either, so that `init_prop` does nothing.
    fn is_new(&self) -> bool {
        false
    }
    fn send_message(&self, name: &'static str, value: PropValue<'_>) {
        let _ = (name, value);
    }
}

/// Extension methods for [`DisplayControl`] that make it easier to set properties to
/// values of various types, without converting them to [`PropValue`]s first.  Every
/// control has them, through a blanket implementation; bring the trait into scope to
/// use them.
pub trait DisplayControlExt: DisplayControl {
    /// Set a property to a Boolean value.  See [`DisplayControl::set_prop`].
    fn set_bool(&self, name: &'static str, value: bool);
    /// Initialize a property to a Boolean value.  See [`DisplayControl::init_prop`].
    fn init_bool(&self, name: &'static str, value: bool);
    /// Set a property to a numeric value.  See [`DisplayControl::set_prop`].
    fn set_number(&self, name: &'static str, value: f64);
    /// Initialize a property to a numeric value.  See [`DisplayControl::init_prop`].
    fn init_number(&self, name: &'static str, value: f64);
    /// Set a property to a string value.  See [`DisplayControl::set_prop`].
    fn set_str(&self, name: &'static str, value: &str);
    /// Initialize a property to a string value.  See [`DisplayControl::init_prop`].
    fn init_str(&self, name: &'static str, value: &str);
    /// Set a property to a string value, with whitespace trimmed from both ends.  See
    /// [`DisplayControl::set_prop`].
    fn set_trimmed(&self, name: &'static str, value: &str);
    /// Initialize a property to a string value, with whitespace trimmed from both ends.
    /// See [`DisplayControl::init_prop`].
    fn init_trimmed(&self, name: &'static str, value: &str);
    /// Set a property to a copy of an existing value.  This avoids an allocation when
    /// the value is a string.  See [`DisplayControl::set_prop`].
    fn set_copy(&self, name: &'static str, value: &PropValue<'_>);
    /// Initialize a property to a copy of an existing value.  This avoids an allocation
    /// when the value is a string.  See [`DisplayControl::init_prop`].
    fn init_copy(&self, name: &'static str, value: &PropValue<'_>);
}

/// Every control, including a `dyn` control trait object, has the extension methods.
impl<T: DisplayControl + ?Sized> DisplayControlExt for T {
    #[inline]
    fn set_bool(&self, name: &'static str, value: bool) {
        self.set_prop(name, value.into())
    }

    #[inline]
    fn init_bool(&self, name: &'static str, value: bool) {
        self.init_prop(name, value.into());
    }

    #[inline]
    fn set_number(&self, name: &'static str, value: f64) {
        self.set_prop(name, value.into())
    }

    #[inline]
    fn init_number(&self, name: &'static str, value: f64) {
        self.init_prop(name, value.into());
    }

    #[inline]
    fn set_str(&self, name: &'static str, value: &str) {
        self.set_prop(name, value.into())
    }

    #[inline]
    fn init_str(&self, name: &'static str, value: &str) {
        self.init_prop(name, value.into());
    }

    #[inline]
    fn set_trimmed(&self, name: &'static str, value: &str) {
        self.set_prop(name, value.trim().into())
    }

    #[inline]
    fn init_trimmed(&self, name: &'static str, value: &str) {
        self.init_prop(name, value.trim().into());
    }

    #[inline]
    fn set_copy(&self, name: &'static str, value: &PropValue<'_>) {
        self.set_prop(name, value.clone_ref())
    }

    #[inline]
    fn init_copy(&self, name: &'static str, value: &PropValue<'_>) {
        self.init_prop(name, value.clone_ref())
    }
}

//=============================================================================
// Icon and Display
//=============================================================================

/// A component that displays an icon.
pub trait IconComponent: Send + Sync {
    /// Use an icon.
    ///
    /// * `site`: where to put it.
    /// * `name`: the name that identifies the icon image.
    fn at(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl>;
}

impl IconComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        let _ = (site, name);
        InertControl::arc()
    }
}

/// A display-only component that has no children.
pub trait DisplayComponent: Send + Sync {
    /// Use a display component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the type of display component to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl>;
}

impl DisplayComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        let _ = (site, style);
        InertControl::arc()
    }
}

/// A component that displays a datum in a specific format.
///
/// `D` is the type of datum that is formatted, for example `str` or `f64`.
pub trait FormatterComponent<D: ?Sized>: Send + Sync {
    /// Use a formatter.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of formatter to use.
    /// * `data`: the data to format.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &D,
    ) -> Arc<dyn DisplayControl>;
}

impl<D: ?Sized> FormatterComponent<D> for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &D,
    ) -> Arc<dyn DisplayControl> {
        let _ = (site, style, data);
        InertControl::arc()
    }
}

//=============================================================================
// Windows, panels, viewports
//=============================================================================

/// The control interface for windows and panels.  A window receives messages
/// for input events that aren't consumed by its contents.
pub trait WindowControl: DisplayControl {
    /// Get the site of the container contents.
    fn content(&self) -> &dyn ChildPosition;

    /// Was the window clicked, and the click event not consumed by contents
    fn is_clicked(&self) -> bool;

    /// Did the user try to close the window?  Calling this is what lets the user try:
    /// a presenter offers a way to close a window only when it is listened for.  The
    /// window isn't closed, or removed: the application decides what to do, such as
    /// removing it, or asking the user to confirm first.
    fn close_requested(&self) -> bool;

    /// Take the input message that the window received in the previous UI iteration,
    /// if its name is one of `names`, and listen for messages with all of `names`.
    ///
    /// Like other input, a message is only sent when it is listened for, so calling
    /// this is also what enables the messages: see [`MSG_KEY`](crate::MSG_KEY), for
    /// example.  A message with another name is left in place.
    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)>;

    /// Try to take the input focus: activate the window that contains this one, if it
    /// isn't the main window and the presenter can, and give the focus to the
    /// appropriate control in its content.  Which control that is is up to the
    /// presenter, but typically, a control in the window that already has the focus
    /// keeps it, and otherwise the first control in the tab order takes it.
    ///
    /// In the element protocol, this sends a [`MSG_FOCUS`](crate::MSG_FOCUS) message to
    /// the window's element.
    fn take_focus(&self);
}

/// Every [`DelegateProvider`] whose delegate target is a `WindowControl` is a
/// `WindowControl` itself: the calls are forwarded to the target.
impl<T> WindowControl for T
where
    T: DelegateProvider,
    T::Target: WindowControl,
{
    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        self.delegate_ref().content()
    }

    #[inline]
    fn is_clicked(&self) -> bool {
        self.delegate_ref().is_clicked()
    }

    #[inline]
    fn close_requested(&self) -> bool {
        self.delegate_ref().close_requested()
    }

    #[inline]
    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)> {
        self.delegate_ref().take_message(names)
    }

    #[inline]
    fn take_focus(&self) {
        self.delegate_ref().take_focus()
    }
}

impl WindowControl for InertControl {
    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }

    #[inline]
    fn is_clicked(&self) -> bool {
        false
    }

    #[inline]
    fn close_requested(&self) -> bool {
        false
    }

    #[inline]
    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)> {
        let _ = names;
        None
    }

    #[inline]
    fn take_focus(&self) {}
}

/// A window component that captures any input that its contents don't
/// consume and makes it available as messages.  Depending on the style, it
/// may be embedded in its parent layout, or presented as a freely floating
/// window. The following styles should be commonly used by presenters:
/// - `panel`: A window component meant to be embedded in its layout.  It
///   takes the size of its contents.
/// - `layer`: A window component that takes all the space that it's offered
///   and may obscure things behind it.  Typically displayed in a stack
/// - `popup`: A separately floating, user-movable window.  Presenters
///   that can't display popups will typically render this like a layer.
pub trait WindowComponent: Send + Sync {
    /// Use a window.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of window to use.
    /// * `title`: the initial window title.  Some styles won't display this, but
    ///   may still use it as alt/help text.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl>;
}

impl WindowComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        let _ = (site, style, title);
        InertControl::arc()
    }
}

//=============================================================================
// Simple presentation components
//=============================================================================

/// The control interface for a simple container component that displays its children.
pub trait ContainerControl: DisplayControl {
    /// Get the position of the container's contents.
    ///
    /// This may be an alias for one of the [slots](ContainerControl::slot), often the
    /// one named "" ([`SLOT_MAIN`](crate::SLOT_MAIN)), which is the convention used by
    /// the [element protocol](crate#the-element-protocol).
    ///
    /// The returned reference should be used immediately.  When another method is called that
    /// returns `&dyn ChildPosition`, it may return the same reference and just change the slot
    /// it refers to.
    fn content(&self) -> &dyn ChildPosition;

    /// Get a named [`ChildPosition`].
    ///
    /// Containers may have more than one place to put content, and this method provides access
    /// to all of the places that aren't [`ContainerControl::content`], like the title
    /// ([`SLOT_TITLE`](crate::SLOT_TITLE)).  You can put content in any slot you like, but a
    /// container will only render content in the slots that it knows about.  The UI
    /// developer is expected to know the capabilities of the presenter they are using, but
    /// the intermediate machinery is agnostic to those kinds of details.
    ///
    /// Presenters should generally export `&'static str` constants for slots that they support.
    ///
    /// The returned reference should be used immediately.  When another method is called that
    /// returns `&dyn ChildPosition`, it may return the same reference and just change the slot
    /// it refers to.
    fn slot(&self, name: &'static str) -> &dyn ChildPosition;
}

/// Every [`DelegateProvider`] whose delegate target is a `ContainerControl` is a `ContainerControl`
/// itself: the calls are forwarded to the target.
impl<T> ContainerControl for T
where
    T: DelegateProvider,
    T::Target: ContainerControl,
{
    #[inline]
    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.delegate_ref().slot(name)
    }

    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        self.delegate_ref().content()
    }
}

impl ContainerControl for InertControl {
    fn slot(&self, _name: &'static str) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn content(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
}

/// A simple container component that displays its children.
pub trait ContainerComponent: Send + Sync {
    /// Use a container.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of container to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl>;
}

impl ContainerComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl> {
        let _ = (site, style);
        InertControl::arc()
    }
}

/// The control interface for an image.
pub trait ImageControl: DisplayControl {
    /// Get the site for the image description, which will be read by assistive devices,
    /// shown in tool tips, and used for other similar purposes.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site for alternative content that will be shown if the image can't be
    /// shown for some reason.
    fn alt(&self) -> &dyn ChildPosition;
}

/// Every [`DelegateProvider`] whose delegate target is a `ImageControl` is a `ImageControl`
/// itself: the calls are forwarded to the target.
impl<T> ImageControl for T
where
    T: DelegateProvider,
    T::Target: ImageControl,
{
    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn alt(&self) -> &dyn ChildPosition {
        self.delegate_ref().alt()
    }
}

impl ImageControl for InertControl {
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn alt(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
}

/// An image component.
pub trait ImageComponent: Send + Sync {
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

impl ImageComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        let _ = (site, style, src);
        InertControl::arc()
    }
}

/// A sequential list component.
pub trait ListComponent: Send + Sync {
    /// Use a sequential list.
    ///
    /// Use the returned fragment to add each list item in turn.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of list to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment>;
}

impl ListComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        let _ = (site, style);
        InertLocation::arc()
    }
}

/// Control interface for a paginated UI.
///
/// Page numbers are zero-based.
pub trait PageControl: DisplayControl {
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

/// Every [`DelegateProvider`] whose delegate target is a `PageControl` is a `PageControl`
/// itself: the calls are forwarded to the target.
impl<T> PageControl for T
where
    T: DelegateProvider,
    T::Target: PageControl,
{
    #[inline]
    fn set_pages(&self, page_count: usize, page_number: usize) {
        self.delegate_ref().set_pages(page_count, page_number)
    }

    #[inline]
    fn page_count(&self) -> usize {
        self.delegate_ref().page_count()
    }

    #[inline]
    fn page_number(&self) -> usize {
        self.delegate_ref().page_number()
    }

    #[inline]
    fn change_page(&self, page_number: isize) {
        self.delegate_ref().change_page(page_number)
    }

    #[inline]
    fn current_page(&self) -> &dyn ChildPosition {
        self.delegate_ref().current_page()
    }

    #[inline]
    fn prev_page(&self) -> &dyn ChildPosition {
        self.delegate_ref().prev_page()
    }

    #[inline]
    fn next_page(&self) -> &dyn ChildPosition {
        self.delegate_ref().next_page()
    }

    #[inline]
    fn is_changed(&self) -> bool {
        self.delegate_ref().is_changed()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }
}

impl PageControl for InertControl {
    fn set_pages(&self, page_count: usize, page_number: usize) {
        let _ = (page_count, page_number);
    }
    fn page_count(&self) -> usize {
        1
    }
    fn page_number(&self) -> usize {
        0
    }
    fn change_page(&self, page_number: isize) {
        let _ = page_number;
    }
    fn current_page(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn prev_page(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn next_page(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn is_changed(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
}

/// A component that displays one page among more available pages.
pub trait PageComponent: Send + Sync {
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

impl PageComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        let _ = (site, style, id, page_count, initial_page);
        InertControl::arc()
    }
}

/// Control interface for expandable content.
pub trait ExpanderControl: DisplayControl {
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

/// Every [`DelegateProvider`] whose delegate target is a `ExpanderControl` is a `ExpanderControl`
/// itself: the calls are forwarded to the target.
impl<T> ExpanderControl for T
where
    T: DelegateProvider,
    T::Target: ExpanderControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        self.delegate_ref().content()
    }

    #[inline]
    fn set_expanded(&self, expanded: bool) {
        self.delegate_ref().set_expanded(expanded)
    }

    #[inline]
    fn is_expanded(&self) -> bool {
        self.delegate_ref().is_expanded()
    }

    #[inline]
    fn is_changed(&self) -> bool {
        self.delegate_ref().is_changed()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }
}

impl ExpanderControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn content(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn set_expanded(&self, expanded: bool) {
        let _ = expanded;
    }
    fn is_expanded(&self) -> bool {
        false
    }
    fn is_changed(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
}

/// A component that can be toggled to display or hide its contents.
pub trait ExpanderComponent: Send + Sync {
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

impl ExpanderComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        let _ = (site, style, id);
        InertControl::arc()
    }
}

//=============================================================================
// Buttons
//=============================================================================

/// The control interface for a button.
pub trait ButtonControl: DisplayControl {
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

    /// Try to take the input focus.
    ///
    /// In the element protocol, this sends a [`MSG_FOCUS`](crate::MSG_FOCUS) message to
    /// the button's element.
    fn take_focus(&self);
}

/// Every [`DelegateProvider`] whose delegate target is a `ButtonControl` is a `ButtonControl`
/// itself: the calls are forwarded to the target.
impl<T> ButtonControl for T
where
    T: DelegateProvider,
    T::Target: ButtonControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn badge(&self) -> &dyn ChildPosition {
        self.delegate_ref().badge()
    }

    #[inline]
    fn icon(&self) -> &dyn ChildPosition {
        self.delegate_ref().icon()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn is_clicked(&self) -> bool {
        self.delegate_ref().is_clicked()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }

    #[inline]
    fn take_focus(&self) {
        self.delegate_ref().take_focus()
    }
}

impl ButtonControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn badge(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn is_clicked(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
    fn take_focus(&self) {}
}

/// A button component.
pub trait ButtonComponent: Send + Sync {
    /// Use a button.
    ///
    /// * `site`: where to put it.
    /// * `style`: the button style.
    /// * `id`: the button ID.
    fn at(&self, site: &dyn ChildPosition, style: &'static str, id: &str)
    -> Arc<dyn ButtonControl>;
}

impl ButtonComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        let _ = (site, style, id);
        InertControl::arc()
    }
}

//=============================================================================
// Input/Form controls
//=============================================================================

/// Control interface for a component that collects input.
///
/// An input control keeps its own value, which the user changes, and is enabled
/// unless [`set_enabled`](Self::set_enabled) says otherwise.  Its value is always up to
/// date, so a build procedure can read it whenever it needs to.
///
/// `V` is the type of value collected.
pub trait InputControl<V>: DisplayControl {
    /// Get the site of the component's label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the component's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site of the help text that is displayed for the component.
    fn help(&self) -> &dyn ChildPosition;

    /// Get the site of the error message.  Populating this changes the control to an
    /// error state.
    fn error(&self) -> &dyn ChildPosition;

    /// Get the current input value.
    fn value(&self) -> V;

    /// Call `f` with a reference to the current value: like [`value`](Self::value), but
    /// without copying it, which matters for a `String`.
    ///
    /// The control may be locked while `f` runs, so `f` must not call this control's
    /// own methods; using other controls is fine.
    fn with_value(&self, f: &mut dyn FnMut(&V));

    /// Set the current value.
    fn set_value(&self, value: V);

    /// Determine whether or not the control has a determined (non-empty) value.  What
    /// that means depends on `V`; see the component that creates the control.
    fn is_set(&self) -> bool;

    /// Determine if the control has been changed by the user.
    fn is_changed(&self) -> bool;

    /// Set the control to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);

    /// Try to take the input focus.
    ///
    /// In the element protocol, this sends a [`MSG_FOCUS`](crate::MSG_FOCUS) message to
    /// the control's element.
    fn take_focus(&self);
}

/// Every [`DelegateProvider`] whose delegate target is a `InputControl` is a `InputControl`
/// itself: the calls are forwarded to the target.
impl<T, V> InputControl<V> for T
where
    T: DelegateProvider,
    T::Target: InputControl<V>,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn icon(&self) -> &dyn ChildPosition {
        self.delegate_ref().icon()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn help(&self) -> &dyn ChildPosition {
        self.delegate_ref().help()
    }

    #[inline]
    fn error(&self) -> &dyn ChildPosition {
        self.delegate_ref().error()
    }

    #[inline]
    fn value(&self) -> V {
        self.delegate_ref().value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&V)) {
        self.delegate_ref().with_value(f);
    }

    #[inline]
    fn set_value(&self, value: V) {
        self.delegate_ref().set_value(value)
    }

    #[inline]
    fn is_set(&self) -> bool {
        self.delegate_ref().is_set()
    }

    #[inline]
    fn is_changed(&self) -> bool {
        self.delegate_ref().is_changed()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }

    #[inline]
    fn take_focus(&self) {
        self.delegate_ref().take_focus()
    }
}

/// Implement [`InputControl<V>`] inertly for [`InertControl`], with `$value` as
/// the (unset) value.
macro_rules! inert_input_control {
    ($value_type:ty, $value:expr) => {
        impl InputControl<$value_type> for InertControl {
            fn label(&self) -> &dyn ChildPosition {
                InertLocation::as_ref()
            }
            fn icon(&self) -> &dyn ChildPosition {
                InertLocation::as_ref()
            }
            fn description(&self) -> &dyn ChildPosition {
                InertLocation::as_ref()
            }
            fn help(&self) -> &dyn ChildPosition {
                InertLocation::as_ref()
            }
            fn error(&self) -> &dyn ChildPosition {
                InertLocation::as_ref()
            }
            fn value(&self) -> $value_type {
                $value
            }
            fn with_value(&self, f: &mut dyn FnMut(&$value_type)) {
                let v = $value;
                f(&v);
            }

            fn set_value(&self, value: $value_type) {
                let _ = value;
            }
            fn is_set(&self) -> bool {
                false
            }
            fn is_changed(&self) -> bool {
                false
            }
            fn set_enabled(&self, enabled: bool) {
                let _ = enabled;
            }
            fn take_focus(&self) {}
        }
    };
}

inert_input_control!(bool, false);
inert_input_control!(Option<bool>, None);
inert_input_control!(f64, f64::NAN);
inert_input_control!(String, String::new());

/// A component that accepts Boolean or tri-state (`Some(true)`/`Some(false)`/`None`)
/// input.  The control [is set](InputControl::is_set) when its value is not `None`.
pub trait BooleanComponent: Send + Sync {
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

impl BooleanComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        let _ = (site, style, id, required, default_value);
        InertControl::arc()
    }
}

/// A component that accepts a numeric value.  A missing value is represented by NaN,
/// so the control [is set](InputControl::is_set) when its value is not NaN.
pub trait NumberComponent: Send + Sync {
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

impl NumberComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        let _ = (
            site,
            style,
            id,
            required,
            min_value,
            max_value,
            default_value,
        );
        InertControl::arc()
    }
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

/// Every [`DelegateProvider`] whose delegate target is a `StringControl` is a `StringControl`
/// itself: the calls are forwarded to the target.
impl<T> StringControl for T
where
    T: DelegateProvider,
    T::Target: StringControl,
{
    #[inline]
    fn placeholder(&self) -> &dyn ChildPosition {
        self.delegate_ref().placeholder()
    }
}

impl StringControl for InertControl {
    fn placeholder(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
}

/// A component that accepts a string value.
pub trait StringComponent: Send + Sync {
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

impl StringComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        let _ = (site, style, id, required, default_value);
        InertControl::arc()
    }
}

//=============================================================================
// Selector groups - tab bars, radio buttons groups, etc.
//=============================================================================

/// The control interface for a selection group: a set of options, each identified by
/// a value, of which the user selects one or more (which, depends on the style: a radio
/// button group or tab bar allows one, a check box group several).
pub trait SelectionControl: DisplayControl {
    /// Get the site of the selection group label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the selection group's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the group description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Add a new option to the selection group, and return a control interface for that
    /// option's selection control.  The control interface can be used to set or clear
    /// the selection.  Note that setting one option may change the value of others, like
    /// in a radio button group where setting one true will set all others false.
    ///
    /// `is_default` is whether the option is selected when it is first added; after
    /// that, the option keeps its own state until the user or the application changes
    /// it.
    fn add_option(&self, value: &str, is_default: bool) -> Arc<dyn InputControl<bool>>;

    /// Call `f` with each selected value among the options added to the group during
    /// this build, in the order they were added, until it returns `true`.  Returns
    /// whether it did.  Call this after adding the options.
    ///
    /// The values are lent rather than copied.  The group may be locked while `f` runs,
    /// so `f` must not call the group's own methods.  [`SelectionControlExt`] has
    /// simpler queries built on this.
    fn for_selections(&self, f: &mut dyn FnMut(&str) -> bool) -> bool;
}

/// Every [`DelegateProvider`] whose delegate target is a `SelectionControl` is a
/// `SelectionControl` itself: the calls are forwarded to the target.
impl<T> SelectionControl for T
where
    T: DelegateProvider,
    T::Target: SelectionControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn icon(&self) -> &dyn ChildPosition {
        self.delegate_ref().icon()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn add_option(&self, value: &str, is_default: bool) -> Arc<dyn InputControl<bool>> {
        self.delegate_ref().add_option(value, is_default)
    }

    #[inline]
    fn for_selections(&self, f: &mut dyn FnMut(&str) -> bool) -> bool {
        self.delegate_ref().for_selections(f)
    }
}

impl SelectionControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn add_option(&self, value: &str, is_default: bool) -> Arc<dyn InputControl<bool>> {
        let _ = (value, is_default);
        InertControl::arc()
    }
    fn for_selections(&self, _f: &mut dyn FnMut(&str) -> bool) -> bool {
        false
    }
}

/// A selection group component.
pub trait SelectionComponent: Send + Sync {
    /// Use a selection group.  Its options are added through the returned control.
    ///
    /// * `site`: where to put it.
    /// * `style`: the selection group style.
    /// * `id`: the selection group ID.
    /// * `multi`: whether more than one option can be selected at once.  If not,
    ///   selecting an option turns off the one that was selected before.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl>;
}

impl SelectionComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        let _ = (site, style, id, multi);
        InertControl::arc()
    }
}

/// Queries on a [`SelectionControl`]'s selection, built on
/// [`for_selections`](SelectionControl::for_selections).  Every selection control has
/// them, through a blanket implementation; bring the trait into scope to use them.
pub trait SelectionControlExt: SelectionControl {
    /// Get a list of all the selected values among the options added to the group
    /// during this build, in the order they were added.  Some kinds of selection
    /// groups, like radio buttons, can only have one selected value.  Call this after
    /// adding the options.
    fn get_selection(&self) -> Vec<String>;

    /// Return true if the option with the given value was added during this build and
    /// is selected: that is, if the vector returned by
    /// [`get_selection`](Self::get_selection) would contain the given value.
    fn has_selection(&self, value: &str) -> bool;

    /// The first of the selected values that is one of `choices`, if any, as the
    /// choice itself: a group whose options' values are `choices` can be read as a
    /// choice between them.
    fn first_chosen(&self, choices: &[&'static str]) -> Option<&'static str>;
}

impl<T: SelectionControl + ?Sized> SelectionControlExt for T {
    #[inline]
    fn get_selection(&self) -> Vec<String> {
        let mut ret: Vec<String> = Vec::new();
        self.for_selections(&mut |v| {
            ret.push(v.to_owned());
            false
        });
        ret
    }

    #[inline]
    fn has_selection(&self, value: &str) -> bool {
        self.for_selections(&mut |v| v == value)
    }

    fn first_chosen(&self, choices: &[&'static str]) -> Option<&'static str> {
        let mut chosen = None;
        self.for_selections(&mut |value| {
            chosen = choices.iter().copied().find(|choice| *choice == value);
            chosen.is_some()
        });
        chosen
    }
}

// TODO split panel/image comparer

// TODO table

//=============================================================================
// The standard design system
//=============================================================================

/// The standard design system interface: every standard control, offered by one object.
/// This is implemented by the retrace project for all supported presenters.
///
/// Each method places the corresponding standard control, with the same parameters as
/// that component's `at` method.  The default implementations are the no-op components
/// (see [`StandardDSComponents::default`]); an implementation normally gets all the
/// methods from the blanket implementation for [`StandardDSProvider`]s instead.
///
/// A design system is shared by build procedures, which may run on any thread, so it is
/// `Send + Sync`.
pub trait StandardDS: Send + Sync {
    /// Add an icon to the UI.  See [`IconComponent::at`].
    fn icon(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        IconComponent::at(InertComponent::as_ref(), site, name)
    }

    /// Add a display-only component.  See [`DisplayComponent::at`].
    fn display(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        DisplayComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add a formatted string.  See [`FormatterComponent::at`].
    fn string_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        FormatterComponent::<str>::at(InertComponent::as_ref(), site, style, data)
    }

    /// Add a formatted number.  See [`FormatterComponent::at`].
    fn number_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: f64,
    ) -> Arc<dyn DisplayControl> {
        FormatterComponent::<f64>::at(InertComponent::as_ref(), site, style, &data)
    }

    /// Add a window. See [`WindowComponent::at`]
    fn window(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        WindowComponent::at(InertComponent::as_ref(), site, style, title)
    }

    /// Add a container.  See [`ContainerComponent::at`].
    fn container(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerControl> {
        ContainerComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add an image.  See [`ImageComponent::at`].
    fn image(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        ImageComponent::at(InertComponent::as_ref(), site, style, src)
    }

    /// Add a sequential list.  See [`ListComponent::at`].
    fn list(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        ListComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add a page component.  See [`PageComponent::at`].
    fn pages(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        PageComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            page_count,
            initial_page,
        )
    }

    /// Add an expander.  See [`ExpanderComponent::at`].
    fn expander(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        ExpanderComponent::at(InertComponent::as_ref(), site, style, id)
    }

    /// Add a button.  See [`ButtonComponent::at`].
    fn button(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        ButtonComponent::at(InertComponent::as_ref(), site, style, id)
    }

    /// Add a Boolean input.  See [`BooleanComponent::at`].
    fn boolean_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        BooleanComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    /// Add a number input.  See [`NumberComponent::at`].
    #[allow(clippy::too_many_arguments)]
    fn number_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        NumberComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            min_value,
            max_value,
            default_value,
        )
    }

    /// Add a string input.  See [`StringComponent::at`].
    fn string_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        StringComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    /// Add a selection group.  See [`SelectionComponent::at`].
    fn selection(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        SelectionComponent::at(InertComponent::as_ref(), site, style, id, multi)
    }
}

/// Every provider of [`StandardDSComponents`] is a [`StandardDS`], forwarding each
/// method to the corresponding component.
impl<T> StandardDS for T
where
    T: DelegateProvider + Send + Sync,
    T::Target: StandardDSProvider,
{
    fn icon(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .icon_impl
            .at(site, name)
    }

    fn display(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .display_impl
            .at(site, style)
    }

    fn string_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .string_formatter_impl
            .at(site, style, data)
    }

    fn number_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: f64,
    ) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .number_formatter_impl
            .at(site, style, &data)
    }

    fn window(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        self.delegate_ref()
            .standard_components()
            .window_impl
            .at(site, style, title)
    }

    fn container(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerControl> {
        self.delegate_ref()
            .standard_components()
            .container_impl
            .at(site, style)
    }

    fn image(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        self.delegate_ref()
            .standard_components()
            .image_impl
            .at(site, style, src)
    }

    fn list(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        self.delegate_ref()
            .standard_components()
            .list_impl
            .at(site, style)
    }

    fn pages(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        self.delegate_ref().standard_components().page_impl.at(
            site,
            style,
            id,
            page_count,
            initial_page,
        )
    }

    fn expander(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        self.delegate_ref()
            .standard_components()
            .expander_impl
            .at(site, style, id)
    }

    fn button(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        self.delegate_ref()
            .standard_components()
            .button_impl
            .at(site, style, id)
    }

    fn boolean_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        self.delegate_ref().standard_components().boolean_impl.at(
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    fn number_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        self.delegate_ref().standard_components().number_impl.at(
            site,
            style,
            id,
            required,
            min_value,
            max_value,
            default_value,
        )
    }

    fn string_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        self.delegate_ref().standard_components().string_impl.at(
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    fn selection(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        self.delegate_ref()
            .standard_components()
            .selection_impl
            .at(site, style, id, multi)
    }
}

/// The components of the standard design system, which the retrace project implements
/// for every presenter that it supports.
///
/// This is itself a [`StandardDS`] (through [`StandardDSProvider`]), and any other type
/// that provides one is too.  The struct is not exhaustive, so that components can be
/// added: start from [`default`](Self::default), whose components are all no-ops, and
/// replace the ones that are implemented.
#[derive(Clone)]
#[non_exhaustive]
#[delegate_trait(StandardDSProviderDelegate)]
pub struct StandardDSComponents {
    /// The [`IconComponent`] implementation.
    pub icon_impl: Arc<dyn IconComponent>,
    /// The [`DisplayComponent`] implementation.
    pub display_impl: Arc<dyn DisplayComponent>,
    /// The [`FormatterComponent`] implementation for strings.
    pub string_formatter_impl: Arc<dyn FormatterComponent<str>>,
    /// The [`FormatterComponent`] implementation for numbers.
    pub number_formatter_impl: Arc<dyn FormatterComponent<f64>>,
    /// The [`WindowComponent`] implementation.
    pub window_impl: Arc<dyn WindowComponent>,
    /// The [`ContainerComponent`] implementation.
    pub container_impl: Arc<dyn ContainerComponent>,
    /// The [`ImageComponent`] implementation.
    pub image_impl: Arc<dyn ImageComponent>,
    /// The [`ListComponent`] implementation.
    pub list_impl: Arc<dyn ListComponent>,
    /// The [`PageComponent`] implementation.
    pub page_impl: Arc<dyn PageComponent>,
    /// The [`ExpanderComponent`] implementation.
    pub expander_impl: Arc<dyn ExpanderComponent>,
    /// The [`ButtonComponent`] implementation.
    pub button_impl: Arc<dyn ButtonComponent>,
    /// The [`BooleanComponent`] implementation.
    pub boolean_impl: Arc<dyn BooleanComponent>,
    /// The [`NumberComponent`] implementation.
    pub number_impl: Arc<dyn NumberComponent>,
    /// The [`StringComponent`] implementation.
    pub string_impl: Arc<dyn StringComponent>,
    /// The [`SelectionComponent`] implementation.
    pub selection_impl: Arc<dyn SelectionComponent>,
}

/// Every component is the no-op implementation, [`InertComponent`]'s.
impl Default for StandardDSComponents {
    fn default() -> Self {
        Self {
            icon_impl: InertComponent::arc(),
            display_impl: InertComponent::arc(),
            string_formatter_impl: InertComponent::arc(),
            number_formatter_impl: InertComponent::arc(),
            window_impl: InertComponent::arc(),
            container_impl: InertComponent::arc(),
            image_impl: InertComponent::arc(),
            list_impl: InertComponent::arc(),
            page_impl: InertComponent::arc(),
            expander_impl: InertComponent::arc(),
            button_impl: InertComponent::arc(),
            boolean_impl: InertComponent::arc(),
            number_impl: InertComponent::arc(),
            string_impl: InertComponent::arc(),
            selection_impl: InertComponent::arc(),
        }
    }
}

/// A provider of the components of the standard design system.
///
/// A design system implementation gets a blanket implementation of [`StandardDS`] by
/// implementing this trait and declaring `#[delegate_trait(StandardDSProviderDelegate)]`.
#[delegate_trait(StandardDSProviderDelegate)]
pub trait StandardDSProvider {
    /// Get the standard components.
    fn standard_components(&self) -> &StandardDSComponents;
}

impl StandardDSProvider for StandardDSComponents {
    fn standard_components(&self) -> &StandardDSComponents {
        self
    }
}
