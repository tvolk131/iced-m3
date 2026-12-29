# Component catalog

**Material 3 and Expressive review · December 29, 2026**

This matrix covers the source tree through [#25](https://github.com/tvolk131/iced-m3/pull/25)
and the interaction and rendering updates in this revision. For the published
`0.1.0-beta.6` API use [versioned rustdoc](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/)
and the [upgrade notes](../CHANGELOG.md#upgrading-from-beta6).

The comparison uses Google's [component catalog](https://m3.material.io/components)
and [Expressive overview](https://m3.material.io/blog/building-with-m3-expressive)
from the December 17, 2026 content revision. Each family links to its guidance.
The [AndroidX token snapshot](https://github.com/androidx/androidx/tree/bbf94b294788974f0712fe76f3ba0860da8a07cd/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens)
provides implementation measurements. Older default geometry draws on the
[Material Web baseline](FIDELITY.md). Sizes below are logical pixels at the
default type scale. We use one logical pixel per design dp.

## Choosing a layout

- **Existing apps** can keep free constructors and compact targets. Review
  [changes to defaults](../CHANGELOG.md#upgrading-from-beta6) when upgrading.
- **Expressive layouts** use `theme.widgets().recipe(Recipe::Expressive)`
  or the individual builder's `.recipe(...)` where supported. Either works
  with ordinary timing, springs or reduced motion. New controls such as
  `scroll_field` have a single layout. See [recipe coverage](THEMING.md#component-recipes).
- **Motion and targets** are separate. `Theme::expressive()` enables springs
  and eligible button shape feedback. Use [target sizing](THEMING.md#interaction-targets)
  to reserve 44px pointer or 48px touch targets on supported actions.
  Parent constraints still apply.

## New Expressive families

All six families in Google's December overview have public entry points.
The last column identifies desktop choices, app responsibilities and gaps.

| Google guidance | Available in this tree | Differences and limits |
| --- | --- | --- |
| [Button groups](https://m3.material.io/components/button-groups/specs) | `button_group` with standard neighbor compression or connected shape changes, mixed sizes and natural width | Equal widths by default. Use `Length::Shrink` to fit. The app enforces selection rules. No automatic overflow or per-button weights. |
| [FAB menus](https://m3.material.io/components/fab-menu/guidelines) | `FabMenu::new` with coordinated colors, a pinned close button and scrolling choices | Nonmodal. The app owns placement, scrim and dismissal after selection. The free `fab_menu` keeps the earlier layout. |
| [Loading indicators](https://m3.material.io/components/loading-indicator/overview) | `loading_indicator` with seven source shapes, contained and uncontained layouts, pause and reduced motion | [Analytical spring timing](LOADING_PROGRESS.md). The shape paths are specific to the loader. |
| [Scroll fields](https://m3.material.io/components/scroll-fields/guidelines) | `scroll_field` with three sizes, finite or looping values, wheel, drag, keyboard, snapping and direct input | Medium uses the written 144dp width. The diagram shows 120dp. Use short distinct labels and provide the units. |
| [Split buttons](https://m3.material.io/components/split-button/specs) | `SplitButton::new` with five sizes, independent actions, rotating arrow and popup | Each half is a Tab stop. The standalone builder reserves 48px targets. The factory uses its target policy. The free `split_button` keeps its original layout. |
| [Toolbars](https://m3.material.io/components/toolbars/guidelines) | `toolbar` for custom controls, `action_toolbar` for adaptive icon actions, docked or floating, standard or vibrant | Only adaptive actions overflow into a menu. The app positions a companion FAB and coordinates collapse with scrolling. |

## Updated Expressive families

| Google guidance | Available in this tree | Differences and limits |
| --- | --- | --- |
| [App bars](https://m3.material.io/components/app-bars/overview) | `app_bar` with small, centered and flexible medium/large titles, subtitles and scrolled fill. `search_app_bar` for a query | The app supplies collapse progress and chooses which actions fit. A subtitle requests flexible geometry. |
| [Chips](https://m3.material.io/components/chips/specs) | `filter_chip` and `input_chip` with selected shapes, avatar, menu and removal actions | `assist_chip` and `suggestion_chip` keep baseline styling. See [extra-small square alternatives](SEARCH.md#expressive-chips). |
| [Common buttons](https://m3.material.io/components/buttons/specs) | `button`, `Button::new`, five sizes, round and square, toggle, filled, tonal, elevated, outlined and text | An ordinary filled button has 24px side padding. Explicit Small uses 16px at the same 40px height. Supply passive artwork at the desired size. |
| [Extended FABs](https://m3.material.io/components/extended-fab/specs) | `extended_fab` with animated label and 56, 80 and 96px Expressive sizes | The baseline labeled size is 56px. The app controls the expanded flag. |
| [FABs](https://m3.material.io/components/floating-action-button/specs) | `fab` with raised or lowered elevation, accent and container fills | `Regular` means 56px, `Medium` 80px and `Large` 96px. `Small` retains the earlier 40px size. |
| [Icon buttons](https://m3.material.io/components/icon-buttons/specs) | `icon_button` with five sizes, three widths, selected and ordinary actions | Compact Small paints and occupies 40px. Use `TargetSize::Touch` for a 48px target. Outlined focus retains the 8% baseline exception. |
| [Lists](https://m3.material.io/components/lists/specs) | `list`, `list_item` and `segmented_list` with measured wrapping, top alignment, selected shapes and independent child actions | Rows are built eagerly. The app owns ordering, selection and scrolling. |
| [Menus](https://m3.material.io/components/menus/guidelines) | `menu`, `menu_button`, `context_menu`, grouped vertical menus, vibrant colors, multiple selection, submenus and type-ahead | Expressive rows reserve 48px instead of the AndroidX 44px item token. Scrolling groups share one surface. [Popup fades](MOTION_POLISH.md#surface-lifetimes) use the surface color. |
| [Navigation bars](https://m3.material.io/components/navigation-bar/specs) | `navigation_bar` with an 80px baseline or 64px flexible layout and horizontal or vertical destinations | The [adaptive policy](NAVIGATION.md#adaptive-navigation) uses available pane width. The free `adaptive_navigation` retains the 600px switch to a rail. |
| [Navigation rails](https://m3.material.io/components/navigation-rail/specs) | `navigation_rail` with 80 and 96px collapsed layouts, 280px expanded layout, and `modal_navigation_rail` | The app owns routing. Switching between bar and rail can replace the keyboard focus target. |
| [Progress indicators](https://m3.material.io/components/progress-indicators/overview) | `linear_progress`, `circular_progress`, determinate, indeterminate, buffered linear, wavy and paused states | [Wave geometry and timing](LOADING_PROGRESS.md) follow selected platform profiles. The app controls work and completion. |
| [Search](https://m3.material.io/components/search/specs) | `search_bar` with divided or contained results, docked and full-window views, and header actions | Supply query, results and visibility. The editor retains native layout during expansion. |
| [Sliders](https://m3.material.io/components/sliders/specs) | `slider` and `range_slider` with stops, labels, five Expressive sizes, horizontal and vertical axes | The baseline retains a 4px track and round thumb. Centered fill and inset artwork apply to single sliders. [Size constraints](VALUES.md#expressive-sliders) limit artwork. |
| [Text fields](https://m3.material.io/components/text-fields/specs) | `text_field`, `text_area`, `select`, filled and outlined layouts, read-only selection, counters and suggestions | [Expressive corners](FIELDS.md#source-choices-and-limits) use the 16dp measurement. Selects only accept listed values. [Windowed popups](PERFORMANCE.md#select-popups) still index the complete option list. |
| [Time pickers](https://m3.material.io/components/time-pickers/guidelines) | `scroll_time_picker`, `time_picker`, `time_input`, dial and numeric editing, 12/24-hour clocks | App supplies format, draft, mode switch and modal host. A tonal selector preserves legibility between five-minute marks. |

## Other components and alternatives

| Google guidance | Available in this tree | Differences and limits |
| --- | --- | --- |
| [Badges](https://m3.material.io/components/badges/overview) | `badge`, `badge_dot`, `badge_text`, `badged` and `badged_text` for counts through `99+` and short status text | Labels keep up to four grapheme clusters. Leave space above and to the right of the icon for overflow. |
| [Cards](https://m3.material.io/components/cards/overview) | `card` and `surface`, filled, outlined and elevated, with disabled and dragged states for interactive cards | [Rounded child clipping](COMPOSITION.md) is limited by the renderer. |
| [Carousel](https://m3.material.io/components/carousel/overview) | `carousel` and `lazy_carousel` with multi-browse, uncontained, hero, centered hero and full-screen layouts | Missing mixed aspect ratios within uncontained layouts. Supply any previous/next buttons. Masks assume a known surrounding fill. |
| [Checkboxes](https://m3.material.io/components/checkbox/overview), [radios](https://m3.material.io/components/radio-button/overview), [switches](https://m3.material.io/components/switch/overview) | `checkbox` with mixed and error states, `radio`, `radio_group`, `switch` with optional icons | App owns state. Keyboard grouping and focus feedback are available. Native semantics remain open. |
| [Date pickers](https://m3.material.io/components/date-pickers/overview) | `date_picker`, `docked_date_picker`, `date_input`, single and range dates, month/year navigation and manual entry | Gregorian dates and ISO input. The app validates a range's interior. Localized layouts and formatting are missing. |
| [Dialogs](https://m3.material.io/components/dialogs/accessibility) | `dialog`, `dialog::modal`, `dialog::stack`, `full_screen_dialog`, initial focus, scrollable content and fixed actions | Keep hosts mounted for focus restoration. Choose a safe initial action explicitly where needed. |
| [Dividers](https://m3.material.io/components/divider/overview) | `divider` and `vertical_divider` | Compose insets with ordinary iced padding. |
| [Segmented buttons](https://m3.material.io/components/segmented-buttons/overview) | `segmented_buttons` for single or multiple selection | Retained for existing layouts. Prefer connected button groups for new Expressive designs. |
| [Side sheets](https://m3.material.io/components/side-sheets/overview), [bottom sheets](https://m3.material.io/components/bottom-sheets/accessibility) | `side_sheet`, `bottom_sheet`, `sheet::host`, standard and modal, resizable bottom grip and snap points | Side sheets open on the right. Bottom sheets stay attached by default. Use [detached placement](SHEETS.md#resizing-and-desktop-placement) on desktop. |
| [Snackbars](https://m3.material.io/components/snackbar/accessibility) | `snackbar`, `snackbar::host`, action, dismiss and optional timeout | Actions persist by default. Provide `on_dismiss` for a close button. The app queues notices. |
| [Tabs](https://m3.material.io/components/tabs/overview) | `tabs` with primary and secondary indicators, icons, badges, roving focus and horizontal scrolling | The app supplies pages and selection. |
| [Tooltips](https://m3.material.io/components/tooltips/overview) | `tooltip` on hover or focus, `rich_tooltip` with reachable actions | Rich hints open on activation. Tab continues onto the page after the last action. |
| [Navigation drawers](https://m3.material.io/components/navigation-drawer/overview) and [bottom app bars](https://m3.material.io/components/app-bars/overview) | Expanded or modal rails and docked toolbars | No dedicated legacy drawer or bottom app bar. These alternatives follow the current Expressive recommendations. |

## Foundations and evidence

- [Typography](https://m3.material.io/styles/typography/type-scale-tokens)
  has 15 baseline and 15 emphasized roles. The factory resolves metrics
  before layout. Tracking is metadata. Script-specific line heights and
  platform fallback need further work.
- [Shape](https://m3.material.io/styles/shape/overview-principles) covers
  ten rounded roles including None and Full. There is no general decorative
  shape library or arbitrary path morphing API.
- [Color](https://m3.material.io/styles/color/system/overview) uses HCT tonal-spot
  palettes and adjustable contrast. Apps supply the seed and own custom
  contrast checks. [State layers](FIDELITY.md) use shared roles.
- [Motion](EXPRESSIVE.md#motion-behavior-and-coverage) has Standard and
  Expressive spatial and effects springs. Both sets of stiffness and damping
  values match the AndroidX snapshot. Some effects keep dedicated timelines.
- [Keyboard and pointer support](LIMITATIONS.md) covers desktop use.
  Native screen-reader integration, automatic RTL layout, full localization
  and native Windows/Linux interaction validation remain open. Synthetic
  touch tests cover individual controls.

Use the [gallery](GALLERY.md) for interactions and `cargo xtask doc-media build`
for [illustrated examples](DOC_MEDIA.md). Related builders share family pages.
The [reference suite](VISUAL_TESTS.md) compares the crate's own pixels.
The guidance, token comparisons and behavior tests above are separate
evidence. This review makes no claim of complete platform parity.

## Providing artwork

`Button::new` and icon buttons accept passive custom content such as an icon/text row. Interactive child controls are not supported inside a button. The default Small icon button centers 24×24px artwork. The gallery uses small vector drawings that inherit the button foreground, including disabled/selected colors. The optional `material-symbols` feature supplies the complete pinned catalog of official Google SVGs with typed names; see the [icon guide](ICONS.md) for defaults, licensing and a navigation rail example. Custom SVGs remain supported. Text symbols can appear off-center because their font baseline and line height differ from their visible shape.

For FABs, prefer `fab(icon(svg_handle))` or `extended_fab(icon(svg_handle), "New note")`.
Use `icon(svg_handle).size(size.icon_size())` for 24, 28 or 36px artwork
matching the [chosen size](SHEETS.md#floating-actions). The FAB centers the supplied
widget's layout box; it does not scale the artwork or correct text-glyph alignment.
Use centered artwork in a square SVG view box. See the
[FAB recipe](COOKBOOK.md#sheets-and-primary-actions).

Icon buttons keep the `ButtonVariant` API: `Text` means standard. Calling
`.selected(bool)` opts into toggle styling; omitting it creates an ordinary action.
Filled/tonal toggles use a neutral container when unselected and their respective
accent container when selected. Outlined selection uses inverse surface colors.

See the [cookbook](COOKBOOK.md) for composed examples and the
[documentation index](README.md) for implementation notes and scope.
