//! Selection groups: tab bars, radio button groups, check box groups, and the like.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::input::{InputBase, SelectionOptionNode};
use super::{
    DisplayControl, IFACE_SELECTION_OPTION, InputControl, SLOT_DESCRIPTION, SLOT_ICON, SLOT_LABEL,
};
use crate::core::{ChildPosition, CompletionContext, MappedFragment};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::{INPUT_VALUE, SLOT_MAIN};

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

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementSelectionComponent`].
pub const IFACE_SELECTION_GROUP: &str = "selectionGroup";

/// The mutable state of a selection group node.
struct SelectionState {
    /// The options added during the build in progress, in order.  Each keeps its own
    /// selected state.
    option_list: Vec<Arc<SelectionOptionNode>>,
    /// The fragment of options in the main slot, for the build in progress.
    options: Option<Arc<dyn MappedFragment>>,
    /// In a group that allows only one selection, the option the user just selected,
    /// if any: the others are turned off as they are added in the build in progress.
    /// Cleared when the build is complete.
    prev_exclusive: Option<Arc<SelectionOptionNode>>,
}

/// The node of a selection group element.  Its options are
/// [`selectionOption`](IFACE_SELECTION_OPTION) elements in its main slot, keyed by
/// value; what is selected is the state of those options.
#[delegate_trait(ElementNodeImplDelegate)]
struct SelectionGroupNode {
    base: ElementNodeBase,
    /// The group's ID: the prefix of its options' IDs.
    id: String,
    state: Mutex<SelectionState>,
}

impl ElementNodeImpl for SelectionGroupNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
    /// Complete the element, then forget the option the user selected: it is only
    /// needed while the options are added.
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        let ret = self.base().complete(cx);
        self.state.lock().prev_exclusive.take();
        ret
    }

    /// Archive the element, and let go of the option the user selected.
    fn archive_impl(&self) {
        self.base().archive();
        self.state.lock().prev_exclusive.take();
    }
}

impl SelectionGroupNode {
    /// Start a build: the options are placed in a fresh mapped fragment, so that those
    /// not added again are archived.
    ///
    /// Unless the group allows `multi`ple selections, find the option the user just
    /// selected, if any: the others are turned off as they are added again.  The
    /// options from the last build haven't been reset yet, so input they received since
    /// then is still marked on them.  Selections the application made are left alone.
    fn start_build(&self, multi: bool) {
        let mut st = self.state.lock();
        if !multi {
            // Mutual exclusion applies to what the user selects: an option that is on,
            // and was turned on since the last build.
            st.prev_exclusive = st
                .option_list
                .iter()
                .find(|option| {
                    option.input.state.lock().value
                        && option.input.base.has_event_incoming(INPUT_VALUE)
                })
                .cloned();
        }
        st.options = Some(self.base.slot(SLOT_MAIN).mapped());
        st.option_list.clear();
    }
}

impl SelectionControl for SelectionGroupNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }
    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    /// Add the option as the next element in the main slot, reusing the one with the
    /// same value from the previous build.  A new option is selected if `is_default`;
    /// an option's ID is the group's ID and the value, separated by a slash.
    fn add_option(&self, value: &str, is_default: bool) -> Arc<dyn InputControl<bool>> {
        let (options, prev_exclusive) = {
            let mut st = self.state.lock();
            (
                st.options
                    .get_or_insert_with(|| self.base.slot(SLOT_MAIN).mapped())
                    .clone(),
                st.prev_exclusive.clone(),
            )
        };
        let style = self.base.style();
        let option_id = format!("{}/{}", self.id, value);
        let node = options.next(value).reuse_or_set(
            |old: &SelectionOptionNode| {
                if !old.input.try_reset(style, &option_id, false, |_| {}) {
                    return false;
                }
                // Reusing the old node.  If a different mutually exclusive selection was
                // made in the previous iteration and the old node is selected, then deselect it
                if let Some(pex) = prev_exclusive
                    && pex.option_value != old.option_value
                    && old.input.state.lock().value
                {
                    old.set_value(false);
                }
                true
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<SelectionOptionNode>| SelectionOptionNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_SELECTION_OPTION,
                        style,
                        weak.clone(),
                        &option_id,
                        false,
                        is_default,
                    ),
                    option_value: value.to_owned(),
                })
            },
        );
        self.state.lock().option_list.push(node.clone());
        node
    }

    /// The options added during this build are visited in order; the group is locked
    /// while `f` runs.
    fn for_selections(&self, f: &mut dyn FnMut(&str) -> bool) -> bool {
        self.state
            .lock()
            .option_list
            .iter()
            .filter(|option| option.value())
            .any(|option| f(&option.option_value))
    }
}

/// The standard [`SelectionComponent`]: a [`selectionGroup`](IFACE_SELECTION_GROUP)
/// element with `label`, `icon`, and `description` slots, and its options in the main
/// slot.  The group's `id` isn't sent to the presenter: it identifies the group's
/// node, and prefixes its options' IDs.  Each option is a [`selectionOption`](IFACE_SELECTION_OPTION)
/// element in the group's style, with the props, slots, and `valueChange` event of a
/// Boolean input; its `id` is the group's ID and the option value, separated by a
/// slash.
///
/// What is selected is the state of the options added during the build.  An option
/// left out of a build is archived, and comes back in its default state if it is
/// added again later.
pub struct ElementSelectionComponent;

impl SelectionComponent for ElementSelectionComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        let Some(node) = site.check(
            |old: &SelectionGroupNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.start_build(multi);
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<SelectionGroupNode>| SelectionGroupNode {
                    base: ElementNodeBase::new(
                        ctx.clone(),
                        IFACE_SELECTION_GROUP,
                        style,
                        weak.clone(),
                    ),
                    id: id.to_owned(),
                    state: Mutex::new(SelectionState {
                        options: None,
                        option_list: Vec::new(),
                        prev_exclusive: None,
                    }),
                });
                node.start_build(multi);
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

