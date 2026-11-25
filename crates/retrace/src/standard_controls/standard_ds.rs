//! The standard design system: every standard control, offered by one object.
//!
//! With its implementation based on the element protocol: the standard element-based
//! design system, [`StandardElementDS`].
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use delegate_trait::{DelegateProvider, delegate_trait};

use super::{
    BooleanComponent, ButtonComponent, ButtonControl, ButtonGroupComponent, ButtonGroupControl,
    ContainerComponent, ContainerControl, ContainerGroupComponent, ContainerGroupControl,
    DisplayComponent, DisplayControl, ElementBooleanComponent, ElementButtonComponent,
    ElementButtonGroupComponent, ElementContainerComponent, ElementContainerGroupComponent,
    ElementDisplayComponent, ElementExpanderComponent, ElementExpanderGroupComponent,
    ElementIconComponent, ElementImageComponent, ElementListComponent, ElementNumberComponent,
    ElementNumberFormatterComponent, ElementPageComponent, ElementSelectionComponent,
    ElementStringComponent, ElementStringFormatterComponent, ElementWindowComponent,
    ExpanderComponent, ExpanderControl, ExpanderGroupComponent, ExpanderGroupControl,
    FormatterComponent, IconComponent, ImageComponent, ImageControl, InputControl, ListComponent,
    NumberComponent, PageComponent, PageControl, SelectionComponent, SelectionControl,
    StringComponent, StringControl, WindowComponent, WindowControl,
};
use crate::core::{ChildPosition, Fragment};
use crate::inerts::InertComponent;

/// The standard design system interface: every standard control, offered by one object.
/// This is implemented by the retrace project for all supported presenters.
///
/// Each method places the corresponding standard control, with the same parameters as
/// that component's `at` method.  The default implementations are the no-op components
/// (see [`StandardDSComponents::default`]); an implementation normally gets all the
/// methods from the blanket implementation for [`StandardDSProvider`]s instead.
///
/// A design system is shared by build procedures, which may run on any thread, so it is
/// `Send + Sync`.
pub trait StandardDS: Send + Sync {
    /// Add an icon to the UI.  See [`IconComponent::at`].
    fn icon(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        IconComponent::at(InertComponent::as_ref(), site, name)
    }

    /// Add a display-only component.  See [`DisplayComponent::at`].
    fn display(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        DisplayComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add a formatted string.  See [`FormatterComponent::at`].
    fn string_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        FormatterComponent::<str>::at(InertComponent::as_ref(), site, style, data)
    }

    /// Add a formatted number.  See [`FormatterComponent::at`].
    fn number_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: f64,
    ) -> Arc<dyn DisplayControl> {
        FormatterComponent::<f64>::at(InertComponent::as_ref(), site, style, &data)
    }

    /// Add a window. See [`WindowComponent::at`]
    fn window(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        WindowComponent::at(InertComponent::as_ref(), site, style, title)
    }

    /// Add a container.  See [`ContainerComponent::at`].
    fn container(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerControl> {
        ContainerComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add an image.  See [`ImageComponent::at`].
    fn image(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        ImageComponent::at(InertComponent::as_ref(), site, style, src)
    }

    /// Add a sequential list.  See [`ListComponent::at`].
    fn list(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        ListComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add a page component.  See [`PageComponent::at`].
    fn pages(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        PageComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            page_count,
            initial_page,
        )
    }

    /// Add an expander.  See [`ExpanderComponent::at`].
    fn expander(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        ExpanderComponent::at(InertComponent::as_ref(), site, style, id)
    }

    /// Add a button.  See [`ButtonComponent::at`].
    fn button(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        ButtonComponent::at(InertComponent::as_ref(), site, style, id)
    }

    /// Add a Boolean input.  See [`BooleanComponent::at`].
    fn boolean_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        BooleanComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    /// Add a number input.  See [`NumberComponent::at`].
    #[allow(clippy::too_many_arguments)]
    fn number_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        NumberComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            min_value,
            max_value,
            default_value,
        )
    }

    /// Add a string input.  See [`StringComponent::at`].
    fn string_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        StringComponent::at(
            InertComponent::as_ref(),
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    /// Add a selection group.  See [`SelectionComponent::at`].
    fn selection(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        SelectionComponent::at(InertComponent::as_ref(), site, style, id, multi)
    }

    /// Add a container group.  See [`ContainerGroupComponent::at`].
    fn container_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerGroupControl> {
        ContainerGroupComponent::at(InertComponent::as_ref(), site, style)
    }

    /// Add an expander group.  See [`ExpanderGroupComponent::at`].
    fn expander_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn ExpanderGroupControl> {
        ExpanderGroupComponent::at(InertComponent::as_ref(), site, style, id, multi)
    }

    /// Add a button group.  See [`ButtonGroupComponent::at`].
    fn button_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonGroupControl> {
        ButtonGroupComponent::at(InertComponent::as_ref(), site, style, id)
    }
}

/// Every provider of [`StandardDSComponents`] is a [`StandardDS`], forwarding each
/// method to the corresponding component.
impl<T> StandardDS for T
where
    T: DelegateProvider + Send + Sync,
    T::Target: StandardDSProvider,
{
    fn icon(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .icon_impl
            .at(site, name)
    }

    fn display(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .display_impl
            .at(site, style)
    }

    fn string_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .string_formatter_impl
            .at(site, style, data)
    }

    fn number_formatter(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: f64,
    ) -> Arc<dyn DisplayControl> {
        self.delegate_ref()
            .standard_components()
            .number_formatter_impl
            .at(site, style, &data)
    }

    fn window(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        self.delegate_ref()
            .standard_components()
            .window_impl
            .at(site, style, title)
    }

    fn container(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerControl> {
        self.delegate_ref()
            .standard_components()
            .container_impl
            .at(site, style)
    }

    fn image(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        self.delegate_ref()
            .standard_components()
            .image_impl
            .at(site, style, src)
    }

    fn list(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        self.delegate_ref()
            .standard_components()
            .list_impl
            .at(site, style)
    }

    fn pages(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        self.delegate_ref().standard_components().page_impl.at(
            site,
            style,
            id,
            page_count,
            initial_page,
        )
    }

    fn expander(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        self.delegate_ref()
            .standard_components()
            .expander_impl
            .at(site, style, id)
    }

    fn button(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        self.delegate_ref()
            .standard_components()
            .button_impl
            .at(site, style, id)
    }

    fn boolean_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        self.delegate_ref().standard_components().boolean_impl.at(
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    fn number_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        self.delegate_ref().standard_components().number_impl.at(
            site,
            style,
            id,
            required,
            min_value,
            max_value,
            default_value,
        )
    }

    fn string_input(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        self.delegate_ref().standard_components().string_impl.at(
            site,
            style,
            id,
            required,
            default_value,
        )
    }

    fn selection(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        self.delegate_ref()
            .standard_components()
            .selection_group_impl
            .at(site, style, id, multi)
    }

    fn container_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
    ) -> Arc<dyn ContainerGroupControl> {
        self.delegate_ref()
            .standard_components()
            .container_group_impl
            .at(site, style)
    }

    fn expander_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn ExpanderGroupControl> {
        self.delegate_ref()
            .standard_components()
            .expander_group_impl
            .at(site, style, id, multi)
    }

    fn button_group(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonGroupControl> {
        self.delegate_ref()
            .standard_components()
            .button_group_impl
            .at(site, style, id)
    }
}

/// The components of the standard design system, which the retrace project implements
/// for every presenter that it supports.
///
/// This is itself a [`StandardDS`] (through [`StandardDSProvider`]), and any other type
/// that provides one is too.  The struct is not exhaustive, so that components can be
/// added: start from [`default`](Self::default), whose components are all no-ops, and
/// replace the ones that are implemented.
#[derive(Clone)]
#[non_exhaustive]
#[delegate_trait(StandardDSProviderDelegate)]
pub struct StandardDSComponents {
    /// The [`IconComponent`] implementation.
    pub icon_impl: Arc<dyn IconComponent>,
    /// The [`DisplayComponent`] implementation.
    pub display_impl: Arc<dyn DisplayComponent>,
    /// The [`FormatterComponent`] implementation for strings.
    pub string_formatter_impl: Arc<dyn FormatterComponent<str>>,
    /// The [`FormatterComponent`] implementation for numbers.
    pub number_formatter_impl: Arc<dyn FormatterComponent<f64>>,
    /// The [`WindowComponent`] implementation.
    pub window_impl: Arc<dyn WindowComponent>,
    /// The [`ContainerComponent`] implementation.
    pub container_impl: Arc<dyn ContainerComponent>,
    /// The [`ImageComponent`] implementation.
    pub image_impl: Arc<dyn ImageComponent>,
    /// The [`ListComponent`] implementation.
    pub list_impl: Arc<dyn ListComponent>,
    /// The [`PageComponent`] implementation.
    pub page_impl: Arc<dyn PageComponent>,
    /// The [`ExpanderComponent`] implementation.
    pub expander_impl: Arc<dyn ExpanderComponent>,
    /// The [`ButtonComponent`] implementation.
    pub button_impl: Arc<dyn ButtonComponent>,
    /// The [`BooleanComponent`] implementation.
    pub boolean_impl: Arc<dyn BooleanComponent>,
    /// The [`NumberComponent`] implementation.
    pub number_impl: Arc<dyn NumberComponent>,
    /// The [`StringComponent`] implementation.
    pub string_impl: Arc<dyn StringComponent>,
    /// The [`SelectionComponent`] implementation.
    pub selection_group_impl: Arc<dyn SelectionComponent>,
    /// The [`ContainerGroupComponent`] implementation.
    pub container_group_impl: Arc<dyn ContainerGroupComponent>,
    /// The [`ExpanderGroupComponent`] implementation.
    pub expander_group_impl: Arc<dyn ExpanderGroupComponent>,
    /// The [`ButtonGroupComponent`] implementation.
    pub button_group_impl: Arc<dyn ButtonGroupComponent>,
}

/// Every component is the no-op implementation, [`InertComponent`]'s.
impl Default for StandardDSComponents {
    fn default() -> Self {
        Self {
            icon_impl: InertComponent::arc(),
            display_impl: InertComponent::arc(),
            string_formatter_impl: InertComponent::arc(),
            number_formatter_impl: InertComponent::arc(),
            window_impl: InertComponent::arc(),
            container_impl: InertComponent::arc(),
            image_impl: InertComponent::arc(),
            list_impl: InertComponent::arc(),
            page_impl: InertComponent::arc(),
            expander_impl: InertComponent::arc(),
            button_impl: InertComponent::arc(),
            boolean_impl: InertComponent::arc(),
            number_impl: InertComponent::arc(),
            string_impl: InertComponent::arc(),
            selection_group_impl: InertComponent::arc(),
            container_group_impl: InertComponent::arc(),
            expander_group_impl: InertComponent::arc(),
            button_group_impl: InertComponent::arc(),
        }
    }
}

/// A provider of the components of the standard design system.
///
/// A design system implementation gets a blanket implementation of [`StandardDS`] by
/// implementing this trait and declaring `#[delegate_trait(StandardDSProviderDelegate)]`.
#[delegate_trait(StandardDSProviderDelegate)]
pub trait StandardDSProvider {
    /// Get the standard components.
    fn standard_components(&self) -> &StandardDSComponents;
}

impl StandardDSProvider for StandardDSComponents {
    fn standard_components(&self) -> &StandardDSComponents {
        self
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// The element-based implementation of the standard design system
/// ([`StandardDS`](crate::standard_controls::StandardDS)): every standard component is
/// its element-based implementation (for example [`ElementButtonComponent`]).
#[derive(Clone)]
#[delegate_trait(StandardDSProviderDelegate)]
pub struct StandardElementDS {
    components: StandardDSComponents,
}

impl StandardDSProvider for StandardElementDS {
    fn standard_components(&self) -> &StandardDSComponents {
        &self.components
    }
}

impl StandardElementDS {
    /// Create the standard element-based design system.
    pub fn new() -> Self {
        Self {
            components: StandardDSComponents {
                icon_impl: Arc::new(ElementIconComponent),
                display_impl: Arc::new(ElementDisplayComponent),
                string_formatter_impl: Arc::new(ElementStringFormatterComponent),
                number_formatter_impl: Arc::new(ElementNumberFormatterComponent),
                window_impl: Arc::new(ElementWindowComponent),
                container_impl: Arc::new(ElementContainerComponent),
                image_impl: Arc::new(ElementImageComponent),
                list_impl: Arc::new(ElementListComponent),
                page_impl: Arc::new(ElementPageComponent),
                expander_impl: Arc::new(ElementExpanderComponent),
                button_impl: Arc::new(ElementButtonComponent),
                boolean_impl: Arc::new(ElementBooleanComponent),
                number_impl: Arc::new(ElementNumberComponent),
                string_impl: Arc::new(ElementStringComponent),
                selection_group_impl: Arc::new(ElementSelectionComponent),
                container_group_impl: Arc::new(ElementContainerGroupComponent),
                expander_group_impl: Arc::new(ElementExpanderGroupComponent),
                button_group_impl: Arc::new(ElementButtonGroupComponent),
            },
        }
    }

    /// The components, for building an extended design system on top of this one.
    pub fn components(&self) -> &StandardDSComponents {
        &self.components
    }
}

impl Default for StandardElementDS {
    fn default() -> Self {
        Self::new()
    }
}
