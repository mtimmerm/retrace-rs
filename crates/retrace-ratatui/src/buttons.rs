//! Buttons: [`ButtonElement`], a clickable element with a border, in three variants.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::symbols::border;
use ratatui::widgets::{Block, Widget};
use retrace::flex::ErrorReporter;
use retrace::protocol::{ElementId, INPUT_BLUR, INPUT_CLICK, INPUT_FOCUS};
use retrace::standard_elements::SLOT_LABEL;

use crate::constraints::{SizeConstraint, allocate_space, covering, item_height, item_width, sum};
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent, FocusEventKind,
    TerminalMetrics, WidgetEvent, WidgetInput,
};

/// The look of a [`ButtonElement`]: what its border is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// A double-line border.
    Primary,
    /// A single-line border.
    Secondary,
    /// A blank border: the button takes the same space as the others, but shows only
    /// its content (and its focus marks).
    Bare,
}

impl ButtonVariant {
    /// The border symbols of the variant.
    fn border_set(self) -> border::Set<'static> {
        match self {
            ButtonVariant::Primary => border::DOUBLE,
            ButtonVariant::Secondary => border::PLAIN,
            ButtonVariant::Bare => border::Set {
                top_left: " ",
                top_right: " ",
                bottom_left: " ",
                bottom_right: " ",
                vertical_left: " ",
                vertical_right: " ",
                horizontal_top: " ",
                horizontal_bottom: " ",
            },
        }
    }
}

/// A button: its content (the items of its [`label`](SLOT_LABEL) slot, laid out in a
/// row) inside a one-cell border whose style is its [`ButtonVariant`].
///
/// By default the button is sized to contain its content plus any padding specified in
/// its `padding` property plus the border; the `width` and `height` properties, which
/// include the border and padding, override that.  Margins specified in its `margins`
/// property are added on top either way.  From the outside in, a button is rendered as
/// margins, border, padding, and content.  When the button
/// has the keyboard focus, the middle of its left and right borders become `>` and `<`.
/// A left mouse button press on it, or Enter or Space while it has the focus, sends an
/// [`INPUT_CLICK`] event if the application listens for it; the button can take the
/// focus when the application listens for anything.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct ButtonElement {
    base: ElementWidgetBase,
    variant: ButtonVariant,
    focused: AtomicBool,
    /// The content items' constraints, determined during layout.
    constraints: Mutex<ItemConstraints>,
}

impl ButtonElement {
    /// Create the button for the element `id`, in the given variant, reporting errors
    /// to `error_reporter`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        variant: ButtonVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            variant,
            focused: AtomicBool::new(false),
            constraints: Mutex::default(),
        })
    }

    /// Record the focus state the event ends up with, reporting the change to the
    /// application if it listens for it.
    fn focus_changed<E>(&self, event: &mut WidgetEvent<E>) {
        let before = self.focused.swap(event.focus, Ordering::Relaxed);
        if before == event.focus {
            return;
        }
        let name = if event.focus { INPUT_FOCUS } else { INPUT_BLUR };
        if self.base.listens_for(name) {
            event.send(self.base.id(), WidgetInput::Event(name), false);
        }
    }

    /// Send a click, if the application listens for it.
    fn click<E>(&self, event: &mut WidgetEvent<E>) {
        if self.base.listens_for(INPUT_CLICK) {
            event.send(self.base.id(), WidgetInput::Event(INPUT_CLICK), true);
        }
    }
}

impl ElementWidgetImpl for ButtonElement {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .base
                .slot_items(SLOT_LABEL)
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let padding = self.base.padding();
            let margins = self.base.margins();
            let calculated = sum(&widths).with_margin(1 + padding.left, 1 + padding.right);
            self.constraints.lock().widths = widths;
            self.base
                .get_width_prop()
                .unwrap_or(calculated)
                .with_margin(margins.left, margins.right)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let padding = self.base.padding();
            let margins = self.base.margins();
            let mut constraints = self.constraints.lock();
            let inner = allocate_space(
                width.saturating_sub(2 + margins.horizontal() + padding.horizontal()),
                &constraints.widths,
            );
            let heights: Vec<SizeConstraint> = self
                .base
                .slot_items(SLOT_LABEL)
                .iter()
                .zip(inner)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let calculated = covering(&heights).with_margin(1 + padding.top, 1 + padding.bottom);
            constraints.heights = heights;
            self.base
                .get_height_prop()
                .unwrap_or(calculated)
                .with_margin(margins.top, margins.bottom)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let area = self.base.margins().inset(area);
        if self.base.needs_constraints() || area.is_empty() {
            return;
        }
        let block = Block::bordered().border_set(self.variant.border_set());
        let inner = self.base.padding().inset(block.inner(area));
        block.render(area, buf);
        if self.focused.load(Ordering::Relaxed) && area.width >= 2 {
            let y = area.y + area.height / 2;
            if let Some(cell) = buf.cell_mut((area.x, y)) {
                cell.set_symbol(">");
            }
            if let Some(cell) = buf.cell_mut((area.right() - 1, y)) {
                cell.set_symbol("<");
            }
        }
        let items = self.base.slot_items(SLOT_LABEL);
        let constraints = self.constraints.lock().clone();
        // The content isn't interactive, so where its elements land isn't remembered.
        render_linear(&items, &constraints, LinearLayoutOptions::ROW, inner, buf);
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if matches!(event.event.code, KeyCode::Enter | KeyCode::Char(' ')) {
            self.click(event);
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        if event.event.kind == MouseEventKind::Down(MouseButton::Left) {
            // The button can take the focus when the application listens for anything.
            if self.base.has_listeners() {
                event.focus = true;
                event.consume();
            }
            self.focus_changed(event);
            self.click(event);
        }
        false
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        if event.event.kind == FocusEventKind::Blur {
            event.focus = false;
        } else if self.base.has_listeners() {
            event.focus = !event.focus;
        }
        self.focus_changed(event);
        false
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let mut changed = false;
        for child in child_elements(&self.base.slot_items(SLOT_LABEL)) {
            changed |= child.handle_resize(event);
        }
        changed && ElementWidgetImpl::child_layout_changed(self)
    }
}
