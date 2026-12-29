//! Material app bars with application-owned scroll and collapse state. The application composes its actions and scroll state.
use crate::{Element, Recipe, Theme, TypeScale, tokens};
pub(crate) mod title;
use iced::{Length, widget};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AppBarVariant {
    #[default]
    Small,
    CenterAligned,
    Medium,
    Large,
}
/// See the [rendered examples](crate::guide::components::app_bar).
pub struct AppBar<'a, Message> {
    typography: crate::Typography,
    title: String,
    subtitle: Option<String>,
    centered: Option<bool>,
    recipe: Recipe,
    leading: Option<Element<'a, Message>>,
    actions: Vec<Element<'a, Message>>,
    scrolled: bool,
    scrolled_shadow: bool,
    variant: AppBarVariant,
    collapse: f32,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/app_bar-primary.md")))]
pub fn app_bar<'a, Message>(title: impl Into<String>) -> AppBar<'a, Message> {
    AppBar {
        typography: crate::Typography::default(),
        title: title.into(),
        subtitle: None,
        centered: None,
        recipe: Recipe::Baseline,
        leading: None,
        actions: Vec::new(),
        scrolled: false,
        scrolled_shadow: false,
        variant: AppBarVariant::Small,
        collapse: 0.0,
    }
}
impl<'a, Message> AppBar<'a, Message> {
    /// Use the flexible Medium and Large heights and type roles.
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    /// A second line below the title. Adding it uses the flexible layout.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    /// Center both lines, including as the bar collapses.
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = Some(centered);
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn variant(mut self, variant: AppBarVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Collapse progress: zero is expanded, one is the 64px small bar.
    /// Set this from the content's scroll offset; the app retains scroll ownership.
    pub fn collapse(mut self, progress: f32) -> Self {
        self.collapse = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }
    pub fn leading(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(content.into());
        self
    }
    pub fn action(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(content.into());
        self
    }
    /// Add a level-2 shadow when scrolled. By default only the fill changes.
    pub fn scrolled_shadow(mut self, enabled: bool) -> Self {
        self.scrolled_shadow = enabled;
        self
    }
    /// Set from your content's scroll offset to use the surface container fill.
    pub fn scrolled(mut self, scrolled: bool) -> Self {
        self.scrolled = scrolled;
        self
    }
}
impl<'a, Message: 'a> From<AppBar<'a, Message>> for Element<'a, Message> {
    fn from(bar: AppBar<'a, Message>) -> Self {
        let expanded = matches!(bar.variant, AppBarVariant::Medium | AppBarVariant::Large);
        let progress = if expanded { bar.collapse } else { 1.0 };
        let flexible = bar.recipe == Recipe::Expressive || bar.subtitle.is_some();
        let centered = bar
            .centered
            .unwrap_or(bar.variant == AppBarVariant::CenterAligned);
        let (expanded_height, title_role, subtitle_role) = match bar.variant {
            AppBarVariant::Medium => (
                if bar.subtitle.is_some() { 136. } else { 112. },
                TypeScale::HeadlineMedium,
                TypeScale::LabelLarge,
            ),
            AppBarVariant::Large if flexible => (
                if bar.subtitle.is_some() { 152. } else { 120. },
                TypeScale::DisplaySmall,
                TypeScale::TitleMedium,
            ),
            AppBarVariant::Large => (152., TypeScale::HeadlineLarge, TypeScale::TitleMedium),
            _ => (64., TypeScale::TitleLarge, TypeScale::LabelMedium),
        };
        let interpolate = |small: f32, large: f32| small + (large - small) * (1. - progress);
        let line = |text, collapsed, expanded| {
            let small = bar.typography.style(collapsed);
            let large = bar.typography.style(expanded);
            let h = interpolate(small.line_height, large.line_height);
            let title = title::Title::new(text, interpolate(small.size, large.size), h, centered)
                .font(if progress == 1. {
                    small.font
                } else {
                    large.font
                });
            (Element::new(title), h)
        };
        let (mut title, mut line_height) = line(bar.title, TypeScale::TitleLarge, title_role);
        if let Some(subtitle) = bar.subtitle {
            let (subtitle, h) = line(subtitle, TypeScale::LabelMedium, subtitle_role);
            line_height += h;
            title = widget::column![
                title,
                widget::container(subtitle).style(|theme: &Theme| widget::container::Style {
                    text_color: Some(theme.colors.on_surface_variant),
                    ..Default::default()
                })
            ]
            .into();
        }
        let height = if flexible {
            interpolate(tokens::size::APP_BAR, expanded_height)
                .max(line_height + interpolate(16., 76.))
        } else {
            interpolate(tokens::size::APP_BAR, expanded_height).max(line_height + 32.)
        };
        let title = widget::container(title)
            .width(Length::Fill)
            .clip(true)
            .into();
        let mut row = widget::Row::new()
            .spacing(if flexible { 8 } else { 12 })
            .width(Length::Fill)
            .align_y(iced::Alignment::Center);
        let title_index = usize::from(bar.leading.is_some());
        if let Some(leading) = bar.leading {
            row = row.push(leading);
        }
        row = row.push(widget::space().width(Length::Fill));
        if !bar.actions.is_empty() {
            row = row.push(
                widget::Row::with_children(bar.actions)
                    .spacing(if flexible { 0 } else { 4 })
                    .align_y(iced::Alignment::Center),
            );
        }
        let content: Element<'a, Message> = Element::new(BarContent {
            row: row.into(),
            title,
            title_index,
            centered,
            flexible,
            progress,
            height,
            line_height,
        });
        crate::elevation::elevated(
            widget::container(content)
                .height(height)
                .width(Length::Fill)
                .clip(true)
                .style(move |theme: &Theme| widget::container::Style {
                    background: Some(
                        if bar.scrolled {
                            theme.colors.surface_container
                        } else {
                            theme.colors.surface
                        }
                        .into(),
                    ),
                    text_color: Some(theme.colors.on_surface),

                    ..Default::default()
                }),
            if bar.scrolled && bar.scrolled_shadow {
                2.0
            } else {
                0.0
            },
            0.0,
        )
    }
}

use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree},
};
use iced::{Event, Point, Rectangle, Renderer, Size, Vector, mouse};
struct BarContent<'a, Message> {
    row: Element<'a, Message>,
    title: Element<'a, Message>,
    title_index: usize,
    centered: bool,
    flexible: bool,
    progress: f32,
    height: f32,
    line_height: f32,
}
impl<Message> Widget<Message, Theme, Renderer> for BarContent<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.row), Tree::new(&self.title)]
    }
    fn diff(&self, t: &mut Tree) {
        t.diff_children(&[&self.row, &self.title]);
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }
    fn layout(&mut self, t: &mut Tree, r: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = limits.resolve(
            Length::Fill,
            Length::Fixed(self.height),
            Size::new(320.0, self.height),
        );
        let inset = if self.flexible { 4. } else { 16. };
        let row_height = if self.flexible { 48. } else { 40. };
        let mut row = self.row.as_widget_mut().layout(
            &mut t.children[0],
            r,
            &layout::Limits::new(
                Size::ZERO,
                Size::new((size.width - inset * 2.).max(0.0), row_height),
            ),
        );
        row.move_to_mut((
            inset,
            if self.flexible {
                32. - row.size().height / 2.
            } else {
                12.
            },
        ));
        let space = row.children()[self.title_index].bounds();
        let y = if self.flexible {
            let room = self.height - self.line_height;
            room - (12. + (room / 2. - 12.) * self.progress)
        } else {
            18.0 + self.height - 64.0 - (self.line_height - 28.0)
        };
        let (x, width) = if self.flexible {
            // Use the full title width below the actions. As soon as the
            // lines can touch the row, keep both clear of its controls.
            let overlap = ((64. - y) / 8.).clamp(0., 1.);
            let margin = |edge: f32| 16. + (edge - 16.).max(0.) * overlap;
            let left = margin(inset + space.x);
            let right = margin(size.width - inset - space.x - space.width);
            let (left, right) = if self.centered {
                (left.max(right), left.max(right))
            } else {
                (left, right)
            };
            (left, (size.width - left - right).max(0.))
        } else if self.centered {
            let inset = (space.x + 16.0).max(size.width - (space.x + space.width + 16.0));
            (inset, (size.width - 2.0 * inset).max(0.0))
        } else {
            (
                16.0 + space.x * (self.progress * 3.0).min(1.0),
                ((size.width - 32.0) * (1.0 - (self.progress * 3.0).min(1.0))
                    + space.width * (self.progress * 3.0).min(1.0))
                .max(0.0),
            )
        };
        let title = self
            .title
            .as_widget_mut()
            .layout(
                &mut t.children[1],
                r,
                &layout::Limits::new(Size::ZERO, Size::new(width, self.line_height)),
            )
            .move_to(Point::new(x, y));
        layout::Node::with_children(size, vec![row, title])
    }
    fn operate(&mut self, t: &mut Tree, l: Layout<'_>, r: &Renderer, o: &mut dyn Operation) {
        self.row
            .as_widget_mut()
            .operate(&mut t.children[0], l.child(0), r, o);
        self.title
            .as_widget_mut()
            .operate(&mut t.children[1], l.child(1), r, o);
    }
    fn update(
        &mut self,
        t: &mut Tree,
        e: &Event,
        l: Layout<'_>,
        c: mouse::Cursor,
        r: &Renderer,
        cb: &mut dyn Clipboard,
        s: &mut Shell<'_, Message>,
        v: &Rectangle,
    ) {
        self.row
            .as_widget_mut()
            .update(&mut t.children[0], e, l.child(0), c, r, cb, s, v);
    }
    fn draw(
        &self,
        t: &Tree,
        r: &mut Renderer,
        th: &Theme,
        s: &renderer::Style,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
    ) {
        self.title
            .as_widget()
            .draw(&t.children[1], r, th, s, l.child(1), c, v);
        self.row
            .as_widget()
            .draw(&t.children[0], r, th, s, l.child(0), c, v);
    }
    fn mouse_interaction(
        &self,
        t: &Tree,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
        r: &Renderer,
    ) -> mouse::Interaction {
        self.row
            .as_widget()
            .mouse_interaction(&t.children[0], l.child(0), c, v, r)
    }
    fn overlay<'b>(
        &'b mut self,
        t: &'b mut Tree,
        l: Layout<'b>,
        r: &Renderer,
        v: &Rectangle,
        tr: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.row
            .as_widget_mut()
            .overlay(&mut t.children[0], l.child(0), r, v, tr)
    }
}
