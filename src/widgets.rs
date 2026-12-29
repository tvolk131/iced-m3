//! Construct components with shared typography, layout and interaction targets.
use crate::{
    AppBar, Button, Checkbox, Chip, Date, DatePicker, DateSelection, Element, Fab, FabMenuItem,
    FullScreenDialog, ListItem, Menu, MenuItem, NavigationBar, NavigationItem, NavigationRail,
    Radio, RadioGroup, RadioOption, RangeSlider, Search, Segment, SegmentSelection,
    SegmentedButtons, Select, SelectOption, Slider, Snackbar, Switch, Tab, Tabs, TextField, Theme,
    Time, TimePart, TimePicker, Tooltip, TypeScale, Typography, app_bar, assist_chip, button,
    checkbox, date_input, date_picker, extended_fab, fab, filter_chip, full_screen_dialog,
    input_chip, list_item, navigation_bar, navigation_rail, radio, radio_group, range_slider,
    search_bar, segmented_buttons, select, slider, snackbar, suggestion_chip, switch, tabs,
    text_field, time_input, time_picker,
};
use iced::widget;
use std::ops::RangeInclusive;

/// Component layout and appearance, chosen separately from theme motion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Recipe {
    /// Keep the original component dimensions.
    #[default]
    Baseline,
    /// Use the current Expressive geometry on supporting builders.
    Expressive,
}

/// A view factory with an owned typography snapshot, a [`Recipe`] and a
/// [`crate::TargetSize`]. [`Theme::widgets`] starts with baseline layouts
/// and compact targets. Recreate it when typography or motion settings change.
/// Custom child widgets keep their own typography. Colors and shape roles still
/// resolve from the theme passed to iced at drawing time.
#[derive(Debug, Clone, Default)]
pub struct Widgets {
    pub(crate) typography: Typography,
    pub(crate) target_size: crate::TargetSize,
    pub(crate) recipe: Recipe,
    pub(crate) indicator_duration: Option<std::time::Duration>,
}

impl Theme {
    /// Construct labels, editors and indicators with this theme's type and motion settings.
    /// iced 0.14 only supplies its application theme during drawing, too late
    /// to change native text layout. This factory resolves metrics up front.
    pub fn widgets(&self) -> Widgets {
        Widgets {
            indicator_duration: Some(self.effective_motion().medium),
            ..self.typography.widgets()
        }
    }
}

impl Widgets {
    /// Choose the layout for sliders, fields, selects, selectable chips,
    /// extended FABs, FAB menus, split buttons, custom toolbars, app bars,
    /// navigation, list rows, search, vertical menus and dial or numeric time pickers.
    /// An explicit choice on a component takes precedence.
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    /// Reserve interaction space on buttons, icon buttons, chips, FABs and
    /// Expressive split buttons. Individual builders can override it.
    pub fn target_size(mut self, size: crate::TargetSize) -> Self {
        self.target_size = size;
        self
    }

    /// A [loading indicator](crate::loading_indicator) with motion known before the first draw.
    pub fn loading_indicator(&self) -> crate::LoadingIndicator {
        crate::loading_indicator().with_duration(self.indicator_duration)
    }

    /// [Linear progress](crate::linear_progress) with motion known before the first draw.
    pub fn linear_progress(&self, value: f32) -> crate::Progress {
        crate::linear_progress(value).with_duration(self.indicator_duration)
    }

    /// [Circular progress](crate::circular_progress) with motion known before the first draw.
    pub fn circular_progress(&self, value: f32) -> crate::Progress {
        crate::circular_progress(value).with_duration(self.indicator_duration)
    }

    pub fn icon_button<'a, Message: 'a>(
        &self,
        icon: impl Into<Element<'a, Message>>,
    ) -> Button<'a, Message> {
        crate::icon_button(icon).target_size(self.target_size)
    }

    pub fn full_screen_dialog<'a, Message>(
        &self,
        title: impl Into<String>,
        body: impl Into<Element<'a, Message>>,
    ) -> FullScreenDialog<'a, Message> {
        full_screen_dialog(title, body).with_typography(self.typography.clone())
    }

    pub fn chip<'a, Message: 'a>(
        &self,
        label: impl widget::text::IntoFragment<'a>,
        selected: bool,
    ) -> Button<'a, Message> {
        crate::components::chip_with_typography(label, selected, &self.typography, self.recipe)
            .target_size(self.target_size)
    }

    pub fn badged<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        count: Option<u32>,
    ) -> Element<'a, Message> {
        crate::variants::badged_with_typography(content, count, &self.typography)
    }
    /// Attach a [short status](crate::badged_text) using this factory's typography.
    pub fn badged_text<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        label: impl AsRef<str>,
    ) -> Element<'a, Message> {
        crate::variants::anchor_badge(content, self.badge_text(label), false)
    }
    pub fn split_button<'a, Message: Clone + 'a>(
        &self,
        label: impl widget::text::IntoFragment<'a>,
        action: Message,
        items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    ) -> Element<'a, Message> {
        if self.recipe == crate::Recipe::Expressive {
            return crate::SplitButton::new(label, action, items)
                .with_typography(self.typography.clone())
                .target_size(self.target_size)
                .into();
        }
        crate::expressive::split_button_with_typography(
            label,
            action,
            items,
            self.typography.clone(),
        )
    }

    pub fn fab_menu<'a, Message: Clone + 'a>(
        &self,
        icon: impl Into<Element<'a, Message>>,
        open: bool,
        toggle: Message,
        items: impl IntoIterator<Item = FabMenuItem<'a, Message>>,
    ) -> Element<'a, Message> {
        if self.recipe == crate::Recipe::Expressive {
            return crate::FabMenu::new(icon, open, toggle, items)
                .with_typography(self.typography.clone())
                .into();
        }
        crate::expressive::fab_menu_with_typography(
            icon,
            open,
            toggle,
            items,
            self.typography.clone(),
        )
    }

    pub fn toolbar<'a, Message>(
        &self,
        items: impl IntoIterator<Item = Element<'a, Message>>,
    ) -> crate::Toolbar<'a, Message> {
        crate::toolbar(items).recipe(self.recipe)
    }
    /// Construct adaptive icon actions and use this factory’s menu typography.
    pub fn action_toolbar<'a, Message: Clone + 'a>(
        &self,
        actions: impl IntoIterator<Item = crate::ToolbarAction<'a, Message>>,
    ) -> crate::Toolbar<'a, Message> {
        crate::expressive::toolbar::adaptive(actions, self.typography.clone())
    }
    pub fn rich_tooltip<'a, Message: Clone + 'a>(
        &self,
        trigger: impl Into<Element<'a, Message>>,
        title: impl Into<String>,
        body: impl Into<Element<'a, Message>>,
    ) -> Menu<'a, Message> {
        crate::variants::rich_tooltip_with_typography(trigger, title, body, &self.typography)
    }
    pub fn menu<'a, Message: Clone + 'a>(
        &self,
        label: impl widget::text::IntoFragment<'a>,
        items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    ) -> Menu<'a, Message> {
        self.menu_button(self.typography(label, TypeScale::LabelLarge), items)
    }

    pub fn menu_button<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    ) -> Menu<'a, Message> {
        crate::menu::menu_button_with_typography(content, items, self.typography.clone())
            .recipe(self.recipe)
    }

    pub fn context_menu<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    ) -> Menu<'a, Message> {
        crate::menu::context_menu_with_typography(content, items, self.typography.clone())
            .recipe(self.recipe)
    }

    pub fn tooltip<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        hint: impl widget::text::IntoFragment<'a>,
    ) -> Tooltip<'a, Message> {
        crate::tooltip::with_typography(content, hint, &self.typography)
    }

    pub fn badge<'a, Message: 'a>(&self, count: u32) -> widget::Container<'a, Message, Theme> {
        crate::components::badge_with_typography(count, &self.typography)
    }

    /// A [short status](crate::badge_text) using this factory's typography.
    pub fn badge_text<'a, Message: 'a>(
        &self,
        label: impl AsRef<str>,
    ) -> widget::Container<'a, Message, Theme> {
        crate::components::badge_text_with_typography(label.as_ref(), &self.typography)
    }

    pub fn date_input<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        value: &str,
    ) -> TextField<'a, Message> {
        date_input(label, value)
            .with_typography(self.typography.clone())
            .recipe(self.recipe)
    }

    pub fn time_input<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        value: &str,
    ) -> TextField<'a, Message> {
        time_input(label, value)
            .with_typography(self.typography.clone())
            .recipe(self.recipe)
    }
    pub fn typography<'a>(
        &self,
        text: impl widget::text::IntoFragment<'a>,
        role: TypeScale,
    ) -> widget::Text<'a, Theme> {
        self.typography.text(text, role)
    }

    pub fn emphasized<'a>(
        &self,
        text: impl widget::text::IntoFragment<'a>,
        role: TypeScale,
    ) -> widget::Text<'a, Theme> {
        self.typography.emphasized(role).text(text)
    }

    pub fn button<'a, Message: 'a>(
        &self,
        label: impl widget::text::IntoFragment<'a>,
    ) -> Button<'a, Message> {
        button(label)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn checkbox<'a, Message>(&self, checked: bool) -> Checkbox<'a, Message> {
        checkbox(checked).with_typography(self.typography.clone())
    }

    pub fn radio<'a, Value: Clone + PartialEq + 'a, Message: 'a>(
        &self,
        label: impl widget::text::IntoFragment<'a>,
        value: Value,
        selected: Option<Value>,
    ) -> Radio<'a, Value, Message> {
        radio(label, value, selected).with_typography(self.typography.clone())
    }

    pub fn radio_group<'a, Value, Message>(
        &self,
        options: impl IntoIterator<Item = RadioOption<Value>>,
        selected: Option<Value>,
    ) -> RadioGroup<'a, Value, Message> {
        radio_group(options, selected).with_typography(self.typography.clone())
    }

    pub fn switch<'a, Message>(&self, checked: bool) -> Switch<'a, Message> {
        switch(checked).with_typography(self.typography.clone())
    }

    pub fn text_field<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        value: &str,
    ) -> TextField<'a, Message> {
        text_field(label, value)
            .with_typography(self.typography.clone())
            .recipe(self.recipe)
    }

    /// Construct an application-owned multiline editor.
    pub fn text_area<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        content: &'a widget::text_editor::Content,
    ) -> crate::TextArea<'a, Message> {
        crate::text_area(label, content)
            .with_typography(self.typography.clone())
            .recipe(self.recipe)
    }

    pub fn assist_chip<'a, Message>(&self, label: impl Into<String>) -> Chip<'a, Message> {
        assist_chip(label)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn suggestion_chip<'a, Message>(&self, label: impl Into<String>) -> Chip<'a, Message> {
        suggestion_chip(label)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn filter_chip<'a, Message>(
        &self,
        label: impl Into<String>,
        selected: bool,
    ) -> Chip<'a, Message> {
        filter_chip(label, selected)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn input_chip<'a, Message>(&self, label: impl Into<String>) -> Chip<'a, Message> {
        input_chip(label)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn fab<'a, Message: 'a>(&self, icon: impl Into<Element<'a, Message>>) -> Fab<'a, Message> {
        fab(icon)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn extended_fab<'a, Message: 'a>(
        &self,
        icon: impl Into<Element<'a, Message>>,
        label: impl widget::text::IntoFragment<'a>,
    ) -> Fab<'a, Message> {
        extended_fab(icon, label)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
            .target_size(self.target_size)
    }

    pub fn list_item<'a, Message>(&self, headline: impl Into<String>) -> ListItem<'a, Message> {
        list_item(headline)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }

    pub fn tabs<'a, Value, Message>(
        &self,
        items: impl IntoIterator<Item = Tab<'a, Value, Message>>,
        selected: Option<Value>,
    ) -> Tabs<'a, Value, Message> {
        tabs(items, selected).with_typography(self.typography.clone())
    }

    /// Choose the navigation layout using this factory's recipe.
    pub fn adaptive_navigation<'a, Message: 'a>(
        &self,
        view: impl Fn(crate::NavigationLayout) -> Element<'a, Message> + 'a,
    ) -> Element<'a, Message> {
        let recipe = self.recipe;
        widget::responsive(move |size| {
            view(crate::NavigationLayout::for_recipe(size.width, recipe))
        })
        .into()
    }
    pub fn navigation_bar<'a, Value, Message>(
        &self,
        items: impl IntoIterator<Item = NavigationItem<'a, Value, Message>>,
        selected: Option<Value>,
    ) -> NavigationBar<'a, Value, Message> {
        navigation_bar(items, selected)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }

    pub fn navigation_rail<'a, Value, Message>(
        &self,
        items: impl IntoIterator<Item = NavigationItem<'a, Value, Message>>,
        selected: Option<Value>,
    ) -> NavigationRail<'a, Value, Message> {
        navigation_rail(items, selected)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }

    pub fn segmented_buttons<'a, Value, Message>(
        &self,
        items: impl IntoIterator<Item = Segment<'a, Value, Message>>,
        selection: SegmentSelection<Value>,
    ) -> SegmentedButtons<'a, Value, Message> {
        segmented_buttons(items, selection).with_typography(self.typography.clone())
    }

    pub fn slider<'a, Message>(
        &self,
        range: RangeInclusive<f32>,
        value: f32,
    ) -> Slider<'a, Message> {
        slider(range, value).with_factory(self)
    }

    pub fn range_slider<'a, Message>(
        &self,
        range: RangeInclusive<f32>,
        values: (f32, f32),
    ) -> RangeSlider<'a, Message> {
        range_slider(range, values).with_factory(self)
    }

    pub fn app_bar<'a, Message>(&self, title: impl Into<String>) -> AppBar<'a, Message> {
        app_bar(title)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }

    pub fn search_bar<'a, Message: 'a>(
        &self,
        placeholder: impl Into<String>,
        value: &str,
    ) -> Search<'a, Message> {
        search_bar(placeholder, value)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }

    pub fn select<'a, Value, Message>(
        &self,
        label: impl Into<String>,
        options: impl IntoIterator<Item = SelectOption<Value>>,
        selected: Option<Value>,
    ) -> Select<'a, Value, Message> {
        select(label, options, selected)
            .with_typography(self.typography.clone())
            .recipe(self.recipe)
    }

    pub fn date_picker<'a, Message>(
        &self,
        month: Date,
        selection: DateSelection,
    ) -> DatePicker<'a, Message> {
        date_picker(month, selection).with_typography(self.typography.clone())
    }

    pub fn scroll_field<'a, Value: ToString + 'a, Message>(
        &self,
        options: impl IntoIterator<Item = Value>,
        selected: Value,
    ) -> crate::ScrollField<'a, Value, Message> {
        crate::scroll_field(options, selected).with_typography(self.typography.clone())
    }
    pub fn time_picker<'a, Message>(&self, value: Time, part: TimePart) -> TimePicker<'a, Message> {
        time_picker(value, part)
            .recipe(self.recipe)
            .with_typography(self.typography.clone())
    }
    pub fn scroll_time_picker<'a, Message>(&self, value: Time) -> TimePicker<'a, Message> {
        crate::scroll_time_picker(value).with_typography(self.typography.clone())
    }

    pub fn snackbar<Message>(&self, text: impl Into<String>) -> Snackbar<Message> {
        snackbar(text).with_typography(self.typography.clone())
    }
}
