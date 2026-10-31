//! The standard containers: elements that lay the children in their main slot out, and
//! route input to them.
//!
//! - [`RowElement`] arranges its children horizontally.  Each is rendered at the row's
//!   full height, with its width determined by
//!   [`allocate_space`].
//! - [`ColElement`] does the same vertically: each child is rendered at the column's
//!   full width, with its height determined by `allocate_space`.
//! - [`StackElement`] renders all of its children in the same place, in order, so that
//!   the last child renders on top of the others.
//!
//! All three are built on [`Children`] for input routing, and determine what they need
//! to render while determining their constraints (see the
//! [widget module docs](crate::widget#layout)).

use std::marker::PhantomData;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use ratatui::widgets::{Paragraph, Widget};
use retrace::protocol::{ElementId, SLOT_MAIN};

use crate::constraints::{LayoutConstraints, SizeConstraint, allocate_space};
use crate::container::Children;
use crate::widget::{
    ElementWidget, ElementWidgetImpl, FocusEvent, SlotItem, TerminalMetrics, WidgetBase,
    WidgetEvent, rect_center,
};

//=============================================================================
// Items
//=============================================================================

/// The number of lines in a run of text.
fn text_lines(text: &str) -> u16 {
    text.lines().count().max(1) as u16
}

/// The width of the widest line in a run of text, in characters.
fn text_width(text: &str) -> u16 {
    text.lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as u16
}

/// The constraint of `item` in `direction`: text takes exactly the lines (or columns) it
/// needs; an element reports its own constraints.
pub fn item_constraint(
    item: &SlotItem,
    direction: Direction,
    metrics: &TerminalMetrics,
) -> SizeConstraint {
    match item {
        SlotItem::Element(element) => element.layout_constraints(metrics).along(direction),
        SlotItem::Text(text) => SizeConstraint::fixed(match direction {
            Direction::Vertical => text_lines(text),
            Direction::Horizontal => text_width(text),
        }),
    }
}

/// Render `item` into `area`.
fn render_item(item: &SlotItem, area: Rect, buf: &mut Buffer) {
    match item {
        SlotItem::Element(element) => element.render(area, buf),
        SlotItem::Text(text) => Paragraph::new(text.as_ref()).render(area, buf),
    }
}

/// The child elements among `items`, in order.
pub fn child_elements(items: &[SlotItem]) -> Vec<Arc<dyn ElementWidget>> {
    items
        .iter()
        .filter_map(|item| match item {
            SlotItem::Element(element) => Some(element.clone()),
            SlotItem::Text(_) => None,
        })
        .collect()
}

/// The constraint of a container that gives all of `items` its full extent in
/// `direction`: it needs the largest of their minimums, can take at most the largest of
/// their maximums, and grows as much as the fastest-growing one.
fn covering_constraint(
    items: &[SlotItem],
    direction: Direction,
    metrics: &TerminalMetrics,
) -> SizeConstraint {
    let mut covering = SizeConstraint::new(0, 0, 0.0);
    for item in items {
        let c = item_constraint(item, direction, metrics);
        covering.min = covering.min.max(c.min);
        covering.max = covering.max.max(c.max);
        covering.grow = covering.grow.max(c.grow);
    }
    covering
}

//=============================================================================
// Rows and columns
//=============================================================================

/// The direction of a [`LinearElement`], as a type.
pub trait Axis: Send + Sync + 'static {
    /// The direction the children are laid out in.
    const DIRECTION: Direction;
}

/// The axis of a [`RowElement`].
pub struct Horizontal;

impl Axis for Horizontal {
    const DIRECTION: Direction = Direction::Horizontal;
}

/// The axis of a [`ColElement`].
pub struct Vertical;

impl Axis for Vertical {
    const DIRECTION: Direction = Direction::Vertical;
}

/// What a linear container determines along with its own constraints: its items'
/// constraints along its direction, which is all it needs to lay them out when
/// rendering.
pub struct LinearLayout {
    /// The container's own constraints.
    pub constraints: LayoutConstraints,
    /// The constraint of each item along the container's direction.
    pub along: Vec<SizeConstraint>,
}

/// The constraints of a container that lays `items` out in `direction`, with the
/// items' constraints along it.
///
/// Along the direction it needs the sum of its items' minimums, can take at most the
/// sum of their maximums, and grows as much as its fastest-growing item.  Across the
/// direction, where it renders every item at its full extent, it needs the largest of
/// their minimums, can take at most the largest of their maximums, and grows as much
/// as its fastest-growing item.
pub fn linear_constraints(
    items: &[SlotItem],
    direction: Direction,
    metrics: &TerminalMetrics,
) -> LinearLayout {
    let across_direction = match direction {
        Direction::Vertical => Direction::Horizontal,
        Direction::Horizontal => Direction::Vertical,
    };
    let mut along = SizeConstraint::new(0, 0, 0.0);
    let mut item_along = Vec::with_capacity(items.len());
    for item in items {
        let c = item_constraint(item, direction, metrics);
        along.min = along.min.saturating_add(c.min);
        along.max = along.max.saturating_add(c.max);
        along.grow = along.grow.max(c.grow);
        item_along.push(c);
    }
    let across = covering_constraint(items, across_direction, metrics);
    let constraints = match direction {
        Direction::Vertical => LayoutConstraints {
            width: across,
            height: along,
        },
        Direction::Horizontal => LayoutConstraints {
            width: along,
            height: across,
        },
    };
    LinearLayout {
        constraints,
        along: item_along,
    }
}

/// Lay `items` out in `direction` within `area` according to their `constraints` along
/// it (see [`LinearLayout::along`]), at the full extent across it, and render each into
/// its part.  Returns the elements among them with the areas they were rendered into,
/// for the container to remember.
pub fn render_linear(
    items: &[SlotItem],
    constraints: &[SizeConstraint],
    direction: Direction,
    area: Rect,
    buf: &mut Buffer,
) -> Vec<(Arc<dyn ElementWidget>, Rect)> {
    let mut rendered = Vec::new();
    if items.is_empty() || area.is_empty() {
        return rendered;
    }
    let extent = match direction {
        Direction::Vertical => area.height,
        Direction::Horizontal => area.width,
    };
    let mut offset = 0;
    for (item, size) in items.iter().zip(allocate_space(extent, constraints)) {
        let item_area = match direction {
            Direction::Vertical => Rect::new(area.x, area.y + offset, area.width, size),
            Direction::Horizontal => Rect::new(area.x + offset, area.y, size, area.height),
        };
        offset += size;
        render_item(item, item_area, buf);
        if let SlotItem::Element(element) = item {
            rendered.push((element.clone(), item_area));
        }
    }
    rendered
}

/// A container that lays the children in its main slot out along one axis, at its full
/// extent across it.  [`RowElement`] and [`ColElement`] are its two forms.
#[delegate_trait(ElementWidgetImpl)]
pub struct LinearElement<A: Axis> {
    base: WidgetBase,
    /// The items' constraints along the axis, determined with the element's own.
    along: Mutex<Vec<SizeConstraint>>,
    children: Children,
    axis: PhantomData<A>,
}

/// A container that arranges the children in its main slot horizontally.  Each is
/// rendered at the row's full height, with its width determined by
/// [`allocate_space`].
pub type RowElement = LinearElement<Horizontal>;

/// A container that arranges the children in its main slot vertically.  Each is
/// rendered at the column's full width, with its height determined by
/// [`allocate_space`].
pub type ColElement = LinearElement<Vertical>;

impl<A: Axis> LinearElement<A> {
    /// Create the container for the element `id`.
    pub fn new(id: ElementId, iface: &str, style: &str) -> Arc<Self> {
        Arc::new(Self {
            base: WidgetBase::new(id, iface, style),
            along: Mutex::new(Vec::new()),
            children: Children::new(),
            axis: PhantomData,
        })
    }

    /// The direction the children are laid out in.
    pub fn direction(&self) -> Direction {
        A::DIRECTION
    }

    /// The items in the main slot.
    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// A child's input handling changed its layout: so has ours, maybe.
    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

impl<A: Axis> ElementWidgetImpl for LinearElement<A> {
    fn base(&self) -> &WidgetBase {
        &self.base
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&child_elements(&self.items()));
        changed
    }

    fn layout_constraints(&self, metrics: &TerminalMetrics) -> LayoutConstraints {
        self.base.layout_constraints(|| {
            let layout = linear_constraints(&self.items(), A::DIRECTION, metrics);
            *self.along.lock() = layout.along;
            layout.constraints
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Not to be rendered until the constraints (and the items' along the axis) have
        // been determined.
        if self.base.needs_constraints() {
            return;
        }
        let items = self.items();
        let along = self.along.lock().clone();
        let rendered = render_linear(&items, &along, A::DIRECTION, area, buf);
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = self.children.route_key(event);
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let changed = self.children.route_mouse(event);
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed =
            self.children
                .route_focus(&child_elements(&self.items()), Some(A::DIRECTION), event);
        self.after_routing(changed)
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let changed = self
            .children
            .route_resize(&child_elements(&self.items()), event);
        self.after_routing(changed)
    }
}

//=============================================================================
// Stacks
//=============================================================================

/// The constraints of a container that renders all of `items` in the same place: in
/// each dimension, the covering constraint of the items.
pub fn stack_constraints(items: &[SlotItem], metrics: &TerminalMetrics) -> LayoutConstraints {
    LayoutConstraints {
        width: covering_constraint(items, Direction::Horizontal, metrics),
        height: covering_constraint(items, Direction::Vertical, metrics),
    }
}

/// A container that renders all of the children in its main slot in the same place, in
/// order, so that the last child renders on top of the others.  Mouse events go to the
/// topmost child under the pointer first.
#[delegate_trait(ElementWidgetImpl)]
pub struct StackElement {
    base: WidgetBase,
    children: Children,
}

impl StackElement {
    /// Create the stack for the element `id`.
    pub fn new(id: ElementId, iface: &str, style: &str) -> Arc<Self> {
        Arc::new(Self {
            base: WidgetBase::new(id, iface, style),
            children: Children::new(),
        })
    }

    /// The items in the main slot.
    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// A child's input handling changed its layout: so has ours, maybe.
    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

impl ElementWidgetImpl for StackElement {
    fn base(&self) -> &WidgetBase {
        &self.base
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&child_elements(&self.items()));
        changed
    }

    fn layout_constraints(&self, metrics: &TerminalMetrics) -> LayoutConstraints {
        self.base
            .layout_constraints(|| stack_constraints(&self.items(), metrics))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let items = self.items();
        let mut rendered = Vec::new();
        for item in &items {
            render_item(item, area, buf);
            if let SlotItem::Element(element) = item {
                rendered.push((element.clone(), area));
            }
        }
        // The last rendered is on top, so it is tried first for mouse events.
        rendered.reverse();
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = self.children.route_key(event);
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let changed = self.children.route_mouse(event);
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed = self
            .children
            .route_focus(&child_elements(&self.items()), None, event);
        self.after_routing(changed)
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let changed = self
            .children
            .route_resize(&child_elements(&self.items()), event);
        self.after_routing(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linear_container_needs_the_sum_along_and_the_largest_across() {
        let items = [
            SlotItem::Text("ab".into()),
            SlotItem::Text("c\nd\ne".into()),
        ];
        let metrics = TerminalMetrics::default();
        let vertical = linear_constraints(&items, Direction::Vertical, &metrics);
        assert_eq!(vertical.constraints.height, SizeConstraint::fixed(4));
        assert_eq!(vertical.constraints.width, SizeConstraint::fixed(2));
        assert_eq!(
            vertical.along,
            [SizeConstraint::fixed(1), SizeConstraint::fixed(3)]
        );
        let horizontal = linear_constraints(&items, Direction::Horizontal, &metrics);
        assert_eq!(horizontal.constraints.width, SizeConstraint::fixed(3));
        assert_eq!(horizontal.constraints.height, SizeConstraint::fixed(3));
    }

    #[test]
    fn a_stack_needs_the_largest_in_both_dimensions() {
        let items = [
            SlotItem::Text("ab".into()),
            SlotItem::Text("c\nd\ne".into()),
        ];
        let constraints = stack_constraints(&items, &TerminalMetrics::default());
        assert_eq!(constraints.width, SizeConstraint::fixed(2));
        assert_eq!(constraints.height, SizeConstraint::fixed(3));
    }
}
