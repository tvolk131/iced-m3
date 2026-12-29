# Release notes

## Unreleased

- Cancel a held menu, select or toolbar action if its target changes. Use
  `.key(...)` on menu items and toolbar actions or `.option_key(...)` on a
  select for stable identity when labels repeat or change meaning.
  Re-enabling a menu item now retains its action.
- Select and suggestion popups keep only nearby rows mounted. Keyboard jumps
  and type-ahead still reach the entire list. Outside taps dismiss menus.
- Carousel items lose keyboard focus and held presses when they leave view.
  Hero drags move one item at a time. Reduced motion keeps item sizes fixed.
- Radio group arrows now select as they move. Shift+Tab enters an unselected
  group at the last enabled radio. Checkboxes, switches and radios respond
  to touch, including switch drags.
- Stop fully clipped selection controls from requesting animation frames.
  Loading and progress indicators resume when a view rebuild restores motion.
  The theme widget factory also offers motion-aware indicator constructors.
- Anchor count badges to icons without wrapping or resizing the target.
  Expanded navigation rails show counts next to labels. Add `badge_text` and
  `badged_text` for short status labels. Slider value bubbles distinguish
  fine steps and off-grid endpoints.

- Build menu rows when the popup opens. Selects release their rows and
  type-ahead labels after the exit animation. Preserve scrolling and focus
  across open-view rebuilds and keep text behind a fading menu from showing
  through its labels. See the [rendering measurements](docs/PERFORMANCE.md).
- Add `scroll_field` for finite and looping choices with wheel, drag, touch,
  keyboard and direct text entry. Add `scroll_time_picker` and opt-in
  Expressive dial and numeric layouts. Existing time picker callbacks work
  with all three views. The clock face now handles touch as well as mouse input.

- Add opt-in Expressive navigation with a flexible 64px bar, horizontal
  destinations, 96px rails and a recipe-aware adaptive layout. Flexible app
  bars support subtitles and centered titles during collapse.
- Add contained search and `search_app_bar` with independent actions. Add
  `segmented_list` and grouped vertical menus with standard and vibrant
  palettes. Use `.multi_select(true)` to keep menus open across choices.
- Add `FabSize::Medium` for 80px FABs. Expressive extended actions support
  56, 80 and 96px heights. Use `.accent(true)` for solid accent fills.
- Add `SplitButton` with separately enabled actions and a rotating menu arrow,
  `FabMenu` with a pinned close button and scrolling actions, and
  `action_toolbar` with automatic overflow. The original constructors keep
  their default layouts.
- Add opt-in Expressive fields, selects and selectable chips. Expressive
  fields keep their label inside the outline. Populated editable fields
  offer a clear action unless a trailing slot or error takes its place.
- Add selectable read-only values, editable suggestions and Unicode character
  counters. Use `text_area` with iced's `text_editor::Content` for growing
  or fixed-height multiline editing. Select triggers now handle touch.
- Add independent filter chip menu actions with `.on_dropdown(...)`.
  Delete and Backspace remove focused Expressive input chips with an
  `.on_remove(...)` handler.
- Add opt-in Expressive single and range sliders with five sizes, vertical
  tracks, and one active value indicator. Single sliders also support centered
  fill and inset icons. Set `Recipe::Expressive` on the builder or widget
  factory. The baseline layout and theme motion defaults stay unchanged.
- Sliders handle touch and Space with arrow keys. Dragging overlapping handles
  apart leaves keyboard focus on the moved handle. Snapping includes the nearest
  endpoint of a short last interval. Adjusting a wide range preserves the other
  value's precision. Unlabeled sliders skip text construction and layout.
- Add opt-in `TargetSize::Pointer` (44px) and `TargetSize::Touch` (48px)
  for buttons, icon buttons, chips and FABs. Compact layouts remain the default.
  Removable chips cancel a pending press if the primary action disappears.
- Resize bottom sheets by dragging, tapping or pressing Enter or Space on the
  handle. Resizable modal sheets focus the handle when opened. Use
  `.detached(true)` for an inset desktop layout.
- Connected groups now change shape in place. Use `.expanded_ratio(0.15)`
  to restore press expansion. Standard spacing follows button size, and
  `.width(Length::Shrink)` fits a group to individual button widths.
- Scrolled app bars change fill. Use `.scrolled_shadow(true)` for the previous
  shadow. Lists count wrapped lines and top-align tall rows.
- Enabled sliders mark exposed inactive endpoints. Focus and press layers
  use 10% opacity, with the baseline 8% outlined icon focus exception.

- Arrow keys now visit each slider stop in both directions, including a short
  last interval. Clicking to either side of overlapping range handles opens
  the range in that direction. Value labels keep their tips at large text sizes.
- Preserve themed button height when choosing a variant, including an explicit
  default variant.
- Defer message creation for dates, tabs, navigation, segmented buttons and
  search clearing until activation. Multiple-selection segments copy the
  selection only when it changes.
- Actionable snackbars now persist by default. With `.on_dismiss(...)` they
  include a close button. Use `.duration(Duration::from_secs(4))` to opt back
  into a four-second timeout. Keyboard focus on the action pauses the countdown
  in the active window.
- Basic dialogs now focus their first enabled control on opening. Use
  `.initial_focus(index)` to choose a different control.
- Add theme-owned typography and rounded shape schemes without changing the
  existing baseline recipes. `Theme::widgets()` explicitly applies an owned
  typography snapshot to built-in labels/editors, including composed picker and
  submenu content; ordinary free constructors keep their existing typography.
- Expose independently customizable baseline/emphasized type roles, font-family
  and text-metric scaling helpers, and the complete rounded Material corner-size
  scale. Explicit native text and button radius overrides remain available.
- Resolve built-in surface, elevation and interaction corners consistently from
  the drawing theme. Retain native editor state and remeasure app-bar titles
  when their font changes. Add an interactive `theming` example and contracts
  for defaults, propagation, layout, retained state and shape/shadow agreement.

### Upgrading from beta.6

These changes are in the source checkout. The [published beta.6 API](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/)
remains available with `iced-m3 = "=0.1.0-beta.6"`.

- **Breaking change** — add a `FabSize::Medium` arm to exhaustive matches.
  Use `size.icon_size()` to size artwork automatically. The existing
  `Small`, `Regular` and `Large` sizes keep their dimensions.
- **Interaction** — check the first enabled control in each basic dialog
  and set `.initial_focus(index)` if needed. For an actionable snackbar,
  supply `.on_dismiss(...)` for a close button or set a timeout explicitly
  with `.duration(Duration::from_secs(4))`. Keep message factories free of
  setup work. The callbacks listed above now run on activation.
- **Appearance** — use `.expanded_ratio(0.15)` on connected button groups
  and `.scrolled_shadow(true)` on app bars to retain the previous effects.
  [Component recipes, interaction targets and theme typography](docs/THEMING.md)
  are opt-in. `Theme::expressive()` still controls motion and action shapes.
- **Dependencies** — beta.6 pins iced to `=0.14.0`. The source checkout
  accepts compatible 0.14.x versions. Rust 1.88 remains the minimum.
  The optional Material Symbols companion still uses an exact version match.

See the [component comparison](docs/COMPONENTS.md) for coverage and the
[getting started guide](docs/GETTING_STARTED.md#source-installation) to try
the new layouts before release.

## 0.1.0-beta.6 — 2026-10-28

This beta adds an optional offline Material Symbols catalog and separate selected
navigation icons. It also fixes window-activity handling and interaction
cancellation across retained dialogs. The iced 0.14 dependency and Rust 1.88
minimum are unchanged.

- Snackbar dismissal timers now continue while the application window is
  unfocused. Use `.pause_on_window_blur(true)` to retain the previous behavior.
  Hovering in the active window and modal coverage still pause the countdown;
  changing the blur policy preserves the remaining duration.
- Cancel held pointer and keyboard actions when dialogs close/reopen or briefly
  cover another control between events, including retained dialog stacks.
  Resume child interaction timers on reopening so tooltips remain available,
  while respecting real window inactivity and restoring covered keyboard focus.
- Keep side- and bottom-sheet transitions advancing when the window loses
  keyboard focus; input suspension remains separate from animation timing.
- Add rendered interruption contracts for floating labels, selection controls,
  dialogs, sheets and FAB reveals, including reversal, retained rebuilds,
  mid-transition reduced motion, exact endpoints and idle redraw scheduling.
- Add the optional `material-symbols` feature and `iced-m3-material-symbols`
  companion crate: all 4,157 typed official icon names in Outlined and Rounded,
  both fills and optical sizes 20/24/40/48, embedded for offline
  use through the theme-aware `Icon` renderer. Store lossless official SVGs in
  independently compressed chunks of at most 64 KiB uncompressed, with bounded
  decoding and cached handles. Document fixed weight 400 and grade 0, default
  optical size 24, licensing, and a small
  navigation rail example.
- Add `NavigationItem::selected_icon` for separate selected artwork in navigation
  bars and collapsed, expanded and modal rails. Existing items retain their icon
  in both states unless an override is supplied.

## 0.1.0-beta.5 — 2026-10-09

This beta reduces shadow and ripple rendering costs and makes determinate wavy
progress travel by default. Use `.wave_speed(0.)` to retain stationary waves.
Public method signatures, iced 0.14 and the Rust 1.88 minimum are unchanged.

- Fix expensive hover elevation on large cards and buttons by crossfading cached
  endpoint shadows and tiling small corner/edge templates. Wide, shallow surfaces
  also avoid full-width blur work. Public APIs and animation timing are unchanged.
- Add hover raster-reuse, modal-cover, reversal, and shadow-fidelity regressions,
  plus an opt-in release benchmark for both rendering backends.
- Avoid full-surface SVG clipping masks during press ripple expansion and reuse
  the same raster during fading. Extend tiled shadows to custom fractional
  elevation and sheets while preserving their blur geometry.
- Animate determinate wavy progress by default at one wavelength per second,
  including when the measured value is unchanged. `.wave_speed(0.)` retains a
  stationary pattern. Pausing, clipping, reduced motion and completion stop
  continuous work; changing speed preserves the current wave phase.

## 0.1.0-beta.4 — 2026-09-29

This beta corrects toggle selection colors, keyboard tooltip behavior and callback
timing. There are no public signature changes; iced 0.14 and the Rust 1.88 minimum
are unchanged. Code that relied on select/time-picker callbacks running while
building a view should move that work into application initialization or updates.

- Plain tooltips now reveal on focus as well as hover, with independent dismissal
  state. Rich tooltips allow Tab to continue to the next page control and
  Shift+Tab to return to their trigger; menus retain contained traversal.
- Select and time-picker callbacks now construct messages at activation rather
  than during view construction. Numeric time submission prefers `on_confirm`,
  falling back to `on_change`, and invalid drafts cannot submit. Dial part and
  period changes follow the same deferred callback contract.
- Add a focused `desktop_contracts` native example for keyboard hints, callbacks,
  toggle selection, themes, reduced motion, dialogs and continuous progress.
- Correct common toggle-button selected/unselected palettes by variant. Tonal
  selection now changes color, Filled toggles have a neutral unselected state,
  and enabled selected Outlined toggles lose their outline. Ordinary action,
  icon-button, chip, segmented-button, custom-palette and disabled recipes remain
  separate. Text toggles retain their documented library-specific treatment.
- Add independent rendered selection-role checks and pointer/keyboard selection
  round trips, including related controls and a theme with distinct role colors.
  Document review expectations and show action/toggle state comparisons in the
  generated button examples.

## 0.1.0-beta.3 — 2026-09-28

This beta adds opt-in Expressive spring motion and action recipes, fixes desktop
input contracts, and ships executable illustrated component documentation.
Expressive coverage remains partial; the iced 0.14 dependency and Rust 1.88
minimum are unchanged.

### Compatibility

`tokens::Motion` gains an optional spring scheme and no longer implements `Eq`.
Code constructing it with struct literals must supply the new field or use
`..Default::default()`. Custom animation code should use
`Theme::effective_motion()` to honor reduced motion; `.reduced_motion(false)`
now restores customized timings. See [Expressive support](docs/EXPRESSIVE.md)
for the opt-in behavior and remaining scope.

### Executable component documentation

- Added 40 component showcase pages with code compiled from the same registry
  used to render their previews. Motion examples use lossless APNGs, with static
  reduced-motion fallbacks, light/dark variants and selected motion comparisons.
- Added an unpublished Rust `xtask` for generation, freshness/orphan validation,
  extracted-package checks and release preparation. Media is generated during
  release preparation and embedded in the archive; it is not committed to Git.
- Retired the preliminary APNG size-spike runner while retaining its findings
  and the production encoder's pixel/timing round-trip tests.

### Motion and desktop interaction

- Fixed switch spring motion losing visible overshoot. Thumb position and size
  now retain their spatial spring response, while colors use bounded effects
  motion. Spring-enabled switches snap to their held shape and spring back on
  release; baseline timing and reduced motion remain supported.

- Made the Expressive example's button-group selections independent. Added tab,
  navigation-rail, extended-FAB, switch and slider motion demos, with persistent
  comparison controls and interaction tests for independent demo state.

- Fixed Expressive button-group motion hitting its expansion limit prematurely
  and losing release rebound. Padding limits now constrain the target before
  applying the spring; overlapping animations preserve child content space.
  Added motion-property tests for groups, navigation rails and tab indicators.
- Fixed settled springs restarting at rest, which could keep rail/reveal widgets
  requesting animation frames after their visible movement had finished.

- Fixed a rectangular flash at the end of spring-animated dialog dismissal.
  Content now finishes fading before the rounded panel becomes translucent,
  including when closing is interrupted and reversed.

- Added opt-in `Theme::expressive()` and customizable Standard/Expressive spring
  schemes, with component motion/shape overrides and interruption continuity.
- Added five common/icon button sizes, round/square toggle shapes and three
  icon-button widths. SVG artwork sizing remains explicit. Button groups retain
  focus/state while expanding pressed items and compressing adjacent padding.
- Reduced motion now preserves custom motion settings when toggled off again.
  Custom animations should use `Theme::effective_motion()`. `tokens::Motion` now
  contains an optional spring scheme and implements `PartialEq`, no longer `Eq`.
- Added an interactive `expressive` example and a [reference/coverage guide](docs/EXPRESSIVE.md).

- Focus groups let focused children consume editing keys before arrow/Home/End
  traversal. Text fields and sliders work inside toolbars; Tab still leaves the
  group. Context clicks no longer clear focus in the root focus scope.
- Disabled builders retain callbacks and apply an independent override across
  buttons, FABs, fields, selection controls, selects and sliders. Builder order
  no longer changes disabled state; `.disabled(false)` restores supplied handlers.
  Omitting the handler still leaves a control disabled.
- Visible progress and loading indicators keep animating when the window loses
  keyboard focus. Explicit pause, viewport clipping and reduced motion still
  stop continuous redraws. Input cancellation and snackbar timeout pauses remain
  tied to interaction focus; OS window occlusion is not exposed by iced 0.14.

## 0.1.0-beta.2 — 2026-09-18

This beta simplifies the dialog lifecycle, adds fixed dialog actions and bounded
body scrolling, improves software repainting and clarifies FAB icon usage.
**Upgrading from beta.1 requires migrating single-dialog construction below.**
The iced 0.14.0 dependency and Rust 1.88 minimum are unchanged.

### Breaking: one animated single-dialog API

`dialog::modal(background, dialog, open)` replaces both previous single-dialog
hosts. It retains the dialog's widget state and animates opening and closing.

- Replace `dialog::host(background, dialog, open)` with
  `dialog::modal(background, dialog, open)`.
- Replace the old two-argument `dialog::modal(background, Some(dialog))` with
  `dialog::modal(background, dialog, true)`. To close, keep constructing the
  dialog and pass `false` instead of removing it with `None`.
- Keep the host mounted, including while closed. A host first mounted open starts
  fully visible; changes to `open` animate. Keep any data used by the closing
  dialog available through its exit animation. Reduced motion remains supported.
- `dialog::stack` is unchanged for multiple dialogs. There is no compatibility
  alias or separate immediate-removal dialog API.

### Software dialog repainting

Tightened cached shadow-edge clipping so scrolling a dialog body does not repaint
transparent shadow interiors. Disabled or transparent shadows record no shadow
layers. The matched local software benchmark improved from about 77ms to 54ms
median repaint, with unchanged visual references and roughly 1.5ms GPU repaint.

Added a release CPU/GPU benchmark, deterministic rendering-work tests and a
[performance investigation](docs/PERFORMANCE.md). A separate upstream software
cost remains around fragmented damage and large overlapping backgrounds.

### Fixed dialog actions

Basic dialogs accept `.actions(content)` for a fixed, trailing-aligned footer and
`.max_height(pixels)` to cap the whole panel. The body scrolls within the remaining
height, with a scrollbar gutter and keyboard focus reveal. Short content stays
compact and the panel also fits the window. Footer actions receive the existing
Material entrance animation automatically.

The cookbook, gallery preferences dialog and separate desktop consumer demonstrate
the layout without nested scrollables or manual body-height calculations.
`dialog(content)` still scrolls all content together; the standalone
`dialog::actions(content)` remains an animation marker for inline content.

### FAB icon guidance

FAB constructor docs and the cookbook now demonstrate `icon(svg_handle)` and
explain icon dimensions, layout-box centering and text-glyph alignment pitfalls.
The sizing documentation is attached to `.size()`, and `.extended()` documents
label expansion/collapse. Text-plus FAB test fixtures use SVGs, with rendered
alignment checks through expansion and collapse. The public API and layout are
unchanged.

## 0.1.0-beta.1 — 2026-09-15

The first desktop beta uses package name `iced-m3`, imported as `iced_m3` in Rust.
Earlier development used the local name `iced-material`.

The first desktop beta includes:

- Material 3 actions, selection and text controls, navigation, cards, lists,
  dialogs, sheets, menus, date/time pickers, feedback and loading indicators.
- Semantic light/dark themes, accent colors, bundled Roboto, elevation,
  animated interaction states and reduced motion.
- Keyboard traversal and activation, retained overlay focus, and composition
  with native iced widgets through the public theme adapter.
- A gallery, a separate desktop consumer, executable documentation examples,
  behavioral tests and 2,665 deterministic visual references in the repository.

This beta targets desktop applications using released upstream iced **0.14.0**
and Rust **1.88+**, without a framework fork. GPU rendering is enabled by default;
`default-features = false` selects software rendering unless another dependency
enables iced's GPU feature. CI builds and tests on macOS, Windows and Linux;
native interaction has been checked on macOS.

Native screen-reader integration, full localization/RTL, complete touch support,
arbitrary-child rounded clipping/group opacity and some Expressive variants
remain unfinished. Native Windows/Linux interaction, IME and multi-monitor
scaling still need real-platform testing. See
[support and limitations](https://github.com/tvolk131/iced-m3/blob/master/docs/LIMITATIONS.md).
This release does not claim complete Material 3 conformance or a stable 1.0 API.

## Compatibility

- **During beta:** public APIs may change between prereleases. Pin
  `iced-m3 = "=0.1.0-beta.6"` and upgrade deliberately; subsequent release notes
  will identify breaking changes and migration steps.
- **After beta:** compatible fixes stay within a `0.x` minor series. Breaking
  public API changes advance the minor version while the crate remains below
  1.0. A future 1.0 release will use major versions for breaking changes.
- **Toolchains and iced** — see the [upgrade notes](#upgrading-from-beta6)
  for the current requirements. The MSRV checks use the included lockfiles.
  Cargo consumers resolve their own transitive dependencies and may need
  compatible versions when using older Rust.
- **Rendering:** tests cover the documented canonical renderer/environment.
  Pixel identity across platforms, backends, drivers and font rasterizers is not
  promised. Visual corrections may change pixels without changing the Rust API.

Rust code is MIT licensed. Bundled Roboto and loading data retain their OFL-1.1
and Apache-2.0 notices; see [NOTICE](https://github.com/tvolk131/iced-m3/blob/master/NOTICE).
