//! Controlled desktop navigation rail. Page content and routing belong to the app.
use crate::{Button, ButtonVariant, Element, Recipe, Theme, TypeScale, tokens};
mod flexible;
use iced::{Border, Color, Length, widget};
use std::rc::Rc;
pub struct NavigationItem<'a, Value, Message> {
    value: Value,
    label: String,
    icon: Element<'a, Message>,
    selected_icon: Option<Element<'a, Message>>,
    badge: Option<u32>,
    disabled: bool,
}
impl<'a, Value, Message> NavigationItem<'a, Value, Message> {
    pub fn new(
        value: Value,
        label: impl Into<String>,
        icon: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            value,
            label: label.into(),
            icon: icon.into(),
            selected_icon: None,
            badge: None,
            disabled: false,
        }
    }
    /// Use this passive icon when selected, in bars and all rail layouts.
    /// The icon supplied to [`Self::new`] is used when unselected and remains
    /// the fallback for selected items without an override. Both icons inherit
    /// the destination's foreground, including disabled opacity.
    pub fn selected_icon(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.selected_icon = Some(icon.into());
        self
    }
    pub fn badge(mut self, count: u32) -> Self {
        self.badge = Some(count);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// See the [rendered examples](crate::guide::components::navigation_rail).
pub struct NavigationRail<'a, Value, Message> {
    typography: crate::Typography,
    items: Vec<NavigationItem<'a, Value, Message>>,
    selected: Option<Value>,
    handler: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    header: Option<Element<'a, Message>>,
    footer: Option<Element<'a, Message>>,
    disabled: bool,
    expanded: bool,
    modal_surface: bool,
    recipe: Recipe,
    narrow: bool,
    centered: bool,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/navigation_rail-primary.md")))]
pub fn navigation_rail<'a, Value, Message>(
    items: impl IntoIterator<Item = NavigationItem<'a, Value, Message>>,
    selected: Option<Value>,
) -> NavigationRail<'a, Value, Message> {
    NavigationRail {
        typography: crate::Typography::default(),
        items: items.into_iter().collect(),
        selected,
        handler: None,
        header: None,
        footer: None,
        disabled: false,
        expanded: false,
        modal_surface: false,
        recipe: Recipe::Baseline,
        narrow: false,
        centered: false,
    }
}
impl<'a, Value, Message> NavigationRail<'a, Value, Message> {
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    /// Use the 80px collapsed width in the Expressive recipe.
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }
    /// Center destinations between the header and footer while they fit.
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    /// Expanded 280px rail with horizontal destinations.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(Value) -> Message + 'a) -> Self {
        self.handler = Some(Rc::new(handler));
        self
    }
    pub fn header(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.header = Some(content.into());
        self
    }
    pub fn footer(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.footer = Some(content.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// Navigation treatment for the available logical width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationLayout {
    Bar,
    Rail,
    ExpandedRail,
}
impl NavigationLayout {
    /// With the Expressive recipe, keep the bar through medium window
    /// widths. Its items become horizontal at 600px. Use a rail from 840px.
    pub fn for_recipe(width: f32, recipe: Recipe) -> Self {
        if recipe == Recipe::Expressive && width < 840. {
            Self::Bar
        } else {
            Self::for_width(width)
        }
    }
    pub fn for_width(width: f32) -> Self {
        if width < 600.0 {
            Self::Bar
        } else if width < 1200.0 {
            Self::Rail
        } else {
            Self::ExpandedRail
        }
    }
    pub fn rail_width(self) -> f32 {
        self.rail_width_for(Recipe::Baseline)
    }
    /// Default width before an explicit narrow-rail override.
    pub fn rail_width_for(self, recipe: Recipe) -> f32 {
        match self {
            Self::Bar => 0.0,
            Self::Rail if recipe == Recipe::Expressive => 96.,
            Self::Rail => tokens::size::NAV_RAIL,
            Self::ExpandedRail => 280.0,
        }
    }
}
/// Rebuild a navigation composition when its available size changes.
/// See the [component showcase](crate::guide::components::navigation_bar) for rendered family examples.
pub fn adaptive_navigation<'a, Message: 'a>(
    view: impl Fn(NavigationLayout) -> Element<'a, Message> + 'a,
) -> Element<'a, Message> {
    widget::responsive(move |size| view(NavigationLayout::for_width(size.width))).into()
}
/// Bottom navigation for three to five top-level destinations.
/// See the [rendered examples](crate::guide::components::navigation_bar).
pub struct NavigationBar<'a, Value, Message> {
    recipe: Recipe,
    horizontal: Option<bool>,
    typography: crate::Typography,
    items: Vec<NavigationItem<'a, Value, Message>>,
    selected: Option<Value>,
    handler: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    disabled: bool,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/navigation_bar-primary.md")))]
pub fn navigation_bar<'a, Value, Message>(
    items: impl IntoIterator<Item = NavigationItem<'a, Value, Message>>,
    selected: Option<Value>,
) -> NavigationBar<'a, Value, Message> {
    NavigationBar {
        recipe: Recipe::Baseline,
        horizontal: None,
        typography: crate::Typography::default(),
        items: items.into_iter().collect(),
        selected,
        handler: None,
        disabled: false,
    }
}
impl<'a, Value, Message> NavigationBar<'a, Value, Message> {
    /// The flexible 64px bar adapts to its own available width.
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    /// Override automatic item orientation on the Expressive bar.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = Some(horizontal);
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(Value) -> Message + 'a) -> Self {
        self.handler = Some(Rc::new(handler));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
// Anchor to the artwork, independently of the size of the selected pill.
fn badged_icon<'a, Message: 'a>(
    artwork: Element<'a, Message>,
    badge: Option<u32>,
    typography: &crate::Typography,
) -> Element<'a, Message> {
    let icon = widget::container(artwork).center_x(24).center_y(24);
    if badge.is_some() {
        crate::variants::badged_with_typography(icon, badge, typography)
    } else {
        icon.into()
    }
}

// Expanded rails place counts next to the label, where even 99+ has
// room without obscuring the destination icon.
fn expanded_label<'a, Message: 'a>(
    label: String,
    badge: Option<u32>,
    typography: &crate::Typography,
) -> Element<'a, Message> {
    let label = typography.text(label, TypeScale::LabelLarge);
    if let Some(count) = badge {
        widget::row![
            label,
            crate::components::badge_with_typography(count, typography)
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        label.into()
    }
}

fn destination<'a, Value: 'a, Message: Clone + 'a>(
    item: NavigationItem<'a, Value, Message>,
    selected: bool,
    handler: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    layout: NavigationLayout,
    typography: &crate::Typography,
) -> Element<'a, Message> {
    let expanded = layout == NavigationLayout::ExpandedRail;
    let handler = handler.filter(|_| !item.disabled);
    let enabled = handler.is_some();
    let artwork = if selected {
        item.selected_icon.unwrap_or(item.icon)
    } else {
        item.icon
    };
    let artwork = badged_icon(artwork, item.badge.filter(|_| !expanded), typography);
    let icon = widget::container(artwork)
        .center_x(if expanded {
            24.0
        } else if layout == NavigationLayout::Bar {
            64.0
        } else {
            tokens::size::NAV_INDICATOR_WIDTH
        })
        .center_y(if expanded {
            24.0
        } else {
            tokens::size::NAV_INDICATOR_HEIGHT
        })
        .style(move |theme: &Theme| widget::container::Style {
            background: Some(
                if selected && !expanded {
                    theme.colors.secondary_container
                } else {
                    Color::TRANSPARENT
                }
                .into(),
            ),
            text_color: Some(if !enabled {
                crate::theme::alpha(theme.colors.on_surface, 0.38)
            } else if selected {
                theme.colors.on_secondary_container
            } else {
                theme.colors.on_surface_variant
            }),
            border: Border {
                radius: tokens::shape::FULL.into(),
                ..Default::default()
            },
            ..Default::default()
        });
    let body: Element<'a, Message> = if expanded {
        widget::row![
            icon,
            widget::container(expanded_label(item.label, item.badge, typography))
                .width(Length::Fill)
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        widget::column![
            icon,
            typography
                .text(item.label, TypeScale::LabelMedium)
                .align_x(iced::alignment::Horizontal::Center)
                .width(Length::Fill)
        ]
        .spacing(4)
        .align_x(iced::Alignment::Center)
        .into()
    };
    let button = Button::new(body)
        .width(Length::Fill)
        .variant(ButtonVariant::Text)
        .padding(if expanded {
            iced::Padding::from([16, 16])
        } else {
            iced::Padding::from([8, 4])
        })
        .radius(tokens::shape::FULL)
        .palette(move |theme| {
            (
                Color::TRANSPARENT,
                if selected {
                    theme.colors.on_surface
                } else {
                    theme.colors.on_surface_variant
                },
            )
        })
        .on_select(item.value, handler);
    if expanded {
        button.segment_style(selected, 28.0.into()).into()
    } else {
        button
            .feedback_bounds(|l| l.child(0).child(0).bounds())
            .into()
    }
}
impl<'a, Value: PartialEq + 'a, Message: Clone + 'a> From<NavigationBar<'a, Value, Message>>
    for Element<'a, Message>
{
    fn from(bar: NavigationBar<'a, Value, Message>) -> Self {
        let active = bar
            .items
            .iter()
            .filter(|i| !i.disabled)
            .position(|i| Some(&i.value) == bar.selected.as_ref())
            .unwrap_or(0);
        let mut row = widget::Row::new()
            .width(Length::Fill)
            .align_y(iced::Alignment::Center);
        let handler = bar.handler.filter(|_| !bar.disabled);
        let count = bar.items.len();
        for item in bar.items {
            let selected = Some(&item.value) == bar.selected.as_ref();
            if bar.recipe == Recipe::Expressive {
                row = row.push(flexible::destination(
                    item,
                    selected,
                    handler.clone(),
                    flexible::Arrangement::Bar {
                        horizontal: bar.horizontal,
                        count,
                    },
                    &bar.typography,
                ));
                continue;
            }
            row = row.push(destination(
                item,
                selected,
                handler.clone(),
                NavigationLayout::Bar,
                &bar.typography,
            ));
        }
        if bar.recipe == Recipe::Expressive {
            let width = if bar.horizontal == Some(false) {
                f32::INFINITY
            } else {
                (count as f32 * 144.).max(600.)
            };
            return crate::focus::group_with_active(
                widget::container(widget::container(row).max_width(width))
                    .center_x(Length::Fill)
                    .style(|theme: &Theme| widget::container::Style {
                        background: Some(theme.colors.surface_container.into()),
                        ..Default::default()
                    }),
                active,
            );
        }
        crate::focus::group_with_active(
            widget::container(row)
                .padding([4, 8])
                .center_y(
                    (tokens::size::NAV_INDICATOR_HEIGHT
                        + bar.typography.style(TypeScale::LabelMedium).line_height
                        + 28.0)
                        .max(80.0),
                )
                .width(Length::Fill)
                .style(|theme: &Theme| widget::container::Style {
                    background: Some(theme.colors.surface_container.into()),
                    ..Default::default()
                }),
            active,
        )
    }
}
impl<'a, Value: PartialEq + 'a, Message: Clone + 'a> From<NavigationRail<'a, Value, Message>>
    for Element<'a, Message>
{
    fn from(rail: NavigationRail<'a, Value, Message>) -> Self {
        let layout = if rail.expanded {
            NavigationLayout::ExpandedRail
        } else {
            NavigationLayout::Rail
        };
        let expressive = rail.recipe == Recipe::Expressive;
        let width = if rail.narrow {
            layout.rail_width()
        } else {
            layout.rail_width_for(rail.recipe)
        };
        let active = rail
            .items
            .iter()
            .filter(|i| !i.disabled)
            .position(|i| Some(&i.value) == rail.selected.as_ref())
            .unwrap_or(0);
        let mut column = widget::Column::new()
            .spacing(if rail.expanded || expressive { 4 } else { 8 })
            .align_x(iced::Alignment::Center)
            .width(Length::Fill);
        let handler = rail.handler.filter(|_| !rail.disabled);
        for item in rail.items {
            let selected = Some(&item.value) == rail.selected.as_ref();
            if expressive {
                column = column.push(flexible::destination(
                    item,
                    selected,
                    handler.clone(),
                    flexible::Arrangement::Rail {
                        expanded: rail.expanded,
                    },
                    &rail.typography,
                ));
                continue;
            }
            column = column.push(destination(
                item,
                selected,
                handler.clone(),
                layout,
                &rail.typography,
            ));
        }
        let scroll = widget::scrollable(column).width(Length::Fill);
        let destinations = if rail.centered {
            crate::focus::group_with_active(
                widget::container(scroll).center_y(Length::Fill),
                active,
            )
        } else {
            crate::focus::group_with_active(scroll.height(Length::Fill), active)
        };
        let mut body = widget::Column::new();
        if let Some(header) = rail.header {
            body = body
                .push(widget::container(header).center_x(Length::Fill))
                .push(widget::space().height(if expressive { 24 } else { 16 }));
        }
        let mut body = body.push(destinations).width(Length::Fill).spacing(8);
        if let Some(footer) = rail.footer {
            body = body.push(widget::container(footer).center_x(Length::Fill));
        }
        crate::rail_motion::animated_width(
            widget::container(body)
                .padding(if expressive {
                    iced::Padding::ZERO.top(44).bottom(12)
                } else if rail.expanded {
                    iced::Padding::from([12, 20])
                } else {
                    iced::Padding::from([12, 0])
                })
                .width(width)
                .height(Length::Fill)
                .style(move |theme: &Theme| widget::container::Style {
                    background: (!rail.modal_surface).then_some(
                        if rail.expanded && !expressive {
                            theme.colors.surface_container
                        } else {
                            theme.colors.surface
                        }
                        .into(),
                    ),
                    ..Default::default()
                }),
            width,
        )
    }
}

/// An expanded rail presented over the leading edge with a scrim. Visibility and
/// selection remain app-owned; keep this host mounted through its exit animation.
/// A destination action does not implicitly close it: update `open` in your app.
/// See the [component showcase](crate::guide::components::navigation_rail) for rendered family examples.
pub fn modal_navigation_rail<'a, Value: PartialEq + 'a, Message: Clone + 'a>(
    background: impl Into<Element<'a, Message>>,
    mut rail: NavigationRail<'a, Value, Message>,
    open: bool,
    on_dismiss: Message,
) -> Element<'a, Message> {
    rail.expanded = true;
    rail.modal_surface = true;
    crate::sheet::host(
        background,
        crate::sheet::navigation_panel(rail)
            .open(open)
            .on_dismiss(on_dismiss),
    )
}
