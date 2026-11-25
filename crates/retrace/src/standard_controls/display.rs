//! The display control, which every control extends, and the display-only components: icons,
//! displays, and formatters.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::PROP_VALUE;
use super::common::display_only;
use crate::core::ChildPosition;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl};
use crate::prop_value::PropValue;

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
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementIconComponent`].
pub const IFACE_ICON: &str = "icon";
/// Element interface of [`ElementDisplayComponent`].
pub const IFACE_DISPLAY: &str = "display";
/// Element interface of [`ElementStringFormatterComponent`].
pub const IFACE_STRING_FORMATTER: &str = "stringFormatter";
/// Element interface of [`ElementNumberFormatterComponent`].
pub const IFACE_NUMBER_FORMATTER: &str = "numberFormatter";

/// The standard [`IconComponent`]: an [`icon`](IFACE_ICON) element whose style is the
/// icon name.  It has no props or slots.
pub struct ElementIconComponent;

impl IconComponent for ElementIconComponent {
    fn at(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        let Some(node) = display_only(site, IFACE_ICON, name) else {
            return InertControl::arc();
        };
        node
    }
}

/// The standard [`DisplayComponent`]: a [`display`](IFACE_DISPLAY) element whose style
/// completely determines what is displayed.  It has no props or slots.
pub struct ElementDisplayComponent;

impl DisplayComponent for ElementDisplayComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        let Some(node) = display_only(site, IFACE_DISPLAY, style) else {
            return InertControl::arc();
        };
        node
    }
}

/// The node of a formatter element: the datum to format is its `value` prop.
#[delegate_trait(ElementNodeImplDelegate)]
struct FormatterNode {
    base: ElementNodeBase,
    value: Mutex<PropValue<'static>>,
}

impl ElementNodeImpl for FormatterNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl FormatterNode {
    /// Place a formatter with the given interface, style, and value at `site`; `None` if
    /// `site` is ignored.
    fn at(
        site: &dyn ChildPosition,
        iface: &'static str,
        style: &'static str,
        value: PropValue<'_>,
    ) -> Option<Arc<Self>> {
        site.check(
            |old: &Self| {
                if old.base.iface() == iface && old.base.style() == style {
                    old.base.reset();
                    {
                        let mut current = old.value.lock();
                        if *current != value {
                            old.base.set_prop(PROP_VALUE, value.clone());
                            current.set_value(&value);
                        }
                    }
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<Self>| Self {
                    base: ElementNodeBase::new(ctx.clone(), iface, style, weak.clone()),
                    value: Mutex::new(value.clone_static()),
                });
                node.init_props();
                node
            },
        )
    }

    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        self.base
            .init_prop(PROP_VALUE, self.value.lock().clone_ref());
    }
}

/// The standard [`FormatterComponent`] for strings: a
/// [`stringFormatter`](IFACE_STRING_FORMATTER) element whose `value` prop is the string
/// to format.
pub struct ElementStringFormatterComponent;

impl FormatterComponent<str> for ElementStringFormatterComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        let Some(node) = FormatterNode::at(site, IFACE_STRING_FORMATTER, style, data.into()) else {
            return InertControl::arc();
        };
        node
    }
}

/// The standard [`FormatterComponent`] for numbers: a
/// [`numberFormatter`](IFACE_NUMBER_FORMATTER) element whose `value` prop is the number
/// to format.
pub struct ElementNumberFormatterComponent;

impl FormatterComponent<f64> for ElementNumberFormatterComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &f64,
    ) -> Arc<dyn DisplayControl> {
        let Some(node) = FormatterNode::at(site, IFACE_NUMBER_FORMATTER, style, (*data).into())
        else {
            return InertControl::arc();
        };
        node
    }
}
