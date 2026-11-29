//! The app component: [`AppInstance`], the gallery.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, Observable, SiteRef, StandardDS,
};
use retrace_dioxus::{PROP_ALIGN, PROP_JUSTIFY};

use crate::design_system::{
    AppDS, BOOLEAN_INPUT_STYLE_CHECKBOX, CONTAINER_STYLE_H1, CONTAINER_STYLE_H2,
    CONTAINER_STYLE_MENU, CONTAINER_STYLE_PAGE, MENU_ITEM_PROP_ACTIVE, PAGE_SLOT_HEADER,
    PAGE_SLOT_NAVIGATION, TITLE_PROP_SIZE,
};
use crate::gallery::{Demo, categories};

/// An instance of the app, which [`AppDS::app`] places: the gallery, a page with a
/// header, the navigation of the demos, and the demo that is shown.
///
/// `#[delegate_trait(ComponentImplDelegate)]` is a promise to implement
/// [`ComponentImpl`], whose [`base`](ComponentImpl::base) is the [`ComponentBase`] that
/// does the hard part of being a node, and in return the instance is a node: it can be
/// placed at a site, and is built again when what it read changes.
#[delegate_trait(ComponentImplDelegate)]
pub struct AppInstance {
    /// What makes the instance a node.
    base: ComponentBase,
    /// The design system, which the instance builds with.
    ds: Arc<AppDS>,
    /// The demos, by category, in navigation order.
    categories: Vec<(&'static str, Vec<Demo>)>,
}

impl AppInstance {
    /// A new instance, which builds with the design system `ds`, in the build context
    /// `ctx` that it is made in.
    pub fn new(ds: Arc<AppDS>, ctx: &Arc<dyn BuildContext>) -> Self {
        Self {
            base: ComponentBase::new(ctx.clone()),
            categories: categories(&ds),
            ds,
        }
    }
}

impl ComponentImpl for AppInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: SiteRef) -> BuildResult {
        let ds = &*self.ds;
        let state = &ds.state;

        // The gallery is the root's content, so what it puts at its site is the app's
        // windows: it has one, a page, which fills the window.
        let page = ds.container(target, CONTAINER_STYLE_PAGE);

        // The header: the gallery's name, and the dark mode switch, at either end.
        let header = ds.container(page.slot(PAGE_SLOT_HEADER), "row");
        header.init_str(PROP_JUSTIFY, "space-between");
        header.init_str(PROP_ALIGN, "center");
        let ends = header.content().fragment();
        let title = ds.container(ends.next(), CONTAINER_STYLE_H1);
        title.init_str(TITLE_PROP_SIZE, "4");
        title.content().text("Retrace gallery");
        // The check box shows the app's state, and changes it.  The state is shared,
        // since the root renderer reads it too: changing it builds the root again.
        let dark = ds.boolean_input(
            ends.next(),
            BOOLEAN_INPUT_STYLE_CHECKBOX,
            "dark",
            false,
            Some(*state.dark_mode.lock_read(None)),
        );
        dark.label().text("Dark mode");
        if dark.is_changed() {
            *state.dark_mode.lock_change() = dark.value() == Some(true);
        }

        // The navigation: a menu with a list for each category, of an item for each of
        // its demos.  Every item's click is read, which is also what makes them live,
        // and the demo whose item was clicked is the one shown, in the app's state.
        let menu = ds.container(page.slot(PAGE_SLOT_NAVIGATION), CONTAINER_STYLE_MENU);
        let lists = menu.content().fragment();
        let mut items = Vec::new();
        for (category, demos) in &self.categories {
            let list = ds.menu_list(
                lists.next(),
                &format!("nav-{}", category.to_lowercase()),
                category,
            );
            for demo in demos {
                let item = list.add(demo.key);
                item.label().text(demo.name);
                if item.is_clicked() {
                    *state.gallery_page.lock_change() = demo.key.to_owned();
                }
                items.push((item, demo));
            }
        }

        // The demo shown: the one whose key is the app's state, or the first.  Reading
        // the state with this instance's refresh listener builds it again when it
        // changes.  Its item is the active one.
        let shown = state
            .gallery_page
            .lock_read(Some(&target.context().refresh_listener()))
            .clone();
        let shown = items
            .iter()
            .position(|(_, demo)| demo.key == shown)
            .unwrap_or(0);
        for (i, (item, _)) in items.iter().enumerate() {
            item.set_bool(MENU_ITEM_PROP_ACTIVE, i == shown);
        }

        // The demo, in a column in the page's main area: its name, and the demo itself.
        // The navigation is rendered beside it, whatever order they are built in.
        let column = ds.column(page.content(), 16.0);
        let Some((_, demo)) = items.get(shown) else {
            return Ok(());
        };
        ds.container(column.next(), CONTAINER_STYLE_H2)
            .content()
            .text(demo.name);
        // `select` shows the site for this demo, and keeps the sites of the others,
        // with their state, for when they are shown again.
        demo.component.at(column.next().select(demo.key));
        Ok(())
    }
}
