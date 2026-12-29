# Text fields and selects

Choose the control based on what the application should accept.

| Input | Builder | Application state |
| --- | --- | --- |
| Free text, optionally with completions | `text_field(label, value).on_input(...)` | A string |
| A value people can copy | `text_field(label, value).read_only(true)` | A string |
| A choice from a closed set | `select(label, options, selected).on_select(...)` | The selected option value |
| Several lines of text | `text_area(label, &content).on_action(...)` | An iced `text_editor::Content` |

See the [compiled form example](COOKBOOK.md#editing-a-form) and the
[gallery](GALLERY.md). Put the form in a `focus::scope` for Tab traversal.

## Editing

Single-line fields forward editing, selection, clipboard and IME events to
iced's native text input. Read-only fields support selection and copy even
without an input callback. They suppress edits, paste and submission.
`.secure(true)` keeps native password masking and copy restrictions.
`.disabled(true)` disables the field and its trailing action and removes
both from the focus order.

Use `.suggestions(values)` for a short list of possible completions. The
field matches the trimmed query anywhere in an option, ignoring case.
An empty query shows all nonempty options. Up and Down move the highlight
and scroll the popup. Clicking a row or pressing Enter on a highlighted
choice sends a replacement through `on_input`. The caret moves to the end.
With no highlight, Enter uses the field's normal submit behavior. Escape
dismisses, and Tab dismisses and moves on. Secure, read-only and disabled
fields suppress completions. The app supplies the list each time it builds
the view and handles any remote lookup or cancellation.

The multiline editor wraps words and grows from three to eight visible
lines by default, then scrolls. Use `.lines(2..=5)` to change the bounds or
`.lines(4..=4)` for a fixed height. Keep the content in the model and call
`content.perform(action)` even for selection, cursor movement and scrolling.

Both editors support `.character_counter(limit)`. The counter measures
Unicode grapheme clusters, so a letter with a combining accent counts once.
Each newline counts once. The limit is advisory. Overflow uses error colors
and preserves the whole value. The application can use `.error(message)`
to replace supporting text with instructions for fixing the value.

## Baseline and Expressive layouts

Free constructors default to `Recipe::Baseline`. Use
`.recipe(Recipe::Expressive)` on an individual builder or the
[widget factory](THEMING.md#component-recipes). A select shares the field
frame and keeps its own menu navigation, disabled choices and type-ahead.
It never opens an IME. Both layouts support filled and outlined variants.

Each `select` collects its options when the view is built. Opening indexes
enabled labels for type-ahead. The popup mounts visible rows plus a small
buffer. Closing releases its rows and search index after the exit animation.
Editable suggestions use the same window and filter the supplied list.

Keep the order stable to preserve keyboard focus and scrolling. A held
choice is cancelled when a different label replaces it. Supply
`.option_key(|value| value.id)` if values can change while their labels
stay the same. Each returned key must have a unique, stable string form.
Without keys a repeated label is ambiguous, so rebuilding drops that row's
interaction state. The same rules apply to `MenuItem::key` and
`ToolbarAction::key`, including actions in a toolbar overflow menu.
See the [select measurements](PERFORMANCE.md#select-popups).

The Expressive frame uses a 56px minimum height at the default text scale.
The label moves inside the field, leaving the outlined border intact. Filled
fields use the surface container color with no underline. An error changes
the filled container to the error container color. Supporting text and the
counter start 2px below the frame with 16px side insets. The frame and
supporting text grow with [theme typography](THEMING.md).

Populated editable Expressive single-line fields show a clear button.
It sends an empty string and returns focus to the editor. Use
`.clear_button(false)` to hide it. An error icon takes priority over Clear,
and a custom trailing slot takes priority over both. Use `.trailing_action`
for an interactive icon with its own Tab stop and 48px Expressive target.

## Source choices and limits

The June 2026 [overview](https://m3.material.io/components/text-fields/overview)
describes fully rounded fields. This implementation uses the explicit 16dp
corner radius from the [measurement table](https://m3.material.io/components/text-fields/specs)
via the large shape role. Logical pixels stand in for dp. Read-only fields
and keyboard-focused select triggers retain a 2px focus outline because they
have no insertion caret. Keep labels short and give long text a multiline
editor as described in the [guidelines](https://m3.material.io/components/text-fields/guidelines).

The regression suite uses synthetic keyboard, clipboard, touch and IME
events. Native accessibility, right-to-left layout and platform input
method integration still require [separate validation](LIMITATIONS.md).
