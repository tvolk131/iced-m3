# Expressive actions and motion

Material 3 design guidance is the target. Official platform implementations supply
pinned numerical references where the guidance does not specify the algorithm.
The sections below describe the supported recipes, opt-ins and desktop
adaptations in this source revision. For [beta.6](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/),
`Theme::expressive()` is available. The separate `Recipe` setting came later.

## Theme defaults and component choices

```rust
use iced_m3::{Theme, MotionScheme, ButtonSize, ButtonShape, Element, button};

let theme = Theme::dark().expressive();
// The same action shapes with more restrained spatial springs:
let restrained = theme.clone().motion_scheme(MotionScheme::standard());
let action: Element<'_, ()> = button("Create")
    .size(ButtonSize::Medium)
    .shape(ButtonShape::Square)
    .on_press(())
    .into();
```

Return the theme from iced's application `.theme(...)` callback. There is no new
wrapper. `Theme::expressive()` selects Expressive springs and enables default
press/selection shape feedback for eligible action buttons. It preserves colors,
fonts, sizes, variants, duration settings and the reduced-motion preference.
It does not make every component larger or turn every progress bar into a wave.
`Theme::motion_scheme(...)` changes only the springs; both Standard and Expressive
use springs, with more spatial overshoot in Expressive.

- A button's `.expressive(true/false)` overrides the theme's shape-feedback default.
  `.shape(...)` also opts into shape feedback unless explicitly disabled.
- `.motion_scheme(...)` on a button overrides the shared spring scheme. Shape
  feedback and group deformation use Expressive springs when no scheme is set.
- Explicit dimensions and padding override recipe defaults. Arbitrary child
  widgets keep their own typography and artwork size.
- `.reduced_motion(true)` wins over shared and component motion choices. It stores
  a preference separately, so `.reduced_motion(false)` restores custom settings.
  Custom widgets should read `theme.effective_motion()`, not `theme.motion`.

Ordinary `Theme::light()` and `Theme::dark()` keep the existing duration-based
motion profile. Opt in with `.expressive()` or `.motion_scheme(...)`. Existing
`.expressive(true)` action compositions now use spring shape feedback.

## Slider layouts

Use `theme.widgets().recipe(Recipe::Expressive)` for the new slider default
within a view or set `.recipe(...)` on one slider. This choice is independent
of the spring scheme. A standard slider can use centered fill or an inset icon.
Both single and range sliders support five sizes, vertical tracks and one
active value indicator. The gallery's **Slider layouts** switch compares the
two layouts. See [sizes, input and layout](https://github.com/tvolk131/iced-m3/blob/master/docs/VALUES.md#expressive-sliders).

## Scroll fields and time pickers

Use `scroll_field(options, selected)` for short lists of distinct choices.
The application stores the selection and rebuilds with the value from
`.on_change(...)`. Omitting that callback, disabling the control or supplying
an empty list or missing selection makes it inert. Prefer short, unique
labels. Use `.format(...)` for display and direct entry, including zero padding.

| Size | Typical content | Minimum width |
| --- | --- | ---: |
| `Small` (default) | 1–2 digits | 100px |
| `Medium` | 3 digits | 144px |
| `Large` | 4 digits | 186px |

At the default type scale a 120px surface sits in a 144px interaction area.
Each partly visible neighbor has a 48px target. The field measures its labels
and can grow with the type scale. Use `.width(...)` and `.height(...)` to
constrain it or fill available space. Height includes the extended targets.
Keep enough room for three targets and the error line below. Label adjacent
fields with their units.

- Scroll the mouse wheel, drag vertically or tap a neighbor. Dragging previews
  the choices and publishes the nearest choice on release. Wheel fractions
  accumulate. At a finite endpoint, scrolling outward passes to the parent.
  Use `.looping(true)` to wrap in both directions.
- In `focus::scope`, Tab to the field. Up and Down move one step. Home and
  End select the endpoints. Type, tap the center or press Enter or Space to
  edit. Text prefixes complete to a matching label. Press Enter to accept a
  match. An invalid value stays editable. Escape or leaving the field
  discards an unfinished edit.
- Snapping follows the theme motion settings. Reduced motion lands directly
  on the selected row.

Use `scroll_time_picker(time)` for inline time selection. Hours and minutes
loop independently. Changing 59 to 00 keeps the same hour. In 12-hour mode
the period changes only through AM/PM. Tab reaches the period group once.
Arrow keys move focus inside it and Enter or Space activates the choice.
Use `.format24(true)` for a 00–23 hour wheel without a period group.

For a dial, choose `time_picker(time, part).recipe(Recipe::Expressive)`.
The 24-hour face has 00–11 outside and 12–23 inside. Right and Down move
clockwise, Left and Up counterclockwise. Releasing the hour hand or pressing
Enter on the hour dial requests the minute part through `.on_part(...)`.
The Expressive dial omits the default heading. Supply `.title(...)` to add
one. Choose `.horizontal(true)` when the host has at least 560px of width.

Supply a keyboard toggle and the draft callbacks for both pickers, as in the
[cookbook](https://github.com/tvolk131/iced-m3/blob/master/docs/COOKBOOK.md#scroll-fields-and-time-entry).
The app chooses the clock format, mode and dialog host. For transactional
editing, point `.on_change(...)` at a temporary time and supply
`.on_confirm(...)` and `.on_cancel(...)`. These actions add a frame to
inline pickers. The app decides when to dismiss the dialog and discard the
draft. Numeric entry validates both parts before OK, Apply or Enter can
submit. With no confirmation callback, a valid submission uses `.on_change`.

## Action recipes

`button(label).size(...)` coordinates the container, padding, label typography,
outline width and rounded-square/pressed corners. `Button::new(content)` accepts
custom passive content; it does not rewrite that content's font or artwork.
An ordinary filled button keeps 24px side padding. Explicit
`.size(ButtonSize::Small)` uses 16px at the same 40px height.

| Size | Height | Label role | Common-button icon | Icon-button icon |
| --- | ---: | --- | ---: | ---: |
| ExtraSmall | 32 | LabelLarge (14/20) | 20 | 20 |
| Small | 40 | LabelLarge (14/20) | 20 | 24 |
| Medium | 56 | TitleMedium (16/24) | 24 | 24 |
| Large | 96 | HeadlineSmall (24/32) | 32 | 32 |
| ExtraLarge | 136 | HeadlineLarge (32/40) | 40 | 40 |

Dimensions are logical pixels. `ButtonShape::Round` uses rounded ends;
`ButtonShape::Square` uses size-specific rounded corners. Selected toggle actions
use the opposite shape. Explicit radius/corner overrides retain their geometry.
The table gives visible sizes. Reserve extra space for small actions with
`.target_size(TargetSize::Touch)`. See the
[interaction target guide](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md#interaction-targets).

```rust
use iced::widget::svg;
use iced_m3::{ButtonSize, IconButtonWidth, icon, icon_button, Element};
let size = ButtonSize::Medium;
let action: Element<'_, ()> = icon_button(
    icon(svg::Handle::from_path("assets/add.svg"))
        .size(size.icon_button_icon_size()),
)
.size(size)
.icon_width(IconButtonWidth::Wide)
.on_press(())
.into();
```

Icon-only actions expose Narrow, Default (square) and Wide widths. Supply artwork
at `ButtonSize::icon_button_icon_size()`; neither the recipe nor its width setting
rescales arbitrary widgets. The component centers the widget's layout bounds,
which need not center a text glyph's visible ink. Prefer `icon(...)` with SVGs.

[Standard button groups](https://m3.material.io/components/button-groups/specs)
use 18px gaps for XS, 12px for Small (the default) and 8px for Medium through XL.
For mixed sizes the largest gap applies throughout. Groups fill their parent
with equal resting widths by default. Use `.width(Length::Shrink)` to fit the
group to its buttons, including any explicit button widths. A narrow parent
constrains those widths proportionally.

A standard group's pressed button requests 15% growth. Its immediate neighbors
compress while keeping their original content space. Padding limits the target
before applying the spring. Simultaneous presses share the available padding.
Release, cancellation and interruption retarget the same springs. Use
`.expanded_ratio(0.0)` to keep all widths fixed.

Connected groups use 2px gaps, 8px resting inner corners, 4px pressed inner
corners and rounded selected items. Presses and selection keep every button in
place. Explicit expansion takes precedence in either builder order. For example,
`.connected(true).expanded_ratio(0.15)` restores the earlier width animation.
Both modes retain child state and focus. Custom weights and automatic overflow
menus remain unsupported.

## Expressive actions

The original `split_button`, `fab_menu`, `extended_fab` and `toolbar`
constructors keep their default layouts. To opt in across a view, use the
corresponding methods on `theme.widgets().recipe(Recipe::Expressive)`.
The standalone builders below let you configure each action separately.
Wrap the page in `focus::scope` for keyboard traversal.

### Floating actions

[FABs](https://m3.material.io/components/floating-action-button/specs) and
[extended FABs](https://m3.material.io/components/extended-fab/specs) share
56, 80 and 96px sizes. Set `.recipe(Recipe::Expressive)` on the extended
button. `.extended(false)` collapses the label to the matching icon button.
See [size names, artwork and color roles](https://github.com/tvolk131/iced-m3/blob/master/docs/SHEETS.md#floating-actions).

Use `FabMenu::new(icon, open, toggle, items)` for
[two to six related actions](https://m3.material.io/components/fab-menu/guidelines).
Keep the menu mounted at the bottom end. The application owns placement,
the open flag and dismissal after a choice. The close button uses an accent
fill and stays 56px across launcher sizes. Items use the matching container
fill. In a short window the list scrolls in a clipped region above the close
button. Set `.max_height(...)` to bound the entire menu inside a scrollable.
Allow at least 120px to see one full item and the close button.

Opening from the keyboard keeps focus on Close. Tab visits enabled items from
top to bottom, then leaves the menu. Up and Down cycle within it. Enter and
Space activate the focused action. Escape requests closure while the menu
has focus. Closing from an item returns focus to the launcher. The desktop
menu is nonmodal and leaves any scrim or outside-click dismissal to the app.

### Split buttons

`SplitButton::new(label, action, items)` pairs a main action with a menu of
alternatives. The five [split button sizes](https://m3.material.io/components/split-button/specs)
use the button heights above, a 2px gap and menu widths of 48, 48, 56, 96 and
136px. The standalone builder reserves 48px targets by default. On the
factory set `.target_size(TargetSize::Touch)` for the same reservation.
The 4px menu gap starts at the visible edge, including with larger targets.
Keep labels short because a narrow layout reserves the trailing menu first.
Use `.leading(...)` for passive artwork and `.variant(...)` for both halves.

Each half has its own Tab stop, press state and disable flag. An empty menu
disables the trailing button. Opening rounds that button and turns the arrow
inward by 180° with Standard spatial motion. Reduced motion settles immediately.
Escape dismisses the popup and restores keyboard focus to the trigger.

### Toolbars

Use `toolbar(items).recipe(Recipe::Expressive)` for custom controls and
`action_toolbar(actions)` for automatic [toolbar overflow](https://m3.material.io/components/toolbars/guidelines).
Both support `.floating(true)`, `.vertical(true)` and `.vibrant(true)`.
The standard surface uses the surface-container role. Vibrant uses primary
container. Custom children retain their own colors. A docked bar fills the
available width. Place it along the bottom on a screen without bottom
navigation. Allow a 16px window margin for a horizontal floating bar or
24px for a vertical one. The application positions any adjacent FAB.

Give the adaptive toolbar a finite width or vertical height. Put high-priority
actions first. It fits 48px targets into a 64px bar, with 8px floating or
16px docked end insets. Floating gaps are 4px and docked gaps grow to 32px.
Trailing actions move into a labeled menu as space runs out. One remaining
slot holds the menu. Resizing can dismiss it and cancel a pending press.
The toolbar takes one Tab stop. Arrow keys, Home and End navigate actions
without stealing editing keys from custom controls.

These measurements use the December 2026 guidance and the
[AndroidX action tokens](https://github.com/androidx/androidx/tree/bbf94b294788974f0712fe76f3ba0860da8a07cd/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens).
The app controls any collapse on page scroll. Automatic RTL mirroring and
native accessibility roles remain open.

## Motion behavior and coverage

`MotionScheme` has Fast, Default and Slow roles for both spatial movement and
color/opacity effects. Their stiffness and damping fields are customizable through
`Spring::new`. The analytic unit-mass spring evaluates elapsed time independently
of frame rate. Retargeting preserves position and velocity. Preset effects are
critically damped; spatial springs may overshoot. Bounded layout/opacity consumers
clamp their output where negative size or invalid opacity would be inappropriate.

Dialog content and paper use sequential ranges of one reversible effects spring:
content is absent whenever the rounded panel is translucent. This preserves the
existing content-cover compositing approach without exposing its rectangular
mask during exit, and does not add a second spring's settling delay.

Switches use Fast spatial springs for thumb position and diameter, and Fast
effects for selection colors. Spatial movement retains its small overshoot beyond
the resting endpoints; only physical track containment limits extreme custom
springs. Pressing snaps the thumb into its enlarged shape; releasing or cancelling
springs it back, preserving velocity when a transition is retargeted. This follows
the [official Compose switch's motion treatment](https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Switch.kt).
The baseline duration-based theme retains its existing press/selection behavior,
and reduced motion settles immediately.

Shared schemes currently drive button state/shape feedback, selection movement,
slider press/label feedback, floating field labels, tab indicators, chip icon
replacement, rail/extended-label reveals, search expansion and overlay presence.
Existing ripple growth/release timing and continuous progress/loading cycles keep
their dedicated algorithms. Not every finite transition has been converted to a
spring, and adopting the scheme does not assert platform-identical motion for
every component. A nonzero legacy duration enables a spring; its exact duration
no longer sets that spring's settling time. A zero duration still disables it.

Run the focused comparison with:

```sh
cargo run --release --example expressive
```

The Standard/Expressive, reduced-motion and light/dark controls stay visible while
you scroll. Each demo owns its state, including separate selections for the spaced
and connected button groups.

- **Button groups:** hold a button, release early, then press its neighbor. Compare
  standard expansion and rebound with shape changes in the connected row.
- **Tabs:** jump between the first and last tabs and reverse before the moving
  indicator settles.
- **Navigation rail:** expand and collapse while it is moving. The neighboring
  content follows the animated width.
- **Extended FAB:** hide and restore its label. The reveal uses the shared spring,
  but bounds its visible size rather than overshooting the collapsed/expanded ends.
- **Switch and slider:** hold the switch to inspect thumb feedback; drag the slider
  to compare handle and value-bubble feedback. Slider values follow your pointer.
- **Dialog and action recipes:** compare reversible dialog presence and all five
  button/icon sizes, including a button with shape feedback explicitly disabled.

The effect is deliberately different across these demos: a tab indicator can
overshoot, while dialog opacity stays within its valid range. Ripples and looping
progress indicators still use their dedicated timing, so they are not included as
spring comparisons.

Theme-owned typography/shape schemes are available through the
[theming guide](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md).
Expressive opt-in preserves their overrides.
See [navigation and structured content](https://github.com/tvolk131/iced-m3/blob/master/docs/NAVIGATION.md) for adaptive bars,
rails, segmented lists, vertical menus and the limits of the current motion.
[Contained search](https://github.com/tvolk131/iced-m3/blob/master/docs/SEARCH.md#contained-search) also supports a global app bar.
The existing general accessibility, locale and renderer boundaries still apply.

## Reference profile

Checked September 27, 2026. Design guidance:
[Expressive motion theming](https://m3.material.io/blog/m3-expressive-motion-theming)
and [building with Expressive](https://m3.material.io/blog/building-with-m3-expressive).

Numerical reference: AndroidX Material 3, commit
[`8fd64ac21a546397597caa1527fd2e589ea2915e`](https://github.com/androidx/androidx/tree/8fd64ac21a546397597caa1527fd2e589ea2915e/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3).
Motion tokens are `v0_14_0`; common-button tokens are `v0_11_0`; connected small
group tokens are `14_1_0`. The pin also supplies icon-button tokens, label-role
mapping and group expansion/padding guidance. These are implementation/token
versions, not a version number for the living Material design website.

| Scheme / role | Fast stiffness, damping | Default | Slow |
| --- | --- | --- | --- |
| Standard spatial | 1400, 0.9 | 700, 0.9 | 300, 0.9 |
| Expressive spatial | 800, 0.6 | 380, 0.8 | 200, 0.8 |
| Both effects | 3800, 1.0 | 1600, 1.0 | 800, 1.0 |

The Rust spring solver and iced layout integration are independently implemented.
AndroidX sources are Copyright The Android Open Source Project, Apache-2.0.
