//! Tests for the standard element components, driven through the fake presenter.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use common::*;
use retrace::*;

mod common;

/// Shared, settable state for a root build procedure, plus the root's refresh
/// procedure so that tests can rebuild after changing it.
#[derive(Default)]
struct Knobs {
    name: Mutex<&'static str>,
    text: Mutex<String>,
    refresh: Mutex<Option<Arc<dyn Listener>>>,
}

impl Knobs {
    fn capture(&self, site: &dyn ChildPosition) {
        *self.refresh.lock().unwrap() = Some(site.context().refresh_listener());
    }
    fn refresh(&self) {
        self.refresh.lock().unwrap().as_ref().unwrap().fire();
    }
}

#[test]
fn display_only_components_reuse_or_replace_nodes() {
    let knobs = Arc::new(Knobs {
        name: Mutex::new("star"),
        text: Mutex::new("a".into()),
        ..Default::default()
    });
    let k = knobs.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        k.capture(site);
        let row = site.fragment();
        ElementIconComponent.at(row.next(), *k.name.lock().unwrap());
        ElementStringFormatterComponent.at(row.next(), "upper", &k.text.lock().unwrap());
    });
    assert_eq!(
        h.create(),
        [
            "create #1 icon/star",
            "create #2 stringFormatter/upper",
            "prop #2 value=String(\"a\")",
            "slot #0 \"\" = [#1 #2]",
        ]
    );

    // Same inputs: the nodes are reused and nothing is sent.
    knobs.refresh();
    assert!(h.pong().is_empty());

    // A different icon name is a different style, so the icon node is replaced (with a
    // new ID: the freed one can't be reused in the same call); the formatter is reused
    // with its new value.
    *knobs.name.lock().unwrap() = "heart";
    *knobs.text.lock().unwrap() = "b".into();
    knobs.refresh();
    assert_eq!(
        h.pong(),
        [
            "create #3 icon/heart",
            "prop #2 value=String(\"b\")",
            "slot #0 \"\" = [#3 #2]",
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn container_and_list_fill_their_slots() {
    let mut h = Harness::with_procedure(|site: &dyn ChildPosition| {
        let container = ElementContainerComponent.at(site, "card");
        container.slot(SLOT_TITLE).text("Title");
        let items = ElementListComponent.at(container.content(), "bullets");
        items.next().text("one");
        items.next().text("two");
    });
    assert_eq!(
        h.create(),
        [
            "create #1 container/card",
            "slot #1 \"title\" = [\"Title\"]",
            "create #2 list/bullets",
            "slot #2 \"\" = [\"one\" \"two\"]",
            "slot #1 \"\" = [#2]",
            "slot #0 \"\" = [#1]",
        ]
    );
}

#[test]
fn button_reports_clicks_from_its_event() {
    let clicks = Arc::new(AtomicUsize::new(0));
    let c = clicks.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let button = ElementButtonComponent.at(site, "primary", "ok");
        button.label().text("OK");
        if button.is_clicked() {
            c.fetch_add(1, Ordering::SeqCst);
        }
    });
    assert_eq!(
        h.create(),
        [
            "create #1 button/primary",
            "prop #1 id=String(\"ok\")",
            "prop #1 enabled=Bool(true)",
            "listeners #1 c",
            "slot #1 \"label\" = [\"OK\"]",
            "slot #0 \"\" = [#1]",
        ]
    );
    assert_eq!(clicks.load(Ordering::SeqCst), 0);

    // The click event is listened for: the root rebuilds and sees the click.  Nothing
    // changed in the presentation, so nothing is sent.
    assert!(h.input_event(1, INPUT_CLICK).is_empty());
    assert_eq!(clicks.load(Ordering::SeqCst), 1);

    // An event that is not listened for does nothing.
    assert!(h.input_event(1, INPUT_FOCUS).is_empty());
    assert_eq!(clicks.load(Ordering::SeqCst), 1);
    assert!(h.errors().is_empty());
}

#[test]
fn string_input_tracks_user_and_application_values() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let app_value = Arc::new(Mutex::new(None::<&str>));
    let (s, a) = (seen.clone(), app_value.clone());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let input = ElementStringComponent.at(site, "text", "name", true, "");
        input.placeholder().text("Your name");
        if input.is_changed() {
            s.lock().unwrap().push(input.value());
        }
        if let Some(v) = *a.lock().unwrap() {
            input.set_value(v.to_owned());
        }
        let mut empty = false;
        input.with_value(&mut |v| empty = v.is_empty());
        input.set_enabled(input.is_set() || empty);
    });
    assert_eq!(
        h.create(),
        [
            "create #1 stringInput/text",
            "prop #1 id=String(\"name\")",
            "prop #1 required=Bool(true)",
            "prop #1 value=String(\"\")",
            "prop #1 enabled=Bool(true)",
            "listeners #1 =",
            "slot #1 \"placeholder\" = [\"Your name\"]",
            "slot #0 \"\" = [#1]",
        ]
    );

    // The value is listened for, so receiving it rebuilds, and the build reads it.
    // Nothing in the presentation changed, so nothing is sent.
    assert!(h.input_value(1, "Bob").is_empty());
    assert_eq!(*seen.lock().unwrap(), ["Bob"]);

    // The application sets a value: it is sent as a prop.
    *app_value.lock().unwrap() = Some("Alice");
    assert_eq!(h.input_value(1, "Bob"), ["prop #1 value=String(\"Alice\")"]);
    // The build saw the value input again, but the user's value was unchanged.
    assert_eq!(*seen.lock().unwrap(), ["Bob", "Bob"]);
    assert!(h.errors().is_empty());
}

#[test]
fn boolean_and_number_inputs_report_set_values() {
    let state = Arc::new(Mutex::new((None::<bool>, f64::NAN)));
    let st = state.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let row = site.fragment();
        let flag = ElementBooleanComponent.at(row.next(), "check", "flag", false, None);
        let num = ElementNumberComponent.at(row.next(), "spin", "num", true, 0.0, 10.0, f64::NAN);
        flag.is_changed();
        num.is_changed();
        let mut st = st.lock().unwrap();
        st.0 = flag.is_set().then(|| flag.value()).flatten();
        st.1 = if num.is_set() { num.value() } else { f64::NAN };
    });
    let log = h.create();
    assert!(log.contains(&"prop #1 value=Null".to_string()), "{log:?}");
    assert!(
        log.contains(&"prop #2 minValue=Number(0.0)".to_string()),
        "{log:?}"
    );
    assert!(
        log.contains(&"prop #2 maxValue=Number(10.0)".to_string()),
        "{log:?}"
    );
    assert!(
        log.contains(&"prop #2 value=Number(NaN)".to_string()),
        "{log:?}"
    );

    h.input_value(1, true);
    h.input_value(2, 7.5);
    let (flag, num) = *state.lock().unwrap();
    assert_eq!(flag, Some(true));
    assert_eq!(num, 7.5);
    assert!(h.errors().is_empty());
}

#[test]
fn page_control_clamps_page_numbers() {
    let request = Arc::new(Mutex::new(None::<isize>));
    let r = request.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let pages = ElementPageComponent.at(site, "tabs", "p", 3, 0);
        pages.is_changed();
        if let Some(n) = *r.lock().unwrap() {
            pages.change_page(n);
        }
        pages.current_page().text(&format!(
            "page {} of {}",
            pages.page_number(),
            pages.page_count()
        ));
    });
    assert_eq!(
        h.create(),
        [
            "create #1 page/tabs",
            "prop #1 id=String(\"p\")",
            "prop #1 pageCount=Number(3.0)",
            "prop #1 pageNumber=Number(0.0)",
            "prop #1 enabled=Bool(true)",
            "listeners #1 =",
            "slot #1 \"currentPage\" = [\"page 0 of 3\"]",
            "slot #0 \"\" = [#1]",
        ]
    );

    // The user moves to page 1: the control follows the presenter (no prop is sent
    // back) and the build sees the new page.
    assert_eq!(
        h.input_value(1, 1.0),
        ["slot #1 \"currentPage\" = [\"page 1 of 3\"]"]
    );

    // The application changes the page: out-of-range requests are clamped.
    *request.lock().unwrap() = Some(7);
    assert_eq!(
        h.input_value(1, 1.0),
        [
            "prop #1 pageNumber=Number(2.0)",
            "slot #1 \"currentPage\" = [\"page 2 of 3\"]",
        ]
    );
    *request.lock().unwrap() = Some(-5);
    assert_eq!(
        h.input_value(1, 1.0),
        [
            "prop #1 pageNumber=Number(0.0)",
            "slot #1 \"currentPage\" = [\"page 0 of 3\"]",
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn expander_follows_user_and_application_state() {
    let app = Arc::new(Mutex::new(None::<bool>));
    let a = app.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let exp = ElementExpanderComponent.at(site, "section", "more");
        exp.label().text("More");
        if let Some(expanded) = *a.lock().unwrap() {
            exp.set_expanded(expanded);
        }
        if exp.is_expanded() {
            exp.content().text("Details");
        }
        exp.is_changed();
    });
    assert_eq!(
        h.create(),
        [
            "create #1 expander/section",
            "prop #1 id=String(\"more\")",
            "prop #1 expanded=Bool(false)",
            "prop #1 enabled=Bool(true)",
            "listeners #1 +,-",
            "slot #1 \"label\" = [\"More\"]",
            "slot #0 \"\" = [#1]",
        ]
    );

    // The user expands it: the control follows the presenter (no prop is sent back)
    // and the build fills in the content.
    assert_eq!(
        h.input_event(1, INPUT_EXPAND),
        ["slot #1 \"\" = [\"Details\"]"]
    );

    // The user collapses it: the content is remembered, so nothing is sent.
    assert!(h.input_event(1, INPUT_COLLAPSE).is_empty());

    // The application expands it: the prop is sent; the content is unchanged.
    *app.lock().unwrap() = Some(true);
    assert_eq!(
        h.input_event(1, INPUT_COLLAPSE),
        ["prop #1 expanded=Bool(true)"]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn selection_group_tracks_its_options() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let s = seen.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let group = ElementSelectionComponent.at(site, "radio", "color", false);
        group.label().text("Color");
        for value in ["red", "green"] {
            let option = group.add_option(value, false);
            option.label().text(value);
            option.is_changed();
        }
        s.lock().unwrap().push(group.get_selection().join(","));
    });
    assert_eq!(
        h.create(),
        [
            "create #1 selection+/radio",
            "create #2 selection/radio",
            "prop #2 id=String(\"color-red\")",
            "prop #2 required=Bool(false)",
            "prop #2 value=Bool(false)",
            "prop #2 enabled=Bool(true)",
            "listeners #2 =",
            "slot #2 \"label\" = [\"red\"]",
            "create #3 selection/radio",
            "prop #3 id=String(\"color-green\")",
            "prop #3 required=Bool(false)",
            "prop #3 value=Bool(false)",
            "prop #3 enabled=Bool(true)",
            "listeners #3 =",
            "slot #3 \"label\" = [\"green\"]",
            "slot #1 \"\" = [#2 #3]",
            "slot #1 \"label\" = [\"Color\"]",
            "slot #0 \"\" = [#1]",
        ]
    );

    // The user picks red: nothing is sent back, since the element already shows it.
    assert_eq!(h.input_value(2, true), Vec::<String>::new());
    // The user picks green: only one option may be selected, so the group turns red
    // off in the build that follows, and the build never sees both selected.
    assert_eq!(h.input_value(3, true), ["prop #2 value=Bool(false)"]);
    assert_eq!(*seen.lock().unwrap(), ["", "red", "green"]);
    assert!(h.errors().is_empty());
}

#[test]
fn selection_group_leaves_application_selections_alone() {
    let knobs = Arc::new(Knobs::default());
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let (k, s) = (knobs.clone(), seen.clone());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        k.capture(site);
        let group = ElementSelectionComponent.at(site, "radio", "color", false);
        let red = group.add_option("red", true);
        let green = group.add_option("green", false);
        red.is_changed();
        green.is_changed();
        // The application selects green as well, once.
        if *k.name.lock().unwrap() == "pick green" {
            *k.name.lock().unwrap() = "";
            green.set_value(true);
        }
        s.lock().unwrap().push(group.get_selection().join(","));
    });
    h.create();
    *knobs.name.lock().unwrap() = "pick green";
    knobs.refresh();
    assert_eq!(h.pong(), ["prop #3 value=Bool(true)"]);
    // Mutual exclusion only applies to what the user selects, so another build leaves
    // both selected; turning red off is up to the application.
    knobs.refresh();
    assert!(h.pong().is_empty());
    assert_eq!(*seen.lock().unwrap(), ["red", "red,green", "red,green"]);
    assert!(h.errors().is_empty());
}

#[test]
fn container_group_keys_its_containers_in_its_style() {
    let knobs = Arc::new(Knobs {
        text: Mutex::new("a b".into()),
        ..Default::default()
    });
    let k = knobs.clone();
    let ds: Arc<dyn StandardDS> = Arc::new(StandardElementDS::new());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        k.capture(site);
        let group = ds.container_group(site, "tabs");
        group.label().text("Sections");
        for key in k.text.lock().unwrap().split_whitespace() {
            group.add(key).content().text(key);
        }
    });
    assert_eq!(
        h.create(),
        [
            "create #1 container+/tabs",
            "create #2 container/tabs",
            "slot #2 \"\" = [\"a\"]",
            "create #3 container/tabs",
            "slot #3 \"\" = [\"b\"]",
            "slot #1 \"\" = [#2 #3]",
            "slot #1 \"label\" = [\"Sections\"]",
            "slot #0 \"\" = [#1]",
        ]
    );

    // The containers are reused by key, in their new order; one that isn't added is
    // dropped.
    *knobs.text.lock().unwrap() = "c a".into();
    knobs.refresh();
    assert_eq!(
        h.pong(),
        [
            "create #4 container/tabs",
            "slot #4 \"\" = [\"c\"]",
            "slot #1 \"\" = [#4 #2]",
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn expander_group_prefixes_ids_and_expands_one_at_a_time() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let s = seen.clone();
    let ds: Arc<dyn StandardDS> = Arc::new(StandardElementDS::new());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let group = ds.expander_group(site, "accordion", "faq", false);
        let expanded: Vec<_> = ["a", "b"]
            .into_iter()
            .filter(|key| {
                let expander = group.add(key);
                expander.label().text(key);
                expander.is_changed();
                expander.is_expanded()
            })
            .collect();
        s.lock().unwrap().push(expanded.join(","));
    });
    assert_eq!(
        h.create(),
        [
            "create #1 expander+/accordion",
            "create #2 expander/accordion",
            "prop #2 id=String(\"faq-a\")",
            "prop #2 expanded=Bool(false)",
            "prop #2 enabled=Bool(true)",
            "listeners #2 +,-",
            "slot #2 \"label\" = [\"a\"]",
            "create #3 expander/accordion",
            "prop #3 id=String(\"faq-b\")",
            "prop #3 expanded=Bool(false)",
            "prop #3 enabled=Bool(true)",
            "listeners #3 +,-",
            "slot #3 \"label\" = [\"b\"]",
            "slot #1 \"\" = [#2 #3]",
            "slot #0 \"\" = [#1]",
        ]
    );
    // The user expands a: nothing is sent back, since the element already shows it.
    assert_eq!(h.input_event(2, INPUT_EXPAND), Vec::<String>::new());
    // The user expands b: only one may be expanded, so the group collapses a in the
    // build that follows, and the build never sees both expanded.
    assert_eq!(
        h.input_event(3, INPUT_EXPAND),
        ["prop #2 expanded=Bool(false)"]
    );
    assert_eq!(*seen.lock().unwrap(), ["", "a", "b"]);
    assert!(h.errors().is_empty());
}

#[test]
fn button_group_prefixes_ids_and_reports_clicks() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let s = seen.clone();
    let ds: Arc<dyn StandardDS> = Arc::new(StandardElementDS::new());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let group = ds.button_group(site, "toolbar", "edit");
        for key in ["cut", "copy"] {
            let button = group.add(key);
            button.label().text(key);
            if button.is_clicked() {
                s.lock().unwrap().push(key.to_owned());
            }
        }
    });
    assert_eq!(
        h.create(),
        [
            "create #1 button+/toolbar",
            "create #2 button/toolbar",
            "prop #2 id=String(\"edit-cut\")",
            "prop #2 enabled=Bool(true)",
            "listeners #2 c",
            "slot #2 \"label\" = [\"cut\"]",
            "create #3 button/toolbar",
            "prop #3 id=String(\"edit-copy\")",
            "prop #3 enabled=Bool(true)",
            "listeners #3 c",
            "slot #3 \"label\" = [\"copy\"]",
            "slot #1 \"\" = [#2 #3]",
            "slot #0 \"\" = [#1]",
        ]
    );
    // A click is reported by the clicked button alone, and changes nothing.
    assert!(h.input_event(3, INPUT_CLICK).is_empty());
    assert_eq!(*seen.lock().unwrap(), ["copy"]);
    assert!(h.errors().is_empty());
}

#[test]
fn element_design_system_offers_every_standard_control() {
    let ds: Arc<dyn StandardDS> = Arc::new(StandardElementDS::new());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let row = site.fragment();
        ds.icon(row.next(), "star");
        let button = ds.button(row.next(), "primary", "ok");
        button.label().text("OK");
        button.is_clicked();
        let name = ds.string_input(row.next(), "text", "name", false, "");
        name.is_changed();
    });
    assert_eq!(
        h.create(),
        [
            "create #1 icon/star",
            "create #2 button/primary",
            "prop #2 id=String(\"ok\")",
            "prop #2 enabled=Bool(true)",
            "listeners #2 c",
            "slot #2 \"label\" = [\"OK\"]",
            "create #3 stringInput/text",
            "prop #3 id=String(\"name\")",
            "prop #3 required=Bool(false)",
            "prop #3 value=String(\"\")",
            "prop #3 enabled=Bool(true)",
            "listeners #3 =",
            "slot #0 \"\" = [#1 #2 #3]",
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn default_design_system_components_are_inert() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let s = seen.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let ds = StandardDSComponents::default();
        let row = site.fragment();
        ds.icon(row.next(), "star");
        let button = ds.button(row.next(), "primary", "ok");
        button.label().text("OK");
        let input = ds.string_input(row.next(), "text", "name", true, "default");
        input.placeholder().text("Your name");
        let items = ds.list(row.next(), "bullets");
        items.next().text("one");
        let group = ds.selection(row.next(), "radio", "pick", false);
        let option = group.add_option("a", false);
        s.lock().unwrap().push(format!(
            "clicked={} changed={} set={} value={:?} items={} selected={} option={}",
            button.is_clicked(),
            input.is_changed(),
            input.is_set(),
            input.value(),
            items.next().get_child().into_option().is_some(),
            group.has_selection("a"),
            option.value(),
        ));
    });
    // Nothing is placed at the sites, so the root content is empty.
    assert_eq!(h.create(), ["slot #0 \"\" = []"]);
    assert_eq!(
        *seen.lock().unwrap(),
        [
            "clicked=false changed=false set=false value=\"\" items=false selected=false option=false"
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn window_has_a_title_and_content_and_reports_clicks_closes_and_messages() {
    type Seen = Arc<Mutex<Vec<String>>>;
    let seen: Seen = Arc::default();
    let s = seen.clone();
    let ds: Arc<dyn StandardDS> = Arc::new(StandardElementDS::new());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let window = ds.window(site, "panel", "Hello");
        window.content().text("x");
        if window.is_clicked() {
            s.lock().unwrap().push("click".into());
        }
        if window.close_requested() {
            s.lock().unwrap().push("close".into());
        }
        if let Some((name, value)) = window.take_message(&[MSG_KEY]) {
            s.lock()
                .unwrap()
                .push(format!("{name} {}", value.as_str().unwrap_or_default()));
        }
    });
    // Clicks, requests to close, and key messages are listened for.
    assert_eq!(
        h.create(),
        [
            "create #1 window/panel",
            "prop #1 title=String(\"Hello\")",
            "listeners #1 c,x,key",
            "slot #1 \"\" = [\"x\"]",
            "slot #0 \"\" = [#1]",
        ]
    );
    h.input_event(1, INPUT_CLICK);
    h.input_event(1, INPUT_REMOVE);
    h.input_message(1, MSG_KEY, "Control+k");
    // A message with another name isn't listened for, so it is neither built for nor
    // taken.
    h.input_message(1, "other", "x");
    assert_eq!(*seen.lock().unwrap(), ["click", "close", "key Control+k"]);
    assert!(h.errors().is_empty());
}

#[test]
fn components_at_ignored_positions_return_inert_controls() {
    let ds = StandardElementDS::new();
    let ignored: &dyn ChildPosition = InertLocation::as_ref();
    let window = ds.window(ignored, "layer", "Title");
    let container = ds.container(window.content(), "card");
    container.slot(SLOT_TITLE).text("Title");
    let items = ds.list(container.content(), "bullets");
    items.next().text("one");
    let button = ds.button(items.next(), "plain", "ok");
    button.label().text("OK");
    assert!(!button.is_clicked());
    let group = ds.selection(ignored, "radio", "group", false);
    assert!(!group.add_option("a", true).value());
    let sections = ds.container_group(ignored, "tabs");
    sections.add("a").content().text("x");
    let faq = ds.expander_group(ignored, "accordion", "faq", false);
    assert!(!faq.add("a").is_expanded());
    let tools = ds.button_group(ignored, "toolbar", "edit");
    assert!(!tools.add("cut").is_clicked());
    assert!(ignored.select("a").get_child().is_ignored());
    assert!(ignored.mapped().next("a").get_child().is_ignored());
}
