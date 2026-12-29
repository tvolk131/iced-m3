# Value controls and progress

The gallery's **Workspace → Components → Slider layouts** compares the baseline
and [Expressive sliders](#expressive-sliders). **Workspace → Export** combines
a quality slider, connected outlined segmented buttons and linear/circular
progress in a cancellable simulated export. The application owns the values
and work. Animation runs without an application message or subscription.

## Visual references and scope

The baseline geometry follows the September 2026 audit.

- [Material Web slider tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-slider.scss)
  specify a 4px track, 20px round thumb, 40px state layer, 28px value bubble
  and Label Medium.
- [M3 segmented buttons](https://m3.material.io/components/segmented-buttons/specs)
  and [baseline tokens](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-comp-outlined-segmented-button.scss):
  40px height, 1px connected outline, rounded outer ends, 18px icons, Label Large,
  secondary-container selection and semantic disabled colors.
- [Material Web progress](https://material-web.dev/components/progress/): linear
  and circular shapes, each with determinate and indeterminate operation. The
  default linear track is 4px; the circular container is 48px.

See also [desktop fidelity](DESKTOP_FIDELITY.md),
[baseline desktop motion and layout](BASELINE_COMPLETION.md) and
[loading and progress](LOADING_PROGRESS.md) for subsequent changes.

## Sliders

`slider(range, value)` accepts `f32` values and a finite increasing inclusive
range. Missing `on_change` or `.disabled(true)` makes it inert. Out-of-range values
are clamped and NaN becomes the minimum. Empty, reversed or non-finite ranges
render an inert control. Invalid steps fall back to continuous input.

`.step(amount)` snaps to the nearest stop starting at the minimum. Both endpoints
remain reachable even if the final interval is short. `.ticks(true)` shows
discrete stops when they fit (4px spacing for baseline, 8px for Expressive).
Snapping still works when the marks are too dense.

Choose a step that yields distinct `f32` values throughout the range. Near
1,000,000 the spacing between adjacent `f32` values is 0.0625, so a 0.01 step
can leave the value unchanged on an arrow press. For finer units, use a small
offset range such as `0.0..=100.0` in whole cents and add the base amount in
application code when formatting the label.

In the baseline layout, `.labeled(true)` shows the numeric bubble on hover,
focus and drag.
Automatic labels on single and range sliders use the decimal precision of
the minimum and step. For example, a minimum of 0.0005 and a step of 0.001
produce 0.0005, 0.0015, 0.0025 and so on. A short final interval keeps the
exact maximum. Continuous values display up to two decimal places.
For units or custom formatting, use `.value_label(text)` on a single slider
or `.value_labels(lower, upper)` on a range slider. Bubble space follows
the label line height and stays reserved even when hidden.
Long labels are clipped inside the bubble instead of painting over neighbors.

A left press or touch updates immediately. Dragging outside the track clamps to
an endpoint. A completed gesture sends any final change before `on_release`.
Repeated movement within one step avoids duplicate messages. Losing the active
finger, leaving the window with the mouse, deactivating the window or disabling
the control cancels the gesture without a release callback. The application
keeps any values already received. Wheel events reach the surrounding scrollable.

In a focus scope, Tab reaches the slider or each [range handle](SEARCH.md#range-slider).
Arrow keys move one stop. Page Up/Down or holding Space with an arrow moves ten.
The last interval counts as a stop even when shorter than the step.
With a step of 3 on `0..=10`, Left
from 10 returns to 9. Continuous sliders move by 1% or 10% of the span. Home
and End move to the endpoints. Incoming values also snap when a step is
configured, so provide matching values when supplying custom bubble text.

## Expressive sliders

Use `.recipe(Recipe::Expressive)` on a slider or on `theme.widgets()`.
The default Expressive size is ExtraSmall. Choosing a size, enabling vertical or
centered layout, or adding an inset icon also opts into Expressive layout.
An explicit `.recipe(Recipe::Baseline)` on the control preserves the original
horizontal geometry regardless of builder order. Theme motion stays independent.

| `SliderSize` | Track | Handle height | Outer radius | Icon slot |
| --- | ---: | ---: | ---: | ---: |
| ExtraSmall | 16 | 44 | 8 | — |
| Small | 24 | 44 | 8 | — |
| Medium | 40 | 52 | 12 | 24 |
| Large | 56 | 68 | 16 | 24 |
| ExtraLarge | 96 | 108 | 28 | 32 |

Dimensions are logical pixels with the default shape scheme. The handle narrows
from 4 to 2 on press or keyboard focus. Each track ends 6 from the handle edge.
A 4px dot marks the exposed end of each inactive track. Hover changes the cursor.
With labels enabled, only the pressed or keyboard-focused handle shows its value.

- `.centered(true)` fills from the midpoint and leaves a 4px break there. Use a
  symmetric domain such as `-1.0..=1.0` for a zero midpoint.
- `.inset_icon(artwork)` defaults a standard slider to Medium. The passive icon
  moves to the inactive track when the active segment is short. The icon is
  omitted if neither side fits, on explicit XS/S sizes or with centered fill.
  Both options are exclusive to the single-value builder.
- Horizontal sliders increase to the right. `.vertical(true).height(240)`
  increases from bottom to top. The natural length is 160. Prefer horizontal
  ranges so the two handles are easy to compare.
- Allow 24px at each end of the axis for pointer input. The cross-axis target
  includes 10px on each side of the handle for keyboard focus. At the default
  type scale, a horizontal XS slider needs 64px of height or 112px with a label.
  Vertical sliders reserve label width on the right. `.width(...)` includes
  that space. Indicator space stays outside the hit target.

The [specs](https://m3.material.io/components/sliders/specs),
[usage guidance](https://m3.material.io/components/sliders/guidelines) and
[keyboard guidance](https://m3.material.io/components/sliders/accessibility)
were checked against the December 17, 2026 revision and
[AndroidX slider tokens](https://github.com/androidx/androidx/blob/bbf94b294788974f0712fe76f3ba0860da8a07cd/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SliderTokens.kt).
Desktop adaptations include space around the focus outline, labels that grow
with text, and clamping indicators to the widget. Direction is physical.
See the [accessibility and platform limitations](LIMITATIONS.md).

## Segmented buttons

`SegmentSelection::Single(Some(value))` keeps exactly one chosen item on click;
`Single(None)` allows an initially empty selection. `Multiple(Vec<Value>)`
toggles items independently and permits an empty result. `on_change` receives
the whole new selection; the application owns it. Use unique item values.

The default width fits content. `Fill` or a fixed width distributes equal segment
widths. Keep labels concise, or compose with a horizontal scrollable. Passive
icons occupy an 18px slot and are replaced by a check when selected. That slot
remains reserved to avoid label movement. Selection colors animate using
`motion.medium`; the check changes with the application value. Hover and press
reuse the existing button interaction implementation. Disabled groups/items
cancel gestures and do not emit changes.

The shared outline is drawn in a foreground renderer layer after the child
buttons. This prevents selected fills from painting over the connected border.

## Progress and scheduling

`linear_progress(value)` and `circular_progress(value)` accept a fraction in
0..=1, clamp infinities/out-of-range input, and treat NaN as zero. The initial
value renders immediately; subsequent values use `motion.medium`. A complete or
settled determinate indicator requests no further frames.

`.indeterminate(true)` enables autonomous animation. Linear motion now evaluates
Material Web's independent position and width keyframes over a 2000ms cycle.
One segment grows/contracts, then hands off to the other; two segments are briefly
visible together. The internal widths grow from 8% to about 66% and 73% before
contracting and leaving the track. The original identical, half-cycle-offset
sweeps were too repetitive and have been replaced. See the
[Material Web motion source](https://github.com/material-components/material-web/blob/main/progress/internal/_linear-progress.scss).

Baseline circular motion now follows the pinned Android advance delegate: four
grow/shrink phases over 5400ms. Measured updates use a critically damped spring
scaled by the shared motion setting. Circular drawing uses cached SVG geometry
to preserve correct scroll transforms on both renderers.

`.paused(true)` freezes indeterminate motion. Indicators outside the widget viewport
stop requesting frames and discard that hidden interval when resumed. Visible
indicators keep animating when the window loses keyboard focus, including behind
modals. Widget visibility is not OS window occlusion: iced 0.14 does not forward
occlusion events to widgets. Applications can use explicit pause when they know
their content is hidden. Setting
`motion.medium` to zero holds a visible static indeterminate frame (linear uses a mid-cycle pose). Linear `.width` and
`.size` control width and thickness; circular `.size` controls its square size.
Buffer tracks and custom color cycles are available. `.wavy(true)` opts into
linear disjoint/circular retreat motion, amplitude settling and visible circular
tracks; wave travel is optional. See [LOADING_PROGRESS.md](LOADING_PROGRESS.md).

The gallery simulates work on a background thread. Cancellation stops its worker;
generation IDs also reject stale messages after a restart. Components do not
implement the simulation. No files are exported.

## Validation

Behavioral tests exercise controlled updates, step deduplication, endpoint clamps,
cancellation, disabled input, root-dialog blocking, multiple selection, progress
pause/resume and invisible/zero-motion scheduling. Pixel checks cover the shared
outline and scroll translation. Two independent virtual clock origins produce
identical indeterminate frames.

Reference sequences cover both themes, slider press/held/drag/release/endpoints,
segment selection transitions, determinate and indeterminate progress frames,
and narrow/wide export compositions. See [visual tests](VISUAL_TESTS.md) and
[validation results](VALIDATION.md) for the executed checks and platform limits.
