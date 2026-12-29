# Search and filtering

This milestone adds a search bar/view, all four baseline chip families, and a
two-handle range slider. It uses released iced 0.14 APIs. Queries, results,
selection, visibility and ranges remain application-owned; no search service,
global timer, or application animation messages are required.

## Search

`search_bar(placeholder, query)` returns a `Search` builder. Supply `.on_open`,
`.on_close`, `.open(bool)`, `.on_input`, and `.results(content)`. Optional
`.on_submit(message)` handles Enter. Keep the widget mounted when closed so its
native input/scroll state and exit animation survive rebuilds.

The baseline closed bar is 56px high, with a 28px radius, 24px search icon, Body Large
typography and `surface_container_high`. It expands into a docked view on windows
at least 600px wide and fills smaller windows. `.full_screen(bool)` overrides
that choice. The bar is capped at 720px; docked views are at least 360px when the
viewport allows it and stay within an 8px window margin. `.height(...)` changes
the desired 400px docked height. Near the bottom edge, the view shifts upward.

The view focuses its native iced text input on opening, supports normal editing,
and exposes back and clear actions. Clearing publishes an empty query; it does
not close the view. The application decides what submitting or choosing a
result does. Results can include suggestions, lists, chips and nested menus, and
scroll independently. Escape closes a nested menu before requesting search
dismissal. Outside dismissal requires a press and release outside. Search captures
pointer, wheel and keyboard input through its exit transition.

The default transition uses `theme.motion.search_enter` (300ms) and
`search_exit` (250ms). Theme motion schemes and reduced motion apply.
Reversing starts at the current geometry. A focused native text input can
still schedule its own caret blink after the transition settles.

### Contained search

Set `.recipe(Recipe::Expressive)` for a rounded field above separate results.
Standalone search reserves 24px margins on each side. The focused field uses
12px inside the panel. The docked view occupies 360–720px when space allows,
with a scrim behind it. Its requested height has a 240px minimum and a cap
of two thirds of the window, with the window cap taking priority. Smaller
windows use the full surface. See [Google's search measurements](https://m3.material.io/components/search/specs).

Wrap the builder in `search_app_bar(search)` to place it in a 64px header.
The wrapper defaults to contained search. An explicit recipe on the search
builder wins. Put a short independent action inside the closed field with
`Search::trailing`. Use `.leading` and `.action` on the wrapper for actions
outside it. The field fills the available width up to 312px, then uses half
the available space clamped to 312–720px. The wrapper supplies its own
padding. `.scrolled(true)` changes the header and field fills.

Search captures input through exit. Tab moves among controls in the open
panel. Keep asynchronous queries, cancellation and routing in the application.
Search does not restore focus to an unrelated background field. Avoid opening
it during an unrelated background drag.

## Chips

| Builder | Purpose |
| --- | --- |
| `assist_chip(label)` | An action, with an optional leading icon |
| `suggestion_chip(label)` | A suggested query or response |
| `filter_chip(label, selected)` | A controlled filter, with a selected checkmark |
| `input_chip(label)` | An input token with optional activation, selection and removal |

All four families use 32px containers at the default text scale, Label Large
typography and shared button state layers. Baseline chips use 8px corners.
Filter chips reserve an 18px check slot even when no icon is present, keeping
neighboring chips stationary. The free `chip(label, selected)` helper keeps its
original layout.

### Expressive chips

Use `.recipe(Recipe::Expressive)` on `filter_chip` or `input_chip`, or on
`theme.widgets()`. The unselected shape has 12px corners by default. Selection
rounds the container fully, fills it with the secondary container color and
removes the outline. A people chip uses `.avatar(content)` with 24px artwork
and stays fully rounded. Use `.leading(content)` for a passive 18px icon.

Expressive chips use 4px gaps. A plain filter adds a checkmark on selection
and can change width. Supply a leading icon to exchange it for the check
in place. The icon inset follows the 8px dimension in the
[filter chip measurement diagrams](https://m3.material.io/components/chips/specs).
The comparison table on that page lists 4px. The gallery shows both a
text-only filter and a person chip.

Assist and suggestion chips retain their baseline layouts. For the
[recommended alternative](https://m3.material.io/components/chips/guidelines),
use a button with `.size(ButtonSize::ExtraSmall).shape(ButtonShape::Square)`.
The gallery uses outlined and elevated variants.

### Independent actions

- `.on_press(message)` activates the body. Selection stays in your model.
- `.on_remove(message)` gives an input chip a separate close button. On
  Expressive chips, Delete or Backspace also removes a focused token.
- `.on_dropdown(message)` adds a separate filter menu button. Open your
  menu in response to the message. Use `.dropdown(true)` for a passive arrow
  when the whole chip opens a menu.

Either secondary action works on its own. Each action has its own Tab stop
and responds to Enter or Space. Use `.disabled(true)` to disable both.
For touch, choose `.target_size(TargetSize::Touch)` and allow 96px or more
to fit two 48px targets. Compact desktop targets remain the default.
Wrap rows with iced's `.wrap()` and use keyed parents when reordering tokens.
Group arrow navigation and animated insertion or removal remain up to the app.

## Range slider

`range_slider(domain, (lower, upper))` defaults to the baseline slider geometry with
a 4px track, two 20px circular handles and a 48px interaction area. Only the track
between handles is active. `.on_change` publishes the complete pair; `.on_release`
publishes once after the final change of a completed drag. Cancellation does not
commit. `.step`, `.ticks`, `.labeled`, `.value_labels`, `.width` and `.disabled`
parallel the single-value slider.

Values are ordered, clamped and snapped from the domain minimum. Both endpoints
remain reachable even when the step does not divide the domain evenly. Invalid
domains are inert; nonfinite and reversed input values are normalized. Closest
handle selection is based on pointer distance. Handles meet without crossing.
When they overlap, clicking to the left moves the lower handle and clicking to
the right moves the upper handle. A press directly on both handles waits for
the first meaningful drag direction and gives focus to the handle that moves.
Each handle has its own Tab stop and
uses the [slider keys](VALUES.md#sliders). Dense ticks are omitted when they
cannot be visually separated.

Labeled baseline sliders reserve 32px at the default type scale and extra space for
taller labels. Hover shows the nearest value. Focus and dragging show both
values, separating the bubbles when necessary. The active handle survives
view rebuilds. The [Expressive recipe](VALUES.md#expressive-sliders) supports
five sizes and either axis. It shows one value at a time during press or
keyboard focus.

## Gallery and validation

Workspace → Files combines case-insensitive text matching, Shared/Pinned filters,
and a stepped age range. Suggestions and at most five recent queries are local
session data. Enter keeps the filtered file list; selecting a result opens its
detail sheet. Clearing a query preserves the other filters; Reset clears all.
The archive row intentionally remains unavailable. Components also includes a
four-family chip example with working removal and restoration.

`tests/visual/search.rs` exercises actual iced input, overlays and rendering:
focus/typing/clear/submit, outside and nested Escape handling, scrolling/reopening,
reversible/zero-duration motion, opaque surfaces, independent chip removal,
range clamping/snapping/cancellation and coincident handles. Reference sequences
cover search expansion/collapse, chip hover/press/selection/removal, and slider
hover/held/drag/release in light and dark themes. Gallery references cover three
window widths, suggestions, queries, combined filters and empty results.

Native iced caret timing is independent of the private component clock. Reference
tests explicitly unfocus the input through an operation before capturing images;
separate behavioral tests exercise autofocus and editing without pixel baselines.

## References

- [Official Material search documentation](https://github.com/material-components/material-components-android/blob/master/docs/components/Search.md)
- [Official Material chip documentation](https://github.com/material-components/material-components-android/blob/master/docs/components/Chip.md)
- [Official Material slider documentation](https://github.com/material-components/material-components-android/blob/master/docs/components/Slider.md)

These document the search bar/view split, four chip families, and two-thumb range
selection. The linked Material 3 specs above describe the newer chip layouts.
