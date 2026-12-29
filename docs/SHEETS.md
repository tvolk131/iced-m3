# Sheets and primary actions

Use a standard sheet alongside the main content, or open a modal sheet for
a task that should block interaction with the rest of the window. The app
owns visibility, height, field values and actions. The widget tree retains
motion, scroll state and pointer gestures.

## Material references and chosen behavior

The December 2026 review used Google's
[bottom-sheet specifications](https://m3.material.io/components/bottom-sheets/specs),
[handle accessibility guidance](https://m3.material.io/components/bottom-sheets/accessibility)
and [desktop guidance](https://m3.material.io/foundations/desktop/components).
See also the Android [side sheet guide](https://github.com/material-components/material-components-android/blob/master/docs/components/SideSheet.md)
and [baseline Material Web FAB tokens](https://github.com/material-components/material-web/blob/main/tokens/_md-comp-fab.scss).
Measurements below are in logical pixels.

| Component | Defaults |
| --- | --- |
| Standard side sheet | Reserves 360px on the right, full height, surface color, square edges and a 1px divider |
| Modal side sheet | Right side, 360px width, full height, surface-container-low, 16px leading corners, 32% scrim at full expansion |
| Bottom sheet | Modal by default, centered, maximum 640px width, requested height 480px, surface-container-low, 28px upper corners, elevation 1 |
| Small FAB | 40×40px container, 12px corners, 24px icon slot |
| Regular FAB | 56×56px container, 16px corners, 24px icon slot |
| Medium FAB | 80×80px container, 20px corners, 28px icon slot |
| Large FAB | 96×96px container, 28px corners, 36px icon slot |
| Extended FAB | 56px height, natural width, 16px corners, 24px icon, 12px icon/label gap, LabelLarge type, 16px leading and 20px trailing padding |

Sheet dimensions clamp to their host. Modal side/bottom sheets leave up to 56px
of outside space on their entrance axis. Tiny windows reduce that margin.
Content has 24px padding and a vertical scrollbar with a reserved gutter. A
resize handle replaces the top padding when present. Use `.style(...)` to make
a list transparent on a different sheet surface. Outlined fields are already
transparent. The baseline outline has a gap for its floating label. Use
`.background(...)` only when the field needs its own fill.

## Resizing and desktop placement

Pass `.on_height(Message::Height)` to make the top 48px of a bottom sheet
interactive. The 32×4 grip stays above the scrolling content. Apply each new
height to `.height(...)` when rebuilding the view. The app chooses the initial
height. For the mobile half-screen opening pattern, pass half the window height
on first open. The library leaves room above the sheet even at maximum height.

- Click or tap the handle to cycle upward through `.snap_points([240., 480., 720.])`,
  wrapping at the top. Enter and Space activate it on release. Modal sheets
  focus the handle on opening. Use `focus::scope` for Tab and Shift+Tab
  traversal of the whole page with a standard sheet.
- Presets are sorted, deduplicated and capped at the available height.
  Nonfinite heights and values below 56px are ignored. With one distinct stop,
  activation alternates between that stop and the maximum, or half-height if
  already at the maximum. Without stops it switches between half and full
  available height. Very short windows can leave only one reachable height.
- Drag with a mouse or finger for live resizing. Release snaps to the nearest
  preset, or leaves the current height if no presets are set. A downward drag
  ending below 80px requests dismissal if `.on_dismiss(...)` is supplied.
  Losing the pointer cancels the drag. Provide a close button so nobody needs
  to drag to dismiss the sheet.

For desktop, prefer a side sheet, menu or dialog when practical. For a bottom
sheet use `.detached(true)` to leave space below the sheet and round all four
corners. This crate uses a 16px bottom gap and at least that much space on each
side, reduced for very small windows. The option applies to both modal and
standard bottom sheets. Attached placement remains the default. Side sheets
ignore the resize and detachment options.

## Floating actions

FAB colors are Primary, Secondary, Tertiary and Surface. The theme provides
paired container and foreground roles. FABs reuse the shared button's 8%
hover and 10% held state layer, 150ms release and matching press/release
action semantics. Elevation moves from 3 at rest/press to 4 on hover. Omitting
the callback disables the FAB. The small FAB defaults to a compact 40px box.
Use [`.target_size(TargetSize::Touch)`](THEMING.md#interaction-targets) to
reserve 48px. Extended FABs accept `.extended(bool)` to animate the label.

Use `.accent(true)` with Primary, Secondary or Tertiary for solid fills and
matching on-accent foregrounds. Surface keeps its original color pairing.
The [Expressive extended FAB](https://m3.material.io/components/extended-fab/specs)
uses the following sizes with `.recipe(Recipe::Expressive)`.

| `FabSize` | Height and collapsed width | Artwork | Label | Side padding | Gap |
| --- | ---: | ---: | --- | ---: | ---: |
| Regular | 56 | 24 | LabelLarge | 16 | 8 |
| Medium | 80 | 28 | TitleLarge | 26 | 12 |
| Large | 96 | 36 | HeadlineSmall | 28 | 16 |

Regular corresponds to Google's small extended FAB. The crate reserves
`FabSize::Small` for the original 40px icon-only button and maps it to Regular
when labeled. Baseline extended actions keep their original 56px layout for
the pre-existing sizes. Choosing the new Medium size always uses the 80px
recipe. See [FAB menu placement and focus](EXPRESSIVE.md#floating-actions).

## Persistent visibility and motion

Construct `sheet::host(background, side_sheet(content).open(is_open))` on every
view rebuild, including when closed. Use `.modal()` for a modal side sheet, or
`bottom_sheet(content)` for a modal bottom sheet. Constructors start closed.
`on_dismiss` reports a request. The app applies it by changing its Boolean state.
An app can instead close through any button/message in its arbitrary content.

The host retains both child trees throughout closing and reopening. Standard
sheets animate the space reserved beside or below the background. Modal sheets
translate over the background while the scrim fades. The default theme uses
300ms entrance and 200ms exit with Material standard easing,
`cubic-bezier(0.2, 0, 0, 1)`. Adjust `theme.motion.sheet_enter` and `sheet_exit`
or set them to zero to settle immediately. Reversing starts from the current
position. Sheet motion continues across window focus
changes and stops requesting frames when it settles.

The full-window host belongs at the root, inside any dialog host. Place snackbar
hosts inside the sheet host so modal opening suspends their timers. A modal sheet
captures pointer, wheel, keyboard, touch and IME input through its exit. Closing
turns its own children inert immediately. Opening cancels any covered background
gesture. Nested menus handle Escape first. Otherwise Escape or a matching
outside click or tap requests dismissal when enabled. Disabling dismissal
does not permit input to
pass through the scrim. Standard sheets leave the main UI usable.

Enclosing dialogs hide sheet popups and cancel their active gestures. Closing a
sheet cancels child focus/press activity while retaining values in the app and
the scrollbar offset in the tree. Reopening resumes child timers without restoring
text focus automatically. The same host can switch from a standard side sheet
to a modal bottom sheet when the application changes its responsive layout.

## Gallery and scope

Workspace → Files opens details for the two available files. Windows below 900px
use a detached modal bottom sheet. Wider windows use the standard side sheet. More →
File details in modal sheet demonstrates the modal side variant at wide sizes.
Per-file notes survive closing. The floating New workspace action opens a naming
dialog. An empty name cannot submit. A successful action changes the session
workspace name and posts a snackbar. This demo does not write files or persist data.

Components → Floating action buttons shows all sizes and colors. On narrow
windows, file-row actions move below the row to preserve readable text, and the
Files scroll area reserves room for its floating action.

Keep the sheet host in a bounded region. Swipe velocity, predictive back and
native screen-reader integration remain outside the current implementation.
For FAB content, prefer `icon(svg_handle)` with centered artwork in a square
SVG view box. Use `icon(svg_handle).size(size.icon_size())` for the chosen
size and 24px for baseline extended actions. Custom children are passive and sized
by the caller. The FAB centers their layout box without scaling the artwork or
adjusting its optical alignment. A text glyph's baseline and line height can make
its visible ink look off-center.

## Validation

The ordinary tests cover reversible motion, idle scheduling, zero duration,
window deactivation, invalid dimensions, modal/standard changes, native typing,
nested-menu Escape, outside gesture origins, covered presses, blocking throughout
exit, long-content scrolling, retained scroll offsets, snackbar suspension, and
a dialog over a sheet. FAB tests check hover, held-state pixels, one action on
release, release outside and disabling while pressed. Gallery tests cover file
notes and creation through component messages.

The [visual suite](VISUAL_TESTS.md) covers entrance, exit, reversal, 320/390px
layouts, scrolled content, detached placement, handle feedback and FAB states.
Target tests cover keyboard and touch activation, independent actions, snap
limits, cancellation on a mode change and scroll retention when adding or
removing the handle.
