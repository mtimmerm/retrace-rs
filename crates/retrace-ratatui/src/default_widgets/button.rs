//! The default button: one row showing the content of its slots, in four variants.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use retrace::flex::ErrorReporter;
use retrace::protocol::{ElementId, INPUT_CLICK};
use retrace::standard_elements::{IFACE_BUTTON, SLOT_BADGE, SLOT_ICON, SLOT_LABEL};

use super::control::{Control, activates, is_enabled, is_focusable};
use super::spacing::{inner_width, outer_height, outer_width};
use super::theme::Theme;
use crate::constraints::{Justify, SizeConstraint, covering, item_height, item_width, sum};
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    SlotItem, TerminalMetrics, WidgetEvent, WidgetInput,
};

/// The look of a [`Button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action: its content underlined, in bold brackets, `[ Save ]`.
    Primary,
    /// An ordinary action: its content in brackets, `[ Save ]`.
    Secondary,
    /// Just the content, for buttons in toolbars and the like.
    Bare,
    /// Just the content, underlined in the accent colour, for navigation.
    Link,
}

impl ButtonVariant {
    /// The style of the button's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "primary" => Self::Primary,
            "secondary" => Self::Secondary,
            "bare" => Self::Bare,
            "link" => Self::Link,
            _ => return None,
        })
    }

    /// The text before and after the content.
    fn decoration(self) -> (&'static str, &'static str) {
        match self {
            Self::Primary | Self::Secondary => ("[ ", " ]"),
            Self::Bare | Self::Link => ("", ""),
        }
    }
}

/// A button: the items of its [`icon`](SLOT_ICON), [`label`](SLOT_LABEL), and
/// [`badge`](SLOT_BADGE) slots in a row, a space apart, decorated as its
/// [`ButtonVariant`] says.  It is one row tall unless its content or `height` property
/// says otherwise, and as wide as its decorated content unless its `width` property
/// says otherwise (both include any padding); the content is centered in what it is
/// given.
///
/// A left mouse press on it, or Enter or Space while it has the focus, sends an
/// [`INPUT_CLICK`] event if the application listens for it.  It can take the focus
/// when it is enabled and the application listens for anything, and is drawn in the
/// theme's focus style while it has it; a disabled button (its `enabled` property
/// false) is drawn dimmed and ignores input.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Button {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: ButtonVariant,
    control: Control,
    constraints: Mutex<ItemConstraints>,
}

impl Button {
    /// Create the button for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: ButtonVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
            constraints: Mutex::default(),
        })
    }

    /// The items shown: the icon, label, and badge slots, with a space between the
    /// slots that have content.
    fn content(&self) -> Vec<SlotItem> {
        let mut items = Vec::new();
        for slot in [SLOT_ICON, SLOT_LABEL, SLOT_BADGE] {
            let slot_items = self.base.slot_items(slot);
            if slot_items.is_empty() {
                continue;
            }
            if !items.is_empty() {
                items.push(SlotItem::Text(" ".into()));
            }
            items.extend(slot_items);
        }
        items
    }

    /// The columns the decoration takes before and after the content.
    fn decoration_width(&self) -> (u16, u16) {
        let (before, after) = self.variant.decoration();
        (before.len() as u16, after.len() as u16)
    }

    /// Send a click, if the button is enabled and the application listens for it.
    fn click<E>(&self, event: &mut WidgetEvent<E>) {
        if is_enabled(&self.base) && self.base.listens_for(INPUT_CLICK) {
            event.send(self.base.id(), WidgetInput::Event(INPUT_CLICK), true);
        }
    }
}

impl ElementWidgetImpl for Button {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .content()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let (before, after) = self.decoration_width();
            let content = sum(&widths).with_margin(before, after);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let (before, after) = self.decoration_width();
            let inner = inner_width(&self.base, width).saturating_sub(before + after);
            let mut constraints = self.constraints.lock();
            let (_, widths) = LinearLayoutOptions::ROW.allocate(inner, &constraints.widths);
            let heights: Vec<SizeConstraint> = self
                .content()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let content = covering(&heights);
            constraints.heights = heights;
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let area = self.base.margins().inset(area);
        if self.base.needs_constraints() || area.is_empty() {
            return;
        }
        let theme = &self.theme;
        // The styles of the decoration and of the content.
        let (decoration, style) = match self.variant {
            ButtonVariant::Primary => (
                theme.text.add_modifier(Modifier::BOLD),
                theme.text.add_modifier(Modifier::UNDERLINED),
            ),
            ButtonVariant::Secondary | ButtonVariant::Bare => (theme.text, theme.text),
            ButtonVariant::Link => {
                let link = theme.accent.add_modifier(Modifier::UNDERLINED);
                (link, link)
            }
        };
        let inner = self.base.padding().inset(area);
        let (before, after) = self.variant.decoration();
        let (before_w, after_w) = self.decoration_width();
        let middle = inner.y + inner.height / 2;
        buf.set_stringn(
            inner.x,
            middle,
            before,
            usize::from(inner.width),
            decoration,
        );
        if inner.width > after_w {
            buf.set_stringn(
                inner.right() - after_w,
                middle,
                after,
                usize::from(after_w),
                decoration,
            );
        }
        let content_area = Rect::new(
            inner.x + before_w.min(inner.width),
            inner.y,
            inner.width.saturating_sub(before_w + after_w),
            inner.height,
        );
        let options = LinearLayoutOptions {
            justify: Justify::Center,
            align: Justify::Center,
            ..LinearLayoutOptions::ROW
        };
        let constraints = self.constraints.lock().clone();
        // The content isn't interactive, so where its elements land isn't remembered.
        render_linear(&self.content(), &constraints, options, content_area, buf);
        buf.set_style(content_area, style);
        if !is_enabled(&self.base) {
            buf.set_style(area, theme.dim);
        } else if self.control.is_focused() {
            buf.set_style(area, theme.focus);
        }
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if activates(&event.event) {
            self.click(event);
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        if self
            .control
            .handle_press(&self.base, is_focusable(&self.base), event)
        {
            self.click(event);
        }
        false
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.control
            .handle_focus(&self.base, is_focusable(&self.base), event);
        false
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let mut changed = false;
        for child in child_elements(&self.content()) {
            changed |= child.handle_resize(event);
        }
        changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

/// Register the button styles: `primary`, `secondary`, `bare`, and `link`.
pub fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("primary", ButtonVariant::Primary),
        ("secondary", ButtonVariant::Secondary),
        ("bare", ButtonVariant::Bare),
        ("link", ButtonVariant::Link),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_BUTTON,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                Button::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
