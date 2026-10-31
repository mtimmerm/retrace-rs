//! Input routing for container widgets.
//!
//! Terminal events are introduced only at the root element, and container widgets pass
//! them on to their children (see the [widget module docs](crate::widget#input)).
//! [`Children`] is what a container needs for that: it remembers the area each child
//! was last rendered into and which child, if any, contains the keyboard focus, and
//! routes mouse, key, and focus events accordingly.

use std::sync::Arc;

use parking_lot::Mutex;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use retrace::protocol::ElementId;

use crate::widget::{
    ElementWidget, FocusEvent, FocusEventKind, TerminalMetrics, WidgetEvent, WidgetInput,
    rect_center,
};

/// A container's record of its children: where each was last rendered, and which one
/// contains the keyboard focus.
///
/// A container widget owns one of these.  After laying its children out it calls
/// [`rendered`](Self::rendered), and it implements its input hooks with
/// [`route_key`](Self::route_key), [`route_mouse`](Self::route_mouse), and
/// [`route_focus`](Self::route_focus), each of which returns whether a child reported a
/// layout change (which the container answers with its own `child_layout_changed`
/// hook), and its focus-center hook with [`focus_center`](Self::focus_center).  When
/// the container's children change, it calls [`retain`](Self::retain).
#[derive(Default)]
pub struct Children {
    /// The area the container was last rendered into.
    area: Mutex<Rect>,
    /// The children rendered last time, with their areas, in order.
    areas: Mutex<Vec<(Arc<dyn ElementWidget>, Rect)>>,
    /// The child that contains the focus.
    focused: Mutex<Option<Arc<dyn ElementWidget>>>,
}

impl Children {
    /// No child has been rendered or focused.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record that the container was rendered into `area`, and the children that were
    /// rendered within it, with their areas, in the order mouse events should try them
    /// (the topmost first, where they overlap).
    pub fn rendered(&self, area: Rect, children: Vec<(Arc<dyn ElementWidget>, Rect)>) {
        *self.area.lock() = area;
        *self.areas.lock() = children;
    }

    /// Whether one of the children contains the focus.
    pub fn has_focus(&self) -> bool {
        self.focused.lock().is_some()
    }

    /// The child that contains the focus, if any.
    pub fn focused_child(&self) -> Option<Arc<dyn ElementWidget>> {
        self.focused.lock().clone()
    }

    /// Forget any child that is no longer one of `children`: its area, and the focus if
    /// it had it.
    pub fn retain(&self, children: &[Arc<dyn ElementWidget>]) {
        let is_child = |c: &Arc<dyn ElementWidget>| children.iter().any(|x| Arc::ptr_eq(x, c));
        self.areas.lock().retain(|(child, _)| is_child(child));
        let mut focused = self.focused.lock();
        if focused.as_ref().is_some_and(|f| !is_child(f)) {
            *focused = None;
        }
    }

    /// The focus center of the focused child, if there is one and it was rendered: the
    /// child's own focus center within its area, as that area would be if the container
    /// were rendered into `area` rather than where it last was.
    pub fn focus_center(&self, area: Rect) -> Option<Position> {
        let focused = self.focused_child()?;
        let child_area = self
            .areas
            .lock()
            .iter()
            .find(|(c, _)| Arc::ptr_eq(c, &focused))
            .map(|(_, a)| *a)?;
        let own = *self.area.lock();
        let shifted = Rect {
            x: (i32::from(child_area.x) + i32::from(area.x) - i32::from(own.x)).max(0) as u16,
            y: (i32::from(child_area.y) + i32::from(area.y) - i32::from(own.y)).max(0) as u16,
            ..child_area
        };
        Some(focused.get_focus_center(shifted))
    }

    /// Pass a change of terminal metrics on to every child (it is a broadcast; the
    /// event's `consumed` flag is ignored).
    pub fn route_resize(
        &self,
        children: &[Arc<dyn ElementWidget>],
        event: &mut WidgetEvent<TerminalMetrics>,
    ) -> bool {
        let mut changed = false;
        for child in children {
            changed |= child.handle_resize(event);
        }
        changed
    }

    /// Send a key press to the focused child, if any.
    pub fn route_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        match self.focused_child() {
            Some(child) => child.handle_key(event),
            None => false,
        }
    }

    /// Send a mouse event to each child whose last rendered area contains the pointer,
    /// in order, until one consumes it.  If the consuming child took the focus, it
    /// becomes the focused child and the previous one is blurred.
    pub fn route_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let mut changed = false;
        let point = (event.event.column, event.event.row).into();
        let areas = self.areas.lock().clone();
        for (child, area) in &areas {
            if !area.contains(point) {
                continue;
            }
            changed |= child.handle_mouse(event);
            if event.consumed {
                if event.took_focus {
                    changed |= self.focus_on(child, &mut event.inputs);
                }
                break;
            }
        }
        changed
    }

    /// Send a focus event to the focused child first, if any, and then, unless it was
    /// consumed, to the other `children` in the appropriate order until one consumes
    /// it, which makes that child the focused one and blurs the previous one.
    ///
    /// `direction` is the direction the container lays its children out in, or `None`
    /// for a container that doesn't lay them out along an axis (such as one that stacks
    /// them in the same place).  It decides the order:
    ///
    /// - A move forward or back goes through the children following (or preceding) the
    ///   focused one in tab order, or all of them from the start (or end) if none is
    ///   focused.
    /// - A move along the direction (down or up in a vertical container, right or left
    ///   in a horizontal one) does the same, as does any directional move in a
    ///   container without an axis.
    /// - A move across the direction can't move between the children once one is
    ///   focused, and is left for an enclosing container.  When the focus is entering,
    ///   it tries the children in order of their alignment with the event's focus
    ///   center: by horizontal distance for a move down or up, vertical for left or
    ///   right.
    pub fn route_focus(
        &self,
        children: &[Arc<dyn ElementWidget>],
        direction: Option<Direction>,
        event: &mut WidgetEvent<FocusEvent>,
    ) -> bool {
        use FocusEventKind::*;
        let mut changed = false;
        let current = self.focused_child();
        let kind = event.event.kind;
        if kind == Blur {
            // Whether or not the focused child consumes the blur, it is no longer
            // focused.
            if let Some(current) = current {
                changed |= current.handle_focus(event);
                *self.focused.lock() = None;
                event.consume();
            }
            return changed;
        }
        if let Some(current) = &current {
            changed |= current.handle_focus(event);
            if event.consumed {
                return changed;
            }
        }
        let center = event.event.center;
        let candidates = match (kind, direction) {
            (Forward, _)
            | (Down, Some(Direction::Vertical))
            | (Right, Some(Direction::Horizontal))
            | (Down | Right, None) => self.in_order(children, current.as_ref(), true),
            (Back, _)
            | (Up, Some(Direction::Vertical))
            | (Left, Some(Direction::Horizontal))
            | (Up | Left, None) => self.in_order(children, current.as_ref(), false),
            _ if current.is_some() => return changed,
            (Up | Down, Some(Direction::Horizontal)) => self.by_alignment(|p| p.x, center.x),
            (Left | Right, Some(Direction::Vertical)) => self.by_alignment(|p| p.y, center.y),
            (Blur, _) => unreachable!("handled above"),
        };
        for child in candidates {
            changed |= child.handle_focus(event);
            if event.consumed {
                changed |= self.focus_on(&child, &mut event.inputs);
                break;
            }
        }
        changed
    }

    /// The children after `current` in tab order (or before it, in reverse, if not
    /// `forward`); all of them when there is no current child.
    fn in_order(
        &self,
        children: &[Arc<dyn ElementWidget>],
        current: Option<&Arc<dyn ElementWidget>>,
        forward: bool,
    ) -> Vec<Arc<dyn ElementWidget>> {
        let position = current.and_then(|c| children.iter().position(|x| Arc::ptr_eq(x, c)));
        if forward {
            children[position.map_or(0, |i| i + 1)..].to_vec()
        } else {
            children[..position.unwrap_or(children.len())]
                .iter()
                .rev()
                .cloned()
                .collect()
        }
    }

    /// The rendered children, ordered by the distance of their centers' `axis`
    /// coordinate from `target`.
    fn by_alignment(
        &self,
        axis: impl Fn(Position) -> u16,
        target: u16,
    ) -> Vec<Arc<dyn ElementWidget>> {
        let mut areas = self.areas.lock().clone();
        areas.sort_by_key(|(_, area)| axis(rect_center(*area)).abs_diff(target));
        areas.into_iter().map(|(child, _)| child).collect()
    }

    /// Make `child` the focused child, blurring the previous one if it is a different
    /// child.  Any input the blur generates is added to `inputs`.
    fn focus_on(
        &self,
        child: &Arc<dyn ElementWidget>,
        inputs: &mut Vec<(ElementId, WidgetInput)>,
    ) -> bool {
        let previous = self.focused.lock().replace(child.clone());
        match previous {
            Some(previous) if !Arc::ptr_eq(&previous, child) => {
                let mut blur =
                    WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, Position::default()));
                let changed = previous.handle_focus(&mut blur);
                inputs.append(&mut blur.inputs);
                changed
            }
            _ => false,
        }
    }
}
