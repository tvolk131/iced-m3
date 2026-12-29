# iced-m3

Material 3 components for desktop applications built with **upstream iced 0.14**.
Compose typed controls with ordinary iced layouts, semantic light/dark themes,
bundled Roboto, keyboard navigation, and animated interaction feedback.

**Desktop beta · Rust 1.88+**. The quick start works with the
[published beta.6 API](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/).
The rest of this page describes the source checkout, which includes
[unreleased changes](https://github.com/tvolk131/iced-m3/blob/master/CHANGELOG.md#upgrading-from-beta6).

![Northstar Studio sample application with tabs, cards, and wavy progress](https://raw.githubusercontent.com/tvolk131/iced-m3/master/docs/desktop-beta.png)

*Northstar Studio combines Material controls with native iced widgets.*

## Quick start

Pin the published version in your application's manifest.

```toml
[dependencies]
iced-m3 = "=0.1.0-beta.6"
iced = { version = "=0.14.0", default-features = false, features = ["tiny-skia", "thread-pool"] }
```

For a local checkout, see [source installation](https://github.com/tvolk131/iced-m3/blob/master/docs/GETTING_STARTED.md#source-installation).

```rust,no_run
use iced::widget::{column, container};
use iced_m3::{button, fonts, text_field, Element, Theme};

#[derive(Default)]
struct App { name: String, saved: bool }

#[derive(Debug, Clone)]
enum Message { Name(String), Save }

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => { self.name = name; self.saved = false; }
            Message::Save => self.saved = true,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        iced_m3::focus::scope(container(column![
            text_field("Your name", &self.name).on_input(Message::Name),
            button(if self.saved { "Saved" } else { "Save" })
                .on_press(Message::Save).disabled(self.name.trim().is_empty()),
         ].spacing(24)).padding(32))
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| Theme::light())
        .title("Material example")
        .run()
}
```

This complete example is also in [examples/minimal.rs](https://github.com/tvolk131/iced-m3/blob/master/examples/minimal.rs).
Your app owns values and messages. Widgets handle their own animation scheduling.
The Save button retains its callback while disabled.

## Components in the source checkout

| Area | Includes |
| --- | --- |
| Actions | Buttons, groups, split buttons, toolbars, icon buttons, FABs and FAB menus, chips, segmented buttons |
| Input | Text fields, multiline editors, checkboxes, switches, radios, selects, sliders, scroll fields, date/time pickers |
| Navigation | App bars, tabs, navigation bars/rails, search, menus |
| Content and feedback | Cards, lists, carousels, dialogs, sheets, snackbars, tooltips, badges, progress and loading indicators |
| Foundations | Typography, surfaces, dividers, accent colors, elevation, reduced motion |

The [Material 3 and Expressive comparison](https://github.com/tvolk131/iced-m3/blob/master/docs/COMPONENTS.md)
lists supported variants and remaining gaps. The [cookbook](https://github.com/tvolk131/iced-m3/blob/master/docs/COOKBOOK.md)
shows how to combine controls.

## Integrating with iced

Use `iced_m3::Element` and return a `Theme` from your application's theme
callback. Set `fonts::REGULAR` as the default font to match native iced text.
Wrap the view in `focus::scope` for keyboard traversal and activation.

**Available in beta.6** — `Theme::expressive()` selects spring motion and
shape feedback on eligible actions. Reduced motion takes precedence.

**New since beta.6** — use `theme.widgets().recipe(Recipe::Expressive)` for
updated component layouts. The factory captures `theme.typography` before
layout. Recreate it when the theme changes. Rounded corners resolve from
`theme.shapes` at draw time. See the [theming guide](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md)
for per-control overrides and independent target sizing.

The default `wgpu` feature enables GPU rendering with a software fallback.
See [getting started](https://github.com/tvolk131/iced-m3/blob/master/docs/GETTING_STARTED.md) for software-only configuration
and faster development builds. Native and third-party iced widgets can share the
view; the [theming guide](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md) explains the supported catalogs and
`Theme::iced()` adapter.

Enable `features = ["material-symbols"]` for the complete pinned, typed catalog of official
Google SVG icons, bundled in an optional companion crate for offline use. It reuses the theme-aware `Icon`
renderer; navigation items can use `.selected_icon(...)` for filled selection
artwork. See the [icon defaults and navigation example](https://github.com/tvolk131/iced-m3/blob/master/docs/ICONS.md).

## Try it and learn more

From the source checkout:

```sh
cargo run --locked --example gallery
```

- [Getting started](https://github.com/tvolk131/iced-m3/blob/master/docs/GETTING_STARTED.md) — application setup and rendering.
- [Cookbook](https://github.com/tvolk131/iced-m3/blob/master/docs/COOKBOOK.md) — controls, overlays, navigation and feedback.
- [Theming](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md) — colors, typography and native widget integration.
- [Gallery guide](https://github.com/tvolk131/iced-m3/blob/master/docs/GALLERY.md) — walkthrough and independent sample app.
- [Documentation index](https://github.com/tvolk131/iced-m3/blob/master/docs/README.md) — API docs, development and reference guides.

Run `cargo doc --open --no-deps` for the API reference and embedded consumer guides.

For contributors: [development](https://github.com/tvolk131/iced-m3/blob/master/docs/CONTRIBUTING.md) · [release procedure](https://github.com/tvolk131/iced-m3/blob/master/docs/RELEASING.md).

## Support and license

Desktop keyboard and pointer interaction are the focus. CI builds and tests on
macOS, Windows and Linux; native interaction has been checked on macOS. Native
screen-reader integration, full localization/RTL and some Material variants remain
unfinished. See [support and limitations](https://github.com/tvolk131/iced-m3/blob/master/docs/LIMITATIONS.md) before adopting.

Rust code is [MIT licensed](https://github.com/tvolk131/iced-m3/blob/master/LICENSE). Bundled fonts, loading assets and optional icons have their
own licenses; [NOTICE](https://github.com/tvolk131/iced-m3/blob/master/NOTICE) identifies them and the notices to retain.
