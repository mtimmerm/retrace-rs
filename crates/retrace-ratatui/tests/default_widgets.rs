//! Tests of the default widgets, driving a [`AppSession`] on a `TestBackend` with a
//! Retrace application built against the standard element design system.

use std::error::Error;
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Position;
use ratatui::style::Modifier;
use retrace::components::{
    BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, EncapsulatedComponent,
};
use retrace::core::ChildPosition;
use retrace::element::{
    DisplayOnlyElementNode, ElementControl, ElementNodeImpl, RetraceAppHandler,
};
use retrace::flex::ErrorReporter;
use retrace::mutex_refresh::refresh_lock;
use retrace::protocol::SLOT_MAIN;
use retrace::standard_controls::{DisplayControlExt, SelectionControlExt, StandardDS};
use retrace::standard_elements::StandardElementDS;
use retrace_ratatui::{AppSession, Message, RatatuiUiHost, register_default_widgets};

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

type BuildProc = Arc<dyn Fn(&dyn ChildPosition) + Send + Sync>;

/// A component that runs a closure as its build procedure, so that refreshes re-run it.
#[delegate_trait(ComponentImplDelegate)]
struct Procedure {
    base: ComponentBase,
    build: BuildProc,
}

impl ComponentImpl for Procedure {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        (self.build)(window(target).slot(SLOT_MAIN));
        Ok(())
    }
}

/// The app's only window, at `site`: a column that fills the terminal.
fn window(site: &dyn ChildPosition) -> Arc<DisplayOnlyElementNode> {
    let window = site.reuse_or_set(
        |old: &DisplayOnlyElementNode| {
            old.base().reset();
            true
        },
        |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "col"),
    );
    window.init_str("width", ",");
    window.init_str("height", ",");
    window
}

fn procedure_root(
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> impl EncapsulatedComponent + 'static {
    let build: BuildProc = Arc::new(build);
    move |site: &dyn ChildPosition| {
        site.set(Procedure {
            base: ComponentBase::new(site.context().clone()),
            build: build.clone(),
        });
    }
}

#[derive(Default)]
struct Errors(Mutex<Vec<String>>);

impl ErrorReporter for Errors {
    fn report(&self, context_message: &str, error: &dyn Error) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{context_message}: {error}"));
    }
}

/// A session on a `width` by `height` terminal whose root is a column holding what
/// `build` builds, with the default widgets registered.
fn session(
    width: u16,
    height: u16,
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> (AppSession<TestBackend>, Arc<Errors>) {
    let errors = Arc::new(Errors::default());
    let handler = RetraceAppHandler::new(Arc::new(procedure_root(build)), errors.clone());
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);
    let terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let (session, _) = host.session(terminal, Box::new(handler));
    (session, errors)
}

/// The rows of the terminal, trimmed on the right.
fn screen(session: &AppSession<TestBackend>) -> Vec<String> {
    let buffer = session.terminal().backend().buffer();
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            let row: String = (0..area.width)
                .map(|x| buffer[(x, y)].symbol().to_owned())
                .collect();
            row.trim_end().to_owned()
        })
        .collect()
}

/// Whether the cell at (`x`, `y`) is drawn in reverse video: the focus style.
fn reversed(session: &AppSession<TestBackend>, x: u16, y: u16) -> bool {
    session.terminal().backend().buffer()[(x, y)]
        .modifier
        .contains(Modifier::REVERSED)
}

fn key(code: KeyCode) -> Message {
    Message::Event(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

fn click(column: u16, row: u16) -> Message {
    Message::Event(Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }))
}

/// Type `text` into the focused element.
fn type_text(session: &mut AppSession<TestBackend>, text: &str) {
    for c in text.chars() {
        session.handle(key(KeyCode::Char(c)));
    }
}

/// A shared record of what a build procedure saw.
type Seen = Arc<Mutex<Vec<String>>>;

fn seen() -> (Seen, Seen) {
    let seen: Seen = Arc::default();
    (seen.clone(), seen)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn buttons_show_their_variants_focus_and_click() {
    let ds = StandardElementDS::new();
    let (seen, s) = seen();
    let (mut session, errors) = session(32, 3, move |site| {
        let row = ds.container(site, "row");
        row.set_number("gap", 1.0);
        let cells = row.content().fragment();
        let mut clicked = Vec::new();
        for (style, label) in [
            ("primary", "Save"),
            ("secondary", "Cancel"),
            ("bare", "More"),
            ("link", "Help"),
        ] {
            let button = ds.button(cells.next(), style, label);
            button.label().text(label);
            if button.is_clicked() {
                clicked.push(label);
            }
        }
        if !clicked.is_empty() {
            s.lock().unwrap().push(clicked.join(","));
        }
    });
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "[ Save ] [ Cancel ] More Help");

    // Tab focuses the first button, which Enter clicks; a press clicks the second.
    session.handle(key(KeyCode::Tab));
    session.draw().unwrap();
    assert!(reversed(&session, 1, 0));
    assert!(!reversed(&session, 10, 0));
    session.handle(key(KeyCode::Enter));
    session.handle(click(11, 0));
    assert_eq!(*seen.lock().unwrap(), ["Save", "Cancel"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn boolean_inputs_show_and_change_their_values() {
    let ds = StandardElementDS::new();
    let (seen, s) = seen();
    let (mut session, errors) = session(24, 4, move |site| {
        let col = site.fragment();
        let remember = ds.boolean_input(col.next(), "checkbox", "remember", false, Some(false));
        remember.label().text("Remember me");
        let dark = ds.boolean_input(col.next(), "switch", "dark", false, Some(true));
        dark.label().text("Dark mode");
        let tri = ds.boolean_input(col.next(), "toggle", "tri", true, None);
        tri.label().text("Tri");
        tri.help().text("Any of three");
        if remember.is_changed() {
            s.lock()
                .unwrap()
                .push(format!("remember={:?}", remember.value()));
        }
        tri.is_changed();
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [
            "[ ] Remember me",
            "(  ●) Dark mode",
            "[?] Tri*",
            "Any of three"
        ]
    );

    // Space checks the focused box and reports the value; a press cycles the toggle.
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Char(' ')));
    session.handle(click(1, 2));
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "[x] Remember me");
    assert_eq!(screen(&session)[2], "[x] Tri*");
    assert_eq!(*seen.lock().unwrap(), ["remember=Some(true)"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn text_input_types_at_the_cursor_and_reports_the_value() {
    let ds = StandardElementDS::new();
    let (seen, s) = seen();
    let (mut session, errors) = session(20, 4, move |site| {
        let col = site.fragment();
        let name = ds.string_input(col.next(), "text", "name", true, "");
        name.label().text("Name");
        name.placeholder().text("Your name");
        if name.is_changed() {
            s.lock().unwrap().push(name.value());
        }
        let secret = ds.string_input(col.next(), "password", "pw", false, "hunter2");
        secret.set_str("label_pos", "left");
        secret.label().text("Password");
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        ["Name*", "Your name", "Password •••••••", ""]
    );

    // Focusing the field shows the cursor at its start and hides the placeholder.
    session.handle(key(KeyCode::Tab));
    session.draw().unwrap();
    assert_eq!(screen(&session)[1], "");
    assert_eq!(
        session.terminal_mut().get_cursor_position().unwrap(),
        Position::new(0, 1)
    );
    type_text(&mut session, "Al");
    session.handle(key(KeyCode::Left));
    type_text(&mut session, "a");
    session.draw().unwrap();
    assert_eq!(screen(&session)[1], "Aal");
    assert_eq!(
        session.terminal_mut().get_cursor_position().unwrap(),
        Position::new(2, 1)
    );
    assert_eq!(*seen.lock().unwrap(), ["A", "Al", "Aal"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn multiline_input_has_a_border_and_takes_enter() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(12, 6, move |site| {
        let notes = ds.string_input(site, "multiline", "notes", false, "one");
        notes.label().text("Notes");
        notes.is_changed();
    });
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::End));
    session.handle(key(KeyCode::Enter));
    type_text(&mut session, "two");
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [
            "Notes",
            "┌──────────┐",
            "│one       │",
            "│two       │",
            "│          │",
            "└──────────┘"
        ]
    );
    assert_eq!(
        session.terminal_mut().get_cursor_position().unwrap(),
        Position::new(4, 3)
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn number_inputs_step_slide_and_type() {
    let ds = StandardElementDS::new();
    let (seen, s) = seen();
    let (mut session, errors) = session(24, 6, move |site| {
        let col = site.fragment();
        let count = ds.number_input(col.next(), "spinner", "count", false, 0.0, 10.0, 5.0);
        count.label().text("Count");
        let level = ds.number_input(col.next(), "slider", "level", false, 0.0, 10.0, 5.0);
        level.label().text("Level");
        let any = ds.number_input(
            col.next(),
            "field",
            "any",
            false,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        );
        any.set_str("label_pos", "left");
        any.label().text("Any");
        // Each is asked, so that each keeps listening (and so stays focusable).
        let changed = [count.is_changed(), level.is_changed(), any.is_changed()];
        if changed.contains(&true) {
            s.lock().unwrap().push(format!(
                "{} {} {}",
                count.value(),
                level.value(),
                any.value()
            ));
        }
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [
            "Count",
            "◀ 5      ▶",
            "Level",
            "────────●──────── 5",
            "Any",
            ""
        ]
    );

    // Up steps the spinner; Right moves the slider; typing fills the field.
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Up));
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Right));
    session.handle(key(KeyCode::Tab));
    type_text(&mut session, "2.5");
    session.draw().unwrap();
    assert_eq!(screen(&session)[1], "◀ 6      ▶");
    assert_eq!(screen(&session)[3], "──────────●────── 6");
    assert_eq!(screen(&session)[4], "Any 2.5");
    assert_eq!(
        *seen.lock().unwrap(),
        ["6 5 NaN", "6 6 NaN", "6 6 2", "6 6 2", "6 6 2.5"]
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn radio_group_keeps_one_option_selected() {
    let ds = StandardElementDS::new();
    let (seen, s) = seen();
    let (mut session, errors) = session(20, 4, move |site| {
        let group = ds.selection(site, "radio", "color", false);
        group.label().text("Color");
        for value in ["red", "green"] {
            let option = group.add_option(value, false);
            option.label().text(value);
            option.is_changed();
        }
        s.lock().unwrap().push(group.get_selection().join(","));
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Color", "(○) red", "(○) green", ""]);

    // Selecting green, then red, leaves only red selected: each selection turns the
    // previous one off, so no build sees two, or none.
    session.handle(click(1, 2));
    session.handle(click(1, 1));
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Color", "(●) red", "(○) green", ""]);
    assert_eq!(*seen.lock().unwrap(), ["", "green", "red"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn tabs_and_checklists_render_their_options() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(20, 5, move |site| {
        let col = site.fragment();
        let tabs = ds.selection(col.next(), "tabs", "view", false);
        for value in ["Edit", "Run"] {
            let option = tabs.add_option(value, false);
            option.label().text(value);
            if value == "Run" {
                option.set_value(true);
            }
        }
        let list = ds.selection(col.next(), "checklist", "extras", true);
        let extra = list.add_option("fries", false);
        extra.label().text("Fries");
        extra.set_value(true);
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [" Edit │ Run", "──────┘     └───────", "[x] Fries", "", ""]
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn boxes_panels_lists_and_expanders_lay_out_their_content() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(20, 8, move |site| {
        let col = site.fragment();
        let info = ds.container(col.next(), "box");
        info.title().text("Info");
        info.content().text("hi");
        let items = ds.list(col.next(), "numbered");
        items.next().text("one");
        items.next().text("two");
        let more = ds.expander(col.next(), "section", "more");
        more.label().text("More");
        more.content().text("hidden");
        more.is_changed();
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [
            "┌ Info ┐",
            "│hi    │",
            "└──────┘",
            "1. one",
            "2. two",
            "▸ More",
            "",
            ""
        ]
    );

    // Enter on the focused header expands it.
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    session.draw().unwrap();
    assert_eq!(screen(&session)[5..], ["▾ More", "  hidden", ""]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn pager_changes_pages() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(20, 3, move |site| {
        let pages = ds.pages(site, "pager", "wizard", 3, 0);
        pages
            .current_page()
            .text(&format!("Page {}", pages.page_number() + 1));
        pages.is_changed();
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Page 1", "◀ 1 / 3 ▶", ""]);
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Right));
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Page 2", "◀ 2 / 3 ▶", ""]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn formatters_display_icons_and_images_show_their_content() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(20, 8, move |site| {
        let col = site.fragment();
        ds.string_formatter(col.next(), "heading", "Title");
        ds.number_formatter(col.next(), "integer", 1234567.0);
        ds.number_formatter(col.next(), "percent", 0.5);
        let gauge = ds.number_formatter(col.next(), "gauge", 0.25);
        gauge.set_number("width", 16.0);
        ds.display(col.next(), "rule");
        let row = ds.container(col.next(), "row");
        row.set_number("gap", 1.0);
        let cells = row.content().fragment();
        ds.icon(cells.next(), "check");
        ds.image(cells.next(), "alt", Some("cat.png"))
            .alt()
            .text("a cat");
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [
            "Title",
            "1,234,567",
            "50%",
            "███──────── 25%",
            "────────────────────",
            "✓ a cat",
            "",
            "",
        ]
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

/// A counter whose count is shown above the button that changes it.
#[delegate_trait(ComponentImplDelegate)]
struct Counter {
    base: ComponentBase,
    ds: StandardElementDS,
    count: parking_lot::Mutex<i64>,
}

impl ComponentImpl for Counter {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let mut count = refresh_lock(&self.count, target.context());
        let window = window(target);
        let col = window.slot(SLOT_MAIN).fragment();
        self.ds
            .string_formatter(col.next(), "text", &format!("Count: {}", *count));
        let up = self.ds.button(col.next(), "secondary", "up");
        up.label().text("Up");
        if up.is_clicked() {
            *count.as_changed() += 1;
        }
        Ok(())
    }
}

#[test]
fn state_changed_through_a_refresh_lock_is_shown() {
    let errors = Arc::new(Errors::default());
    let ds = StandardElementDS::new();
    let root = move |site: &dyn ChildPosition| {
        site.set(Counter {
            base: ComponentBase::new(site.context().clone()),
            ds: ds.clone(),
            count: parking_lot::Mutex::new(0),
        });
    };
    let handler = RetraceAppHandler::new(Arc::new(root), errors.clone());
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);
    let terminal = Terminal::new(TestBackend::new(20, 2)).unwrap();
    let (mut session, _) = host.session(terminal, Box::new(handler));
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Count: 0", "[ Up ]"]);

    // The click is noticed after the count was shown; the lock asks for another build.
    session.handle(click(2, 1));
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Count: 1", "[ Up ]"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn controls_hidden_by_a_select_keep_their_values() {
    let ds = StandardElementDS::new();
    let (mut session, errors) = session(20, 3, move |site| {
        let col = site.fragment();
        // A choice between two text inputs; the one not chosen is hidden by the
        // `select`, which keeps its node (and so its value) for when it comes back.
        let choice = ds.selection(col.next(), "segmented", "which", false);
        for value in ["a", "b"] {
            choice.add_option(value, value == "a").label().text(value);
        }
        let which = choice.first_chosen(&["a", "b"]).unwrap_or("a");
        let shown = col.next().select(which);
        let input = ds.string_input(&*shown, "text", which, false, "");
        input.label().text(which);
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), [" a   b", "a", ""]);

    // Type into input a, switch to b, and switch back: a still shows what was typed.
    session.handle(click(0, 2));
    type_text(&mut session, "x");
    session.handle(click(5, 0));
    session.draw().unwrap();
    assert_eq!(screen(&session), [" a   b", "b", ""]);
    session.handle(click(1, 0));
    session.draw().unwrap();
    assert_eq!(screen(&session), [" a   b", "a", "x"]);
    assert!(errors.0.lock().unwrap().is_empty());
}
