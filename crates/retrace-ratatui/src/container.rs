//! Input routing for container widgets.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use parking_lot::Mutex;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};

use crate::widget::{ElementWidget, FocusEvent, FocusEventKind, WidgetEvent, rect_center};

/// A container's record of its children: where each was last rendered, and which one
/// contains the keyboard focus.
///
/// A container widget owns one of these.  After laying its children out it calls
/// [`rendered`](Self::rendered), and it implements its input hooks with
/// [`route_key`](Self::route_key), [`route_mouse`](Self::route_mouse),
/// and [`route_focus`](Self::route_focus), each of which returns whether a child reported a layout change (which the container
/// answers with its own `child_layout_changed` hook), and its focus-center and
/// focus-cursor hooks with [`focus_center`](Self::focus_center) and
/// [`focus_cursor`](Self::focus_cursor).  When the container's children change, it
/// calls [`retain`](Self::retain).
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
        let (focused, child_area) = self.focused_child_area(area)?;
        Some(focused.get_focus_center(child_area))
    }

    /// The cursor position of the focused child, if there is one, it was rendered, and
    /// it wants the cursor shown: the child's own cursor position within its area, as
    /// that area would be if the container were rendered into `area` rather than where
    /// it last was.
    pub fn focus_cursor(&self, area: Rect) -> Option<Position> {
        let (focused, child_area) = self.focused_child_area(area)?;
        focused.get_focus_cursor(child_area)
    }

    /// The focused child, if there is one and it was rendered, with its area shifted as
    /// it would be if the container were rendered into `area` rather than where it last
    /// was.
    fn focused_child_area(&self, area: Rect) -> Option<(Arc<dyn ElementWidget>, Rect)> {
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
        Some((focused, shifted))
    }

    /// Send a key press to the focused child, if any.  If the child gives up the focus,
    /// it stops being the focused child.
    pub fn route_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = match self.focused_child() {
            Some(child) => {
                event.focus = true;
                let changed = child.handle_key(event);
                if !event.focus {
                    *self.focused.lock() = None;
                }
                changed
            }
            None => false,
        };
        event.focus = self.has_focus();
        changed
    }

    /// Send a mouse event to each child whose last rendered area contains the pointer,
    /// in order, until one consumes it.  If the consuming child takes the focus, it
    /// becomes the focused child and the previous one is blurred; if it gives the focus
    /// up, it stops being the focused child.
    pub fn route_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let mut changed = false;
        let point = (event.event.column, event.event.row).into();
        let areas = self.areas.lock().clone();
        for (child, area) in &areas {
            if !area.contains(point) {
                continue;
            }
            let was_focused = self.is_focused_child(child);
            event.focus = was_focused;
            changed |= child.handle_mouse(event);
            if event.consumed {
                match (was_focused, event.focus) {
                    (false, true) => changed |= self.focus_on(child, &mut event.inputs),
                    (true, false) => *self.focused.lock() = None,
                    _ => {}
                }
                break;
            }
        }
        event.focus = self.has_focus();
        changed
    }

    /// Send a focus event to the focused child first, if any, and then, if the child
    /// gives the focus up (or there was none), to the other `children` in the
    /// appropriate order until one takes it, which makes that child the focused one.
    ///
    /// `direction` is the direction the container lays its children out in, or `None`
    /// for a container that doesn't lay them out along an axis (such as one that stacks
    /// them in the same place).  It decides the order:
    ///
    /// - A blur goes to the focused child only, which gives the focus up.
    /// - A [`Target`](FocusEventKind::Target) change goes to every child, in tab order,
    ///   until the target takes the focus, which makes its child the focused one.  If it
    ///   isn't found, the focus is left as it was, and the event's focus flag is
    ///   cleared, which a container sending a target change doesn't act on.
    /// - A move forward or back goes through the children following (or preceding) the
    ///   focused one in tab order, or all of them from the start (or end) if none is
    ///   focused.
    /// - A move along the direction (down or up in a vertical container, right or left
    ///   in a horizontal one) does the same, as does any directional move in a
    ///   container without an axis.
    /// - A move across the direction can't move between the children once one is
    ///   focused: once the focused child gives the focus up, the container gives it up
    ///   too, for an enclosing container to move on.  When the focus is entering, it
    ///   tries the children in order of their alignment with the event's focus center:
    ///   by horizontal distance for a move down or up, vertical for left or right.
    pub fn route_focus(
        &self,
        children: &[Arc<dyn ElementWidget>],
        direction: Option<Direction>,
        event: &mut WidgetEvent<FocusEvent>,
    ) -> bool {
        use FocusEventKind::*;
        let mut changed = false;
        let kind = event.event.kind;
        let current = self.focused_child();
        if kind != FocusEventKind::Target
            && let Some(current) = &current
        {
            event.focus = true;
            changed |= current.handle_focus(event);
            if event.focus {
                return changed;
            }
            *self.focused.lock() = None;
        }
        let center = event.event.center;
        let candidates = match (kind, direction) {
            (Blur, _) => Vec::new(),
            (Target, _) => self.in_order(children, None, true),
            (Forward, _)
            | (Down, Some(Direction::Vertical))
            | (Right, Some(Direction::Horizontal))
            | (Down | Right, None) => self.in_order(children, current.as_ref(), true),
            (Back, _)
            | (Up, Some(Direction::Vertical))
            | (Left, Some(Direction::Horizontal))
            | (Up | Left, None) => self.in_order(children, current.as_ref(), false),
            _ if current.is_some() => Vec::new(),
            (Up | Down, Some(Direction::Horizontal)) => self.by_alignment(|p| p.x, center.x),
            (Left | Right, Some(Direction::Vertical)) => self.by_alignment(|p| p.y, center.y),
        };
        for child in candidates {
            event.focus = false;
            changed |= child.handle_focus(event);
            if event.focus {
                event.focus = true;
                changed |= self.focus_on(&child, &mut event.inputs);
                return changed;
            }
        }
        // None of the candidates took the focus.  A target search leaves the focus as it
        // was; any other change gives it up if the focused child did.
        event.focus = kind != FocusEventKind::Target && self.has_focus();
        changed
    }

    /// Whether `child` is the focused child.
    fn is_focused_child(&self, child: &Arc<dyn ElementWidget>) -> bool {
        self.focused
            .lock()
            .as_ref()
            .is_some_and(|f| Arc::ptr_eq(f, child))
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

    /// Blur the focused child, if there is one: none has the focus afterwards.  Any input
    /// the blur generates is added to `inputs`.  Returns whether the blur invalidated
    /// the child's layout constraints.
    pub fn blur(
        &self,
        inputs: &mut Vec<(retrace_core::ElementId, crate::widget::WidgetInput)>,
    ) -> bool {
        let previous = self.focused.lock().take();
        match previous {
            Some(previous) => {
                let mut blur = WidgetEvent::new(FocusEvent::new(
                    FocusEventKind::Blur,
                    Position::default(),
                    None,
                ));
                blur.focus = true;
                let changed = previous.handle_focus(&mut blur);
                inputs.append(&mut blur.inputs);
                changed
            }
            _ => false,
        }
    }

    /// Make `child` the focused child, blurring the previous one if it is a different
    /// child.  Any input the blur generates is added to `inputs`.
    fn focus_on(
        &self,
        child: &Arc<dyn ElementWidget>,
        inputs: &mut Vec<(retrace_core::ElementId, crate::widget::WidgetInput)>,
    ) -> bool {
        let previous = self.focused.lock().replace(child.clone());
        match previous {
            Some(previous) if !Arc::ptr_eq(&previous, child) => {
                let mut blur = WidgetEvent::new(FocusEvent::new(
                    FocusEventKind::Blur,
                    Position::default(),
                    None,
                ));
                blur.focus = true;
                let changed = previous.handle_focus(&mut blur);
                inputs.append(&mut blur.inputs);
                changed
            }
            _ => false,
        }
    }
}
