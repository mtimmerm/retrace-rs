//! Inputs: components that collect a value, of a Boolean, a number, or a string.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{
    DisplayControl, MSG_FOCUS, PROP_ENABLED, PROP_ID, PROP_MAX_VALUE, PROP_MIN_VALUE,
    PROP_REQUIRED, PROP_VALUE, SLOT_DESCRIPTION, SLOT_ERROR, SLOT_HELP, SLOT_ICON, SLOT_LABEL,
    SLOT_PLACEHOLDER,
};
use crate::core::{BuildContext, ChildPosition};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::prop_value::PropValue;
use crate::protocol::INPUT_VALUE;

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
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementBooleanComponent`].
pub const IFACE_BOOLEAN_INPUT: &str = "booleanInput";
/// Element interface of [`ElementNumberComponent`].
pub const IFACE_NUMBER_INPUT: &str = "numberInput";
/// Element interface of [`ElementStringComponent`].
pub const IFACE_STRING_INPUT: &str = "stringInput";
/// Element interface of the options of an
/// [`ElementSelectionComponent`](crate::ElementSelectionComponent).
pub const IFACE_SELECTION_OPTION: &str = "selectionOption";

/// The mutable state shared by the input nodes, with the value of type `V`.
pub struct InputState<V> {
    /// If this is true, then it's an error if the input isn't filled out
    pub required: bool,
    /// The current value
    pub value: V,
    /// True if the component is enabled
    pub enabled: bool,
}

/// The behaviour shared by the input nodes, over a state lock.
///
/// The `InputControl` methods that don't depend on the value type are written once here;
/// each input node's `InputControl` implementation forwards to them.
pub struct InputBase<V> {
    /// The ElementNodeBase
    pub base: ElementNodeBase,
    /// The input control's ID 
    pub id: String,
    /// The current state of the control
    pub state: Mutex<InputState<V>>,
}

impl<V: PartialEq + Clone + Into<PropValue<'static>>> InputBase<V> {
    /// Create the base for an input element, and queue its initial props.
    pub fn new(
        ctx: Arc<dyn BuildContext>,
        iface: &'static str,
        style: &'static str,
        handler: Weak<dyn crate::element::ElementInputHandler>,
        id: &str,
        required: bool,
        default_value: V,
    ) -> Self {
        let base = ElementNodeBase::new(ctx, iface, style, handler);
        // Always enable the value listener, because we have a `value()` method
        // that always needs to be accurate
        base.has_event(INPUT_VALUE);
        let input = Self {
            base,
            id: id.to_owned(),
            state: Mutex::new(InputState {
                required,
                value: default_value,
                enabled: true,
            }),
        };
        input.init_props();
        input
    }

    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base.init_prop(PROP_REQUIRED, state.required.into());
        self.base.init_prop(PROP_VALUE, state.value.clone().into());
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }

    /// The reuse check and reset shared by the input `at` methods: if the style and ID
    /// match, reset the node and apply the (possibly changed) parameters, and let
    /// `extra` apply any others.  The value is kept: the default value only applies
    /// when the node is created.
    pub fn try_reset(
        &self,
        style: &'static str,
        id: &str,
        required: bool,
        extra: impl FnOnce(&mut InputState<V>),
    ) -> bool {
        if self.base.style() != style || self.id != id {
            return false;
        }
        self.base.reset();
        {
            let mut state = self.state.lock();
            if state.required != required {
                self.base.set_prop(PROP_REQUIRED, required.into());
                state.required = required;
            }
            extra(&mut state);
        }
        self.init_props();
        // Always enable the value listener, because we have a `value()` method
        // that always needs to be accurate
        self.base.has_event(INPUT_VALUE);
        true
    }

    /// Get the current value and register a listener for its changes
    pub fn value(&self) -> V {
        self.base.has_event(INPUT_VALUE);
        self.state.lock().value.clone()
    }

    /// Send the current value to a function without cloning it
    pub fn with_value<F: FnMut(&V) + ?Sized>(&self, f: &mut F) {
        let guard = self.state.lock();
        f(&guard.value);
    }

    /// Set the current value.  This will update the element via the PROP_VALUE property.
    pub fn set_value(&self, value: V) {
        let mut state = self.state.lock();
        if state.value != value {
            self.base.set_prop(PROP_VALUE, value.clone().into());
            state.value = value;
        }
    }

    /// Check to see if the value is changed, and register a listener for it
    pub fn is_changed(&self) -> bool {
        self.base.has_event(INPUT_VALUE)
    }

    /// Enable or disable the control
    pub fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }

    /// Record a value entered by the user.
    pub fn input_value(&self, value: V) {
        self.state.lock().value = value;
    }
}

/// Implement the parts of [`InputControl`] that every input node shares, forwarding to
/// its `InputBase` in the field `input`.
macro_rules! shared_input_control {
    () => {
        fn label(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_LABEL)
        }
        fn icon(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_ICON)
        }
        fn description(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_DESCRIPTION)
        }
        fn help(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_HELP)
        }
        fn error(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_ERROR)
        }
        fn is_changed(&self) -> bool {
            self.input.is_changed()
        }
        fn set_enabled(&self, enabled: bool) {
            self.input.set_enabled(enabled)
        }
        fn take_focus(&self) {
            self.input.base.send_message(MSG_FOCUS, PropValue::Null)
        }
    };
}

// ---- Boolean -----------------------------------------------------------------

/// The node of a Boolean input element.
#[delegate_trait(ElementNodeImplDelegate)]
struct BooleanNode {
    input: InputBase<Option<bool>>,
}

impl ElementNodeImpl for BooleanNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_bool()
        {
            self.input.input_value(Some(value));
        }
        self.base().input_received(name);
    }
}

impl InputControl<Option<bool>> for BooleanNode {
    shared_input_control!();

    fn value(&self) -> Option<bool> {
        self.input.value()
    }

    fn set_value(&self, value: Option<bool>) {
        self.input.set_value(value)
    }

    fn with_value(&self, f: &mut dyn FnMut(&Option<bool>)) {
        self.input.with_value(f);
    }

    fn is_set(&self) -> bool {
        self.input.value().is_some()
    }
}

/// The standard [`BooleanComponent`]: a [`booleanInput`](IFACE_BOOLEAN_INPUT) element
/// with `id`, `required`, `value`, and `enabled` props; `label`, `description`, `help`,
/// and `error` slots; and a `valueChange` event.
pub struct ElementBooleanComponent;

impl BooleanComponent for ElementBooleanComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        let Some(node) = site.check(
            |old: &BooleanNode| old.input.try_reset(style, id, required, |_| {}),
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<BooleanNode>| BooleanNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_BOOLEAN_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value,
                    ),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

// ---- Number ------------------------------------------------------------------

/// The node of a number input element.  Besides the shared input state it has the
/// `minValue` and `maxValue` props.
#[delegate_trait(ElementNodeImplDelegate)]
struct NumberNode {
    input: InputBase<f64>,
    range: Mutex<(f64, f64)>,
}

impl ElementNodeImpl for NumberNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_number()
        {
            self.input.input_value(value);
        }
        self.base().input_received(name);
    }
}

impl NumberNode {
    /// Queue the range props, for when the element is created.  See
    /// [`InputBase::init_props`].
    fn init_range(&self) {
        let (min_value, max_value) = *self.range.lock();
        self.input.base.init_prop(PROP_MIN_VALUE, min_value.into());
        self.input.base.init_prop(PROP_MAX_VALUE, max_value.into());
    }

    /// Apply new range props, sending those that change.
    fn set_range(&self, min_value: f64, max_value: f64) {
        let mut range = self.range.lock();
        if range.0 != min_value {
            self.input.base.set_prop(PROP_MIN_VALUE, min_value.into());
            range.0 = min_value;
        }
        if range.1 != max_value {
            self.input.base.set_prop(PROP_MAX_VALUE, max_value.into());
            range.1 = max_value;
        }
    }
}

impl InputControl<f64> for NumberNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> f64 {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&f64)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: f64) {
        self.input.set_value(value)
    }

    #[inline]
    fn is_set(&self) -> bool {
        !self.input.value().is_nan()
    }
}

/// The standard [`NumberComponent`]: a [`numberInput`](IFACE_NUMBER_INPUT) element
/// with `id`, `required`, `value`, `minValue`, `maxValue`, and `enabled` props;
/// `label`, `description`, `help`, and `error` slots; and a `valueChange` event.
pub struct ElementNumberComponent;

impl NumberComponent for ElementNumberComponent {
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
    ) -> Arc<dyn InputControl<f64>> {
        let Some(node) = site.check(
            |old: &NumberNode| {
                let reused = old
                    .input
                    .try_reset(style, id, required, |_| old.set_range(min_value, max_value));
                if reused {
                    old.init_range();
                }
                reused
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<NumberNode>| NumberNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_NUMBER_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value,
                    ),
                    range: Mutex::new((min_value, max_value)),
                });
                node.init_range();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

// ---- String ------------------------------------------------------------------

/// The node of a string input element.
#[delegate_trait(ElementNodeImplDelegate)]
struct StringNode {
    input: InputBase<String>,
}

impl ElementNodeImpl for StringNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_str()
        {
            self.input.input_value(value.to_owned());
        }
        self.base().input_received(name);
    }
}

impl InputControl<String> for StringNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> String {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&String)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: String) {
        self.input.set_value(value)
    }

    #[inline]
    fn is_set(&self) -> bool {
        !self.input.state.lock().value.is_empty()
    }
}

impl StringControl for StringNode {
    fn placeholder(&self) -> &dyn ChildPosition {
        self.input.base.slot(SLOT_PLACEHOLDER)
    }
}

/// The standard [`StringComponent`]: a [`stringInput`](IFACE_STRING_INPUT) element
/// with `id`, `required`, `value`, and `enabled` props; `label`, `description`, `help`,
/// `error`, and `placeholder` slots; and a `valueChange` event.
pub struct ElementStringComponent;

impl StringComponent for ElementStringComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        let Some(node) = site.check(
            |old: &StringNode| old.input.try_reset(style, id, required, |_| {}),
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<StringNode>| StringNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_STRING_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value.to_owned(),
                    ),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

/// The node of a selection option element: a Boolean input whose value is whether the
/// option is selected, reported to its group.
#[delegate_trait(ElementNodeImplDelegate)]
pub(super) struct SelectionOptionNode {
    pub(super) input: InputBase<bool>,
    /// The option's value in the group.
    pub(super) option_value: String,
}

impl ElementNodeImpl for SelectionOptionNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(selected) = value.as_bool()
        {
            self.input.input_value(selected);
        }
        self.base().input_received(name);
    }
}

impl InputControl<bool> for SelectionOptionNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> bool {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&bool)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: bool) {
        self.input.set_value(value);
    }

    /// An option is set when it is selected.
    #[inline]
    fn is_set(&self) -> bool {
        self.input.value()
    }
}
