//! Windows: panels, layers, and popups, which take the input that their content doesn't.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{DisplayControl, MSG_FOCUS, PROP_TITLE};
use crate::core::{ChildPosition, CompletionContext};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::prop_value::PropValue;
use crate::protocol::{INPUT_CLICK, INPUT_REMOVE, SLOT_MAIN};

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
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementWindowComponent`].
pub const IFACE_WINDOW: &str = "window";

/// The node of a window element: the input message it received in the current
/// iteration, if any.
#[delegate_trait(ElementNodeImplDelegate)]
struct WindowNode {
    base: ElementNodeBase,
    input_message: Mutex<Option<(&'static str, PropValue<'static>)>>,
}

impl ElementNodeImpl for WindowNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        if let Some(found) = self.base().input_received(name) {
            *self.input_message.lock() = Some((found, value.clone_static()));
        }
    }
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        let ret = self.base().complete(cx);
        *self.input_message.lock() = None;
        ret
    }
}

impl WindowControl for WindowNode {
    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }
    fn is_clicked(&self) -> bool {
        self.base.has_event(INPUT_CLICK)
    }
    fn close_requested(&self) -> bool {
        self.base.has_event(INPUT_REMOVE)
    }
    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)> {
        for name in names {
            self.base.has_event(name);
        }
        let mut message = self.input_message.lock();
        if message
            .as_ref()
            .is_some_and(|(name, _)| names.contains(name))
        {
            message.take()
        } else {
            None
        }
    }

    fn take_focus(&self) {
        self.base.send_message(MSG_FOCUS, PropValue::Null)
    }
}

/// The standard [`WindowComponent`]: a [`window`](IFACE_WINDOW) element with a
/// [`title`](PROP_TITLE) property and the main slot for its content.
pub struct ElementWindowComponent;

impl WindowComponent for ElementWindowComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        let Some(ret) = site.check(
            |old: &WindowNode| {
                if old.base.style() == style {
                    old.base.reset();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<WindowNode>| WindowNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_WINDOW, style, weak.clone()),
                    input_message: Mutex::new(None),
                })
            },
        ) else {
            return InertControl::arc();
        };
        if !title.is_empty() {
            ret.init_prop(PROP_TITLE, title.into());
        }
        ret
    }
}
