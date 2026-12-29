# Navigation and structured content

The application owns the selected destination, page content, menu choices and
scroll position. Use `Recipe::Expressive` on a builder or on `theme.widgets()`
to choose the new geometry. Motion and reduced motion are separate theme settings.

## Adaptive navigation

Use `NavigationLayout::for_recipe(width, recipe)` or the factory's
`adaptive_navigation` method. Apply the same recipe to the bar or rail you
return. Widths below are logical pixels in the available pane.

| Width | Baseline | Expressive |
| --- | --- | --- |
| Below 600 | 80px bar | 64px bar with labels below icons |
| 600–839 | 80px rail | 64px bar with labels beside icons |
| 840–1199 | 80px rail | 96px rail |
| 1200 and up | 280px expanded rail | 280px expanded rail |

The free `adaptive_navigation` helper and `NavigationLayout::for_width` keep
the baseline policy. Use `layout.rail_width_for(recipe)` to reserve space.
The breakpoints are gallery defaults. You can keep a bar in a wider pane,
use `.horizontal(bool)` to fix its orientation, or use `.narrow(true)` for an
80px Expressive rail. Set `.expanded(bool)` yourself to override the policy.

A flexible bar centers its destinations at wider sizes. The active indicator
is 56×32px above a label and 40px high beside one. The entire slot handles
activation. Bar labels ellipsize at grapheme boundaries. Rail labels wrap,
and `.centered(true)` centers the group while it fits. Expanded destinations
use a 56px high indicator. Use `selected_icon` for filled artwork. Wrap
navigation in `focus::scope` for roving focus. Tab enters the selected enabled
item, arrows move focus and Enter or Space selects. Rotating the label layout
or expanding the same rail preserves keyboard focus. Swapping the entire
widget between a bar and rail can replace the focus target.

## Flexible app bars

Use `app_bar(title).recipe(Recipe::Expressive)` with the existing variants.
A subtitle also requests the flexible layout. `.centered(true)` centers both
lines. The title and subtitle shorten independently as they approach the
leading and trailing actions. Set `.collapse(progress)` from 0 to 1 to
collapse a medium or large title to the small layout. Allow additional
height for a larger type scale.

| Variant | Title only | With subtitle | Title and subtitle roles |
| --- | --- | --- | --- |
| Small or center aligned | 64px | 64px | Title Large and Label Medium |
| Medium | 112px | 136px | Headline Medium and Label Large |
| Large | 120px | 152px | Display Small and Title Medium |

The control row allows 48px actions. Size custom artwork and decide which
actions fit. See [search app bars](SEARCH.md#contained-search) for a search
entry with separate actions inside and outside the field.

## Lists and vertical menus

- `segmented_list(rows)` coordinates 16px outside corners, 4px inside corners
  and 2px gaps. Place it on a contrasting surface. Set `.selected(bool)` on
  each row to round its corners and use the secondary container color.
  Selection can include multiple rows. `list_item(...).recipe(Recipe::Expressive)`
  uses the new spacing and selection style for an individual row.
- `menu(...).recipe(Recipe::Expressive)` uses a low surface container.
  `.vibrant(true)` uses a tertiary container. Checks and a contrasting fill
  identify selected items. Rows reserve at least 48px for desktop and touch
  input, up from the 44px AndroidX item token.
- Use `MenuItem::group_break()` for a 2px gap between groups. If the popup
  needs to scroll, the groups share one surface. Use `MenuItem::separator()`
  for a divider. Both are skipped by keyboard navigation.
- By default choosing a leaf closes the entire menu. `.multi_select(true)`
  keeps it open across selections, including in submenus. Update the model
  and rebuild the items with their new `.selected(...)` values. Escape returns
  one level. See [desktop keyboard interaction](DESKTOP.md#cascading-menus).

These choices follow Google's December 17, 2026 guidance for
[navigation bars](https://m3.material.io/components/navigation-bar/specs),
[rails](https://m3.material.io/components/navigation-rail/specs),
[app bars](https://m3.material.io/components/app-bars/specs),
[lists](https://m3.material.io/components/lists/specs) and
[menus](https://m3.material.io/components/menus/guidelines), with the
[pinned AndroidX tokens](MODERNIZATION.md#compatibility-and-evidence).

## Baseline Material 3 reference

The measurements below use Google's baseline Material Web v0.192 tokens, consistent
with the existing components. Typography uses the already bundled Roboto and shared type scale.

| Component | Implemented baseline | Reference |
| --- | --- | --- |
| Primary tabs | 48px label-only or 64px icon+label; Title Small 14/20 Medium; primary selection and 3px rounded-top indicator | [Primary-tab tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-primary-navigation-tab.scss) |
| Secondary tabs | 48px; Title Small; on-surface selected label and primary 2px full-tab indicator | [Secondary-tab tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-secondary-navigation-tab.scss) |
| Lists | 56/72/88px minimum rows; 16px horizontal padding; Body Large headline, Body Medium supporting text and Label Small overline | [List tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-list.scss) |
| Small app bar | 64px height; Title Large 22/28; surface at rest, surface-container when scrolled | [App-bar tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-top-app-bar-small.scss) |
| Navigation rail | 80px width; 24px icon in a 56×32 secondary-container selection pill; Label Medium 12/16 | [Rail tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-navigation-rail.scss) |
| Switch | 52×32 track; 16px off/24px on thumb; 28px pressed thumb and a 40px circular state layer that follows the thumb | [Switch tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-switch.scss) |

Icon buttons retain their existing builder API but now have component-specific
standard, outlined, filled and tonal treatments. Standard selection uses primary
on a transparent surface. Outlined selection uses inverse surface/on-surface;
its selected disabled state retains a 12% container. Unselected filled/tonal toggles
use the new `surface_container_highest` role. References:
[standard](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-icon-button.scss),
[outlined](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-outlined-icon-button.scss),
[filled](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-filled-icon-button.scss),
[tonal](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-filled-tonal-icon-button.scss).

## Behavior and composition

- Tabs and rail destinations report typed values. Selection, routing and displayed
  content belong to the application. Missing callbacks disable destinations.
  Per-item disabling is supported; clicking the current destination reports that value.
- Tabs support equal widths or natural widths with horizontal scrolling. Primary
  icon tabs place a count badge beside the icon; other tab badges sit beside labels.
  Concise labels suit fixed tabs; longer labels and counts should use scrolling.
  Indicator transitions are internal and stop scheduling frames when settled.
- Lists accept leading/trailing content, including independent checkboxes, switches,
  menus and action buttons. The text and both side slots align at the top with
  12px padding for three or more rendered lines or rows at least 88px tall.
  Shorter rows center their contents. A trailing action handles its own click before the row.
  Crossing between child and row during a drag cancels the gesture. Rows without an
  action remain static while their controls work. Disabled rows block all input;
  custom children need their own disabled styling in the consuming view.
- App bars take a title, optional leading content and any number of trailing actions.
  The application drives `.scrolled(bool)` from its own scroll state. Scrolling
  changes the fill. Use `.scrolled_shadow(true)` to also cast a level-2 shadow.
- Rails keep their header and footer outside the scrolling destinations.
  Use passive square icon content. The modal host uses the expanded rail and
  the same selection callback.

## Limits and verification

Lists build every row. For very large collections, use application-side
paging or virtualization. Tabs do not automatically reveal a programmatic
selection. The app supplies action overflow, routing, history and custom
artwork. Rail expansion animates width. Destination icons change immediately,
and cascading panels use a highlighted parent row without animated panel
corner changes. Native screen-reader support and automatic RTL layout remain
[open](LIMITATIONS.md).

The [gallery](GALLERY.md) exercises four window sizes, light and dark colors
and both motion settings. Tests cover resizing with keyboard focus, scrolling
through short menus and rails, selecting across nested menus, large text,
interrupted selection and independent row actions. See the
[visual suite](VISUAL_TESTS.md) for reproduction instructions.
