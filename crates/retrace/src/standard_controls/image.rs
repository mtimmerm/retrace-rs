//! Images.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{DisplayControl, PROP_SRC, SLOT_ALT, SLOT_DESCRIPTION};
use crate::core::ChildPosition;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};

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

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementImageComponent`].
pub const IFACE_IMAGE: &str = "image";

/// The node of an image element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ImageNode {
    base: ElementNodeBase,
    src: Mutex<Option<String>>,
}

impl ImageNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let src = self.src.lock();
        self.base.init_prop(PROP_SRC, src.as_deref().into());
    }
}

impl ElementNodeImpl for ImageNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ImageControl for ImageNode {
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }
    fn alt(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ALT)
    }
}

/// The standard [`ImageComponent`]: an [`image`](IFACE_IMAGE) element whose style
/// determines cropping, scaling, etc., whose `src` prop is the image source or
/// identifier, and with `description` and `alt` slots.
pub struct ElementImageComponent;

impl ImageComponent for ElementImageComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        let Some(node) = site.check(
            |old: &ImageNode| {
                if old.base.style() == style {
                    old.base.reset();
                    {
                        let mut current = old.src.lock();
                        if current.as_deref() != src {
                            old.base.set_prop(PROP_SRC, src.into());
                            *current = src.map(str::to_owned);
                        }
                    }
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ImageNode>| ImageNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_IMAGE, style, weak.clone()),
                    src: Mutex::new(src.map(str::to_owned)),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
