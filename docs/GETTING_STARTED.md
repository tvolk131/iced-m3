# Getting started

This library targets released upstream iced 0.14.0 and Rust 1.88 or newer.
Use an ordinary iced application: your state owns values and callbacks produce
messages; the widgets retain focus, editing and animation state between views.

## Install and run

The quick start below works on the [published beta.6](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/)
and in this checkout. Pin the beta exactly to control upgrades. For
`Theme::widgets()`, `Recipe`, `TargetSize`, multiline fields or scroll pickers,
use the [source installation](#source-installation) below.

```toml
[dependencies]
iced-m3 = "=0.1.0-beta.6"
iced = { version = "=0.14.0", default-features = false, features = ["tiny-skia", "thread-pool"] }
```

Use `iced_m3::Element<'_, Message>` so iced infers the Material theme. `iced::Element<'_, Message>` without its theme parameter defaults to iced's own theme.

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

The complete application is also in `examples/minimal.rs` in the source checkout.
The Save button stays disabled until the name contains a non-space character.
The application owns the name and saved state. The controls schedule their
own animations.

## Rendering and development builds

The default renderer is iced's **wgpu GPU renderer**, with Tiny Skia as a fallback.
Software rendering can become slow around large shadows and layered surfaces on
high-resolution displays, even in release mode; GPU rendering is recommended for
the gallery. Development builds also optimize dependencies. When consuming this
crate, profiles belong to your application's root manifest; add this there for a
faster development preview:

```toml
[profile.dev.package."*"]
opt-level = 2
```

The `wgpu` feature is enabled by default. Cargo combines features across dependencies: `--no-default-features` cannot disable GPU rendering if another dependency enables `iced/wgpu`. This repository uses Rust edition 2024 and supports Rust 1.88 minimum (iced's minimum). CI checks the library and independent consumer on Rust 1.88 and tests on current stable Rust across macOS, Windows and Linux. Native macOS interaction was also checked; native Windows/Linux interaction remains unverified. Linux builds may require `libxkbcommon-dev` and `libwayland-dev`. See [desktop beta readiness](https://github.com/tvolk131/iced-m3/blob/master/docs/BETA_READINESS.md) for executed checks and platform boundaries.

For a software-only application, disable this dependency's default features in
your application's manifest as well:

```toml
[dependencies]
iced-m3 = { version = "=0.1.0-beta.6", default-features = false }
iced = { version = "=0.14.0", default-features = false, features = ["tiny-skia", "thread-pool"] }
```

## Source installation

To work on the library, clone
[the repository](https://github.com/tvolk131/iced-m3) and replace only the
`iced-m3` dependency above with a path to your checkout:

```toml
iced-m3 = { path = "../iced-m3" }
```

For a software-only build, add `default-features = false` to that path dependency.
The package is named `iced-m3` and Rust imports use `iced_m3`. A development
checkout can have the same manifest version as the last release. Use the
guides from the revision you build. See the
[beta.6 migration notes](https://github.com/tvolk131/iced-m3/blob/master/CHANGELOG.md#upgrading-from-beta6).

### Trying Expressive layouts from source

Build controls inside the view using the same theme you return to iced.
The following example gives the slider Expressive geometry while keeping
the button's compact appearance inside a 48px target. Put `Settings` in
your model and apply the messages in your update function.

```rust
use iced::widget;
use iced_m3::{Element, Recipe, TargetSize, Theme, focus};

#[derive(Default)]
struct Settings { volume: f32 }

#[derive(Clone)]
enum Message { Volume(f32), Mute }

impl Settings {
    fn view(&self, theme: &Theme) -> Element<'_, Message> {
        let controls = theme.widgets()
            .recipe(Recipe::Expressive)
            .target_size(TargetSize::Touch);
        focus::scope(widget::column![
            controls.slider(0.0..=1.0, self.volume)
                .labeled(true).on_change(Message::Volume),
            controls.button("Mute").on_press(Message::Mute),
        ].spacing(12))
    }

    fn update(&mut self, message: Message) {
        self.volume = match message {
            Message::Volume(value) => value,
            Message::Mute => 0.0,
        };
    }
}

let mut settings = Settings::default();
settings.update(Message::Volume(0.6));
settings.update(Message::Mute);
assert_eq!(settings.volume, 0.0);
let _view = settings.view(&Theme::light());
```

Change the drawing theme to `Theme::light().expressive()` for spring motion.
Choose `.recipe(Recipe::Baseline)` on the slider to keep the original track
and round thumb while using the factory's typography.

## Keyboard focus and retained overlays

Wrap the view in `focus::scope` for Tab/Shift+Tab traversal, focus rings and
Enter/Space activation. Navigation groups also handle arrow keys. This supports
keyboard operation; it does not provide a native screen-reader bridge.

Keep dialog, sheet and snackbar hosts mounted across view rebuilds. Use their
open/visible flags when you want exit animations; removing an element immediately
also removes its retained animation state. Keep durable form values in your app.
The cookbook includes complete overlay recipes.

## Disabled controls and keyboard interaction

Omitting a button's action disables it. `.disabled(true)` adds an
independent override and retains that callback, regardless of builder order.
`.disabled(false)` clears the override; it does not supply a missing callback.
For example, `button("Save").disabled(true).on_press(Message::Save)` stays disabled.
In the source checkout, use `.read_only(true)` on a field when people
should still be able to select and copy its value without editing it.

Wrap the application root with `focus::scope(...)` for Tab traversal. Toolbars
form one Tab stop and use unhandled arrows/Home/End to move between controls.
Focused fields and sliders consume their own editing keys first; Tab exits the
group. A secondary click inside a field preserves its caret and editing focus.
