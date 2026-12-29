# Component cookbook

Recipes for application-owned values, messages, and composed Material controls.
`cargo test --doc` compiles these recipes against this source revision.
For the published crate, use the [beta.6 cookbook](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/guide/cookbook/).

- [Value controls and progress](#value-controls-and-progress)
- [Centered and range sliders](#centered-and-range-sliders)
- [Scroll fields and time entry](#scroll-fields-and-time-entry)
- [Editing a form](#editing-a-form)
- [Sheets and primary actions](#sheets-and-primary-actions)
- [Expressive workspace actions](#expressive-workspace-actions)
- [Navigation and lists](#navigation-and-list-composition)
- [Dialogs](#a-settings-dialog-with-fixed-actions)
- [Typography and checkboxes](#typography-and-checkbox-states)
- [Menus, choices and hints](#menus-choices-and-hints)
- [Snackbar feedback](#snackbar-feedback)
- [Component composition](#component-composition)
- [Desktop overlays](#desktop-overlays)

## Value controls and progress

See Search and filtering (`docs/SEARCH.md` in the source checkout) for the search/chip/range APIs,
interaction details, animation timings and current scope.

```rust
use iced_m3::{Element, search_bar, list, list_item, filter_chip, range_slider};
use iced::widget::column;

#[derive(Clone)]
enum Message { Open, Close, Query(String), Result, Shared, Age((f32, f32)) }

fn filters(query: &str, open: bool, shared: bool, age: (f32, f32)) -> Element<'static, Message> {
    column![
        search_bar("Search files", query).open(open)
            .on_open(Message::Open).on_close(Message::Close).on_input(Message::Query)
            .results(list([list_item("Design notes").on_press(Message::Result).into()])),
        filter_chip("Shared", shared).on_press(Message::Shared),
        range_slider(0.0..=30.0, age).step(1.0).labeled(true).on_change(Message::Age),
    ].spacing(16).into()
}
```

```rust
use iced::{Length, widget::column};
use iced_m3::{Element, Segment, SegmentSelection, slider,
    segmented_buttons, linear_progress, circular_progress};

#[derive(Clone)]
enum Message { Format(SegmentSelection<u8>), Quality(f32), QualityCommitted }

fn controls(format: u8, quality: f32, progress: Option<f32>) -> Element<'static, Message> {
    column![
        segmented_buttons([
            Segment::new(0, "PNG"), Segment::new(1, "JPEG"),
        ], SegmentSelection::Single(Some(format)))
            .width(Length::Fill).on_change(Message::Format),
        slider(0.0..=100.0, quality).step(5.0).ticks(true).labeled(true)
            .on_change(Message::Quality).on_release(Message::QualityCommitted),
        linear_progress(progress.unwrap_or(0.0)).indeterminate(progress.is_none()),
        circular_progress(progress.unwrap_or(0.0)).indeterminate(progress.is_none()),
    ].spacing(16).into()
}
```

Store callback values in your application and rebuild the view. Use
`SegmentSelection::Multiple(vec![...])` for independently toggled segments; its
callback reports the new complete selection. Item values should be unique.
At the default text scale, labeled baseline sliders reserve 32px above their
48px interaction area. Focus or drag shows both range values, separating
nearby labels as needed. Measured progress uses a critically damped spring and finishes
the current loading sequence when switching from indeterminate mode. See the
value controls milestone (`docs/VALUES.md` in the source checkout) for timing, validation and scope.

Use `.wavy(true)` on either progress builder for the Expressive profile. Linear
waves reserve 10px by default (4px stroke plus wave height); circular waves keep
their allocated diameter and show the inactive track while loading. Optional
`.wave_amplitude(...)`, `.wavelength(...)` and `.wave_speed(...)` customize the
effect. `loading_indicator().contained(true)` uses the canonical seven-shape
morph sequence. Pause, reduced motion and modal-background animation are covered
by timed tests. Details and examples (`docs/LOADING_PROGRESS.md` in the source checkout).

## Centered and range sliders

The Expressive recipe narrows the active handle and shows its label on press
or keyboard focus. Use a symmetric domain to center zero and reserve height
when using a vertical track. Put related controls in one focus scope.

```rust
use iced::widget::row;
use iced_m3::{Element, Recipe, SliderSize, Theme, focus};

#[derive(Clone)]
enum Message { Balance(f32), Band((f32, f32)) }

fn mixer(theme: &Theme, balance: f32, band: (f32, f32)) -> Element<'static, Message> {
    let controls = theme.widgets().recipe(Recipe::Expressive);
    focus::scope(row![
        controls.slider(-1.0..=1.0, balance).centered(true)
            .vertical(true).height(200).on_change(Message::Balance),
        controls.range_slider(0.0..=100.0, band).size(SliderSize::Small)
            .step(10.0).ticks(true).labeled(true).on_change(Message::Band),
    ].spacing(16))
}
```

## Scroll fields and time entry

This meeting editor combines looping hours and minutes with a finite list
of durations. The numeric view keeps incomplete drafts separate from the
selected time. Mount the view inside your application's `focus::scope`.

```rust
use iced_m3::{Element, Time, TypeScale, scroll_field, scroll_time_picker, typography};

#[derive(Clone)]
enum Message {
    Time(Time),
    Duration(u8),
    ToggleEntry,
    Hour(String),
    Minute(String),
    Period(bool),
}

fn meeting(
    time: Time, minutes: u8, typing: bool, hour: &str, minute: &str, pm: bool,
) -> Element<'static, Message> {
    iced::widget::column![
        typography("Start time", TypeScale::LabelLarge),
        scroll_time_picker(time)
            .on_change(Message::Time)
            .input_mode(typing)
            .on_toggle_input(Message::ToggleEntry)
            .hour_input(hour, Message::Hour)
            .minute_input(minute, Message::Minute)
            .input_period(pm, Message::Period),
        typography("Duration in minutes", TypeScale::LabelLarge),
        scroll_field((15..=90).step_by(15), minutes).on_change(Message::Duration),
    ].spacing(8).into()
}
```

When entering numeric mode, initialize the drafts from `time.hour12()`,
`time.minute()` and `time.is_pm()`. Handle the three draft messages as edits.
On `Message::Time`, store the time, synchronize the drafts and leave numeric
mode. In 24-hour mode use `.format24(true)` and initialize from `time.hour()`.
For a dial, use `time_picker(time, part)` with `.on_part(...)` in the same
position and keep the same draft handlers.

## Editing a form

Keep the single-line value and multiline editor in the application. Pass every
editor action to `perform`, including cursor, selection and scroll changes.
The counter gives feedback without truncating the text. Enforce any hard
limits in your own validation.

```rust
use iced::widget::{column, text_editor};
use iced_m3::{Element, Recipe, Theme, focus};

#[derive(Default)]
struct Form {
    city: String,
    notes: text_editor::Content,
}

#[derive(Clone)]
enum Message { City(String), Edit(text_editor::Action) }

impl Form {
    fn update(&mut self, message: Message) {
        match message {
            Message::City(city) => self.city = city,
            Message::Edit(action) => self.notes.perform(action),
        }
    }

    fn view(&self, theme: &Theme) -> Element<'_, Message> {
        let fields = theme.widgets().recipe(Recipe::Expressive);
        focus::scope(column![
            fields.text_field("Project ID", "M3-2048").read_only(true),
            fields.text_field("Location", &self.city)
                .suggestions(["Seattle", "Portland", "Boston"])
                .character_counter(24).on_input(Message::City),
            fields.text_area("Notes", &self.notes).lines(2..=5)
                .character_counter(120).on_action(Message::Edit),
        ].spacing(20))
    }
}
```

Arrow keys move through suggestions. Enter accepts a highlighted choice.
Escape closes the popup, and Tab continues through the form. Use `select`
when only listed options are valid. For a fixed-height editor, use a range
such as `.lines(4..=4)`.

## Sheets and primary actions

```rust
use iced::{Length, widget::{column, svg::Handle}};
use iced_m3::{Element, Theme, TypeScale, button, extended_fab, icon,
    sheet, side_sheet, text_field, typography};

#[derive(Clone)]
enum Message { OpenDetails, CloseDetails, Note(String), NewWorkspace }

fn workspace<'a>(open: bool, note: &'a str, add_svg: Handle)
    -> Element<'a, Message>
{
    let background = column![
        button("File details").on_press(Message::OpenDetails),
        extended_fab(icon(add_svg), "New workspace").on_press(Message::NewWorkspace),
    ].spacing(24).width(Length::Fill).height(Length::Fill);
    sheet::host(background, side_sheet(column![
        typography("File details", TypeScale::HeadlineSmall),
        text_field("Note", note).on_input(Message::Note),
        button("Close").on_press(Message::CloseDetails),
    ].spacing(24)).open(open).on_dismiss(Message::CloseDetails))
}
```

Keep `sheet::host` and its content present while closed. Set `.open(false)` so
the exit can finish. Standard side sheets reserve space for the panel and keep
the background interactive. `.modal()` adds a scrim and blocks background input
until the exit ends. Bottom sheets start modal. Use `.standard()` to reserve
vertical space while keeping the background interactive. Place an enclosing
dialog host outside the sheet host, and snackbars inside it to pause their
timers while modal.

For a resizable bottom sheet, store each `Height` value in application state and
pass it back to `.height(...)` on the next view. A click on the handle or
Enter or Space while focused cycles the available heights. A drag snaps to
the nearest stop on release. Keep a separate close action available.

```rust
use iced_m3::{Element, bottom_sheet, button, sheet};

#[derive(Clone)]
enum Message { Open, Close, Height(f32) }

fn details(open: bool, height: f32) -> Element<'static, Message> {
    let panel = bottom_sheet(button("Close").on_press(Message::Close))
        .open(open).detached(true).height(height)
        .on_height(Message::Height).snap_points([240., 480., 720.])
        .on_dismiss(Message::Close);
    let page = iced::widget::container(button("Details").on_press(Message::Open));
    sheet::host(page, panel)
}
```

Use `icon(svg_handle)` with centered artwork in a square SVG view box. Supply
24px artwork for small, regular and baseline extended FABs, 28px for medium
and 36px for large. Custom widgets remain
supported, but the FAB centers the supplied layout box without scaling the artwork
or adjusting its optical alignment. Text glyphs such as `text("+")` can look
off-center because of their font baseline and line height. The app owns placement,
including any floating stack.
See sheet and FAB behavior, tokens, and limits (`docs/SHEETS.md` in the source checkout).

## Expressive workspace actions

Keep both parts of Save available to keyboard users. Place the most important
toolbar actions first so the others move into the menu on small windows.

```rust
use iced::widget::{column, svg::Handle};
use iced_m3::{Element, FabSize, MenuItem, Recipe, SplitButton, ToolbarAction,
    action_toolbar, extended_fab, focus, icon};

#[derive(Clone)]
enum Message { Create, Save, SaveCopy, Pin, Share }

fn actions(add: Handle, pin: Handle, share: Handle, pinned: bool, expanded: bool)
    -> Element<'static, Message>
{
    let size = FabSize::Medium;
    let create = extended_fab(icon(add).size(size.icon_size()), "Create")
        .size(size).recipe(Recipe::Expressive).accent(true)
        .extended(expanded).on_press(Message::Create);
    let save = SplitButton::new("Save", Message::Save,
        [MenuItem::new("Save a copy", Message::SaveCopy)]);
    let tools = action_toolbar([
        ToolbarAction::new("Pin", icon(pin), Message::Pin).selected(pinned),
        ToolbarAction::new("Share", icon(share), Message::Share),
    ]).floating(true).vibrant(true);
    focus::scope(column![create, save, tools].spacing(16))
}
```

## Navigation and list composition

```rust
use iced::{Length, widget::{column, row}};
use iced_m3::{Element, NavigationItem, Tab, TabVariant, app_bar, button,
    checkbox, list, list_item, navigation_rail, tabs};

#[derive(Clone)]
enum Message { Page(u8), Tab(u8), Read(bool), More }

fn screen(page: u8, tab: u8, read: bool, icons: [Element<'static, Message>; 2])
    -> Element<'static, Message>
{
    let [workspace, activity] = icons;
    row![
        navigation_rail([
            NavigationItem::new(1, "Workspace", workspace),
            NavigationItem::new(2, "Activity", activity).badge(3),
        ], Some(page)).on_select(Message::Page),
        column![
            app_bar("Workspace").action(button("More").on_press(Message::More)),
            tabs([Tab::new(1, "Overview"), Tab::new(2, "Files")], Some(tab))
                .variant(TabVariant::Secondary).on_select(Message::Tab),
            list([
                list_item("Design notes").supporting_text("Updated today")
                    .trailing(checkbox(read).on_toggle(Message::Read))
                    .on_press(Message::Read(!read)).into(),
            ]),
        ].width(Length::Fill),
    ].height(Length::Fill).into()
}
```

Tab and rail callbacks report the selected value, including a click on the current
value. The app chooses the displayed page; these components do not own a router.
Callbacks should construct messages without side effects. Use concise labels for
equal-width tabs, or `.scrollable(true)` for natural widths and horizontal overflow.
Programmatic selection does not automatically scroll a tab into view. Rail destinations scroll
between the header and footer. Use `NavigationLayout::for_recipe(width, recipe)`
and pass that recipe to your bar and rail to coordinate the breakpoints.

Use `NavigationItem::selected_icon(...)` to override the artwork for a selected
destination; otherwise the original icon is used in both states. This works in
bars and every rail layout, including selected disabled items. The optional
`material-symbols` feature provides official filled/unfilled pairs with typed
names; see `guide::icons` and `examples/material_symbols.rs` for a complete rail.

Tabs and lists are transparent by default and preserve their enclosing surface.
For an intentional tab fill, use `.background(color_or_gradient)` or
`.background_with(|theme| theme.colors.surface)`; the fill stays fixed while
labels scroll. Lists return a native container with its usual `.style(...)`
background override. See surface composition and examples (`docs/COMPOSITION.md` in the source checkout).

A list row without `on_press` is static and its children still work. Leading and
trailing controls receive input before the row; clicking a checkbox, menu or button
emits its action once. `.disabled(true)` blocks the entire row and cancels pending
child gestures. Also disable custom child widgets in your view for their own
disabled appearance. Size icons, avatars and images before passing them in. Lists
grow to fit wrapped text and compose with native scrollables; they are not virtualized.
See navigation design and scope (`docs/NAVIGATION.md` in the source checkout).

### Keep filters in sync across a menu and a list

One pair of booleans can drive both presentations. Toggle the relevant flag in
your update function and rebuild. The menu stays open until the user dismisses it.

```rust
use iced_m3::{Element, MenuItem, Recipe, Theme, segmented_list, surface};

#[derive(Clone)]
enum Message { Shared, Pinned }

fn filters(theme: &Theme, shared: bool, pinned: bool) -> Element<'static, Message> {
    let controls = theme.widgets().recipe(Recipe::Expressive);
    iced::widget::column![
        controls.menu("Filters", [
            MenuItem::new("Shared", Message::Shared).selected(shared),
            MenuItem::new("Pinned", Message::Pinned).selected(pinned),
        ]).vibrant(true).multi_select(true),
        surface(segmented_list([
            controls.list_item("Shared").selected(shared).on_press(Message::Shared),
            controls.list_item("Pinned").selected(pinned).on_press(Message::Pinned),
        ])),
    ].spacing(12).into()
}
```

## A settings dialog with fixed actions

Keep `modal` and its dialog content at the **root** of your view on every rebuild,
including when closed. Change the `open` flag to animate opening and closing while
preserving widget state. The overlay covers the whole window and blocks background
input until the exit animation finishes. A dialog first mounted open starts fully
visible; subsequent changes animate. Closing is an application message.

Give `dialog(...)` the body and `.actions(...)` the footer. The dialog scrolls the
body automatically, while Cancel and Save stay visible. `.max_height(600)` caps
the **whole panel**, including padding and actions; a smaller window lowers that
limit and a short form stays compact. You do not need an inner scrollable or a
manually calculated body height.

```rust
use iced::widget::{column, row};
use iced_m3::{button, text_field, ButtonVariant, dialog::{dialog, modal},
    typography, TypeScale, Element};

#[derive(Clone)]
enum Message { Name(String), Email(String), Note(String), Cancel, Confirm }

fn view<'a>(open: bool, name: &'a str, email: &'a str, note: &'a str) -> Element<'a, Message> {
    let background = typography("Workspace", TypeScale::Headline);
    modal(background,
        dialog(column![
            typography("Workspace settings", TypeScale::HeadlineSmall),
            typography("Changes apply to this workspace.", TypeScale::BodyMedium),
            text_field("Workspace name", name).on_input(Message::Name),
            text_field("Email address", email).on_input(Message::Email)
                .supporting_text("Used for workspace updates."),
            text_field("Optional note", note).on_input(Message::Note),
        ].spacing(24))
        .actions(row![
            button("Cancel").variant(ButtonVariant::Text).on_press(Message::Cancel),
            button("Save").variant(ButtonVariant::Text).on_press(Message::Confirm),
        ].spacing(8).wrap())
        .max_height(600)
        .on_dismiss(Message::Cancel)
        .dismiss_on_outside(false),
        open,
    )
}
```

The footer is aligned to the trailing edge with a 24px gap above it. Keep it
compact and use `.wrap()` so buttons can wrap in narrow windows. Only the body
reserves scrollbar space, keeping full-width fields clear of the scrollbar.
Keyboard traversal follows the body and then the actions; focusing a field below
the visible body scrolls it into view. The title in this example is part of the
scrolling body. For a full-window editor with a fixed header, use
`full_screen_dialog` and its `.action(...)` builder.

`.actions(...)` also applies the later action entrance fade automatically.
The standalone `dialog::actions(content)` helper only marks an inline region for
that animation; it does **not** make a fixed footer. Existing `dialog(content)`
compositions still scroll all their content together. If you intentionally embed
an independent scrollable, configure its scrollbar gutter yourself; the dialog's
gutter only protects the outer body scroller.

Use `dialog::stack` for multiple dialogs, keeping each entry mounted with its own
open flag. If the dialog displays optional application data, retain that data
through closing so its content remains available for the exit animation.

`dismiss_on_escape(false)` disables Escape independently. Missing `on_dismiss` means no implicit dismissal. Scrim dismissal requires a left press **and release** outside, so dragging from the dialog does not dismiss it. Input events are captured even when dismissal is disabled. Background raw-event subscriptions are still application code: if you use `iced::event::listen_raw`, respect captured events and your dialog-open state.

## Typography and checkbox states

Material helpers automatically register the bundled Roboto font once. Body and
headings use Regular (400); action labels and smaller titles use Medium (500).
Set `.default_font(iced_m3::fonts::REGULAR)` on your iced application to
match ordinary iced text widgets too. Override individual fonts with `.font(...)`;
text fields apply that override to their value, label and supporting text.

`TypeScale` provides Large, Medium and Small roles for Display, Headline, Title,
Body and Label. The original `Display`, `Headline`, `Title`, `Body`, `Label` and
`Supporting` names remain aliases. See [theming](https://github.com/tvolk131/iced-m3/blob/master/docs/THEMING.md#typography-and-surfaces)
for the full scale and how to customize it.
M3 tracking values are available through `TypeScale::tracking()`, but iced 0.14
cannot apply letter spacing through its native text/input APIs.

For group selection, use `.indeterminate(some_selected && !all_selected)` on a
checkbox. Use `.error(invalid)` for error styling. The application owns both the
checked and mixed values; `.on_toggle(...)` reports the new Boolean value on
release. Its label and padded target are clickable. Disabling cancels pending
presses and removes hover feedback. Selection motion uses
`theme.motion.checkbox_select`; hover/exit and ripple release fading use `short`,
and mixed-mark motion also uses `checkbox_select`. Fill/mark opacity fades over
`short / 3` (50ms by default). Checkbox and radio ripples expand from the center
over `ripple_expand` (450 ms by default), remain visible while held, then fade over
150 ms. Quick clicks retain feedback for at least half the expansion duration
before fading; their action message still arrives immediately on release.
The hover circle remains visible beneath the ripple while the pointer is over
the control; release fades the ripple back to that same hover appearance.

The helper returns this library's `Checkbox`, with label, sizing, font and callback
builders. Native iced `.style`, `.class` and `.icon` methods are not part of this
builder; a native iced checkbox can still use the Material theme's catalog.

## Menus, choices and hints

```rust
use iced::widget::column;
use iced_m3::{button, menu, radio_group, select, tooltip, Element,
    MenuItem, RadioOption, SelectOption};

#[derive(Clone)]
enum Message { Duplicate, Save, Delivery(u8), Access(u8) }

fn controls(delivery: u8, access: u8) -> Element<'static, Message> {
    column![
        menu("Workspace actions", [
            MenuItem::new("Duplicate", Message::Duplicate),
            MenuItem::separator(),
            MenuItem::new("Save", Message::Save),
        ]),
        radio_group([
            RadioOption::new(1, "Daily"),
            RadioOption::new(2, "Weekly"),
        ], Some(delivery)).on_select(Message::Delivery),
        select("Workspace access", [
            SelectOption::new(1, "Viewer"),
            SelectOption::new(2, "Editor"),
            SelectOption::new(3, "Owner (managed)").disabled(true),
        ], Some(access)).on_select(Message::Access),
        tooltip(button("Save").on_press(Message::Save), "Save these preferences"),
    ].spacing(16).into()
}
```

Radio and select messages report a value; update your model to display the new
selection. Clicking an already selected radio does nothing. Missing callbacks
disable these controls. Groups lay out vertically; individual radios compose in
ordinary rows. Selection callbacks should construct messages without side effects.

Menus open on release, scroll when tall, and flip/clamp near window edges. A
matching outside press/release, outside wheel, Escape or window deactivation
closes the menu. Outside dismissal captures the event. Use `.placement(...)`,
`.width(...)`, and `.max_height(...)` to adjust a menu; `Placement` is shared with
tooltips. `MenuItem` supports `.leading(passive_icon)`, `.shortcut("⌘D")`,
`.selected(...)`, `.destructive(...)` and `.disabled(...)`. Shortcut text is a
visual hint; the app owns the actual binding. `context_menu` preserves normal
interaction with its content and opens on right-click. `menu_button` takes
passive trigger content. `MenuItem::submenu(label, items)` creates cascading menus. Up/Down and Home/End move focus; Right/Enter/Space open a branch, and Left/Escape return to its parent. By default selecting a leaf closes the whole chain. See desktop behavior (`docs/DESKTOP.md` in the source checkout).

Tooltips accept `.delay(Duration)`, `.placement(Placement)` and `.disabled(bool)`.
They disappear on press, Escape or pointer exit; pressing still reaches the
wrapped control. A dismissed hint stays hidden until the pointer leaves. No
application subscription is needed for their delay.

## Snackbar feedback

```rust
use iced::{Length, widget::container};
use iced_m3::{Element, snackbar};

#[derive(Clone)]
enum Message { Undo, Dismiss(u64) }

fn view(notice_id: Option<u64>) -> Element<'static, Message> {
    let page = container("Workspace").width(Length::Fill).height(Length::Fill);
    let notice = notice_id.map(|id| snackbar("Workspace duplicated")
        .id(id)
        .action("Undo", Message::Undo)
        .on_dismiss(Message::Dismiss(id)));
    snackbar::host(page, notice)
}
```

Keep `snackbar::host` mounted. If the page uses `dialog::modal` or
`dialog::stack`, place the snackbar host inside it. Clear the current
notice on either message. The action and dismissal each hide the
bar and emit only their own message. Increment `.id(...)` for each notification,
including repeated identical text. The gallery checks the ID before clearing a
notice so an old dismissal cannot hide a newer one.

Undo stays available until the user activates it or the close button provided
by `.on_dismiss(...)`. Plain notices with a dismissal handler expire after four
seconds. Set `.duration(...)` to time an action explicitly or `.persistent()`
to turn off a timeout. Without a dismissal handler, notices persist.

Rebuilding preserves the time remaining. Modal coverage, hovering in the
active window and keyboard focus on the action in that window pause the timer.
The timer continues during window blur unless you set
`.pause_on_window_blur(true)`. The host schedules the countdown and animation.
The application owns queueing and replacement.

## Component composition

```rust
use iced::widget::row;
use iced_m3::{Button, ButtonVariant, Element, TypeScale, badge, checkbox, chip,
    divider, icon_button, surface, switch, typography, SurfaceVariant};

#[derive(Clone)]
enum Message { Add, Toggle(bool), Filter }

fn controls(add_icon: Element<'_, Message>) -> Element<'_, Message> {
surface(iced::widget::column![
    typography("Notifications", TypeScale::Title),
    switch(true).label("Show notifications").on_toggle(Message::Toggle),
    checkbox(false).label("Email me too").on_toggle(Message::Toggle),
    divider(),
    row![chip("Important", true).on_press(Message::Filter), badge(5)].spacing(8),
    icon_button(add_icon).on_press(Message::Add),
    Button::new(row![typography("+", TypeScale::Title), typography("Add item", TypeScale::Label)].spacing(8))
        .variant(ButtonVariant::Tonal).on_press(Message::Add),
].spacing(16)).variant(SurfaceVariant::Outlined).into()
}
```

Supply a square icon widget as `add_icon`. `icon(svg_handle)` is a passive 24px monochrome SVG widget that inherits its enclosing component's foreground, including disabled alpha; `.size(18)` or `.size(36)` changes its size. The gallery's vector example (`examples/gallery/icons.rs` in the source checkout) uses this shared renderer with cached SVG handles. Custom widgets can still be supplied; they should honor the inherited foreground's alpha. In iced 0.14, SVG tint affects RGB only, so custom SVG drawing must pass foreground alpha through SVG opacity as well.

## Desktop overlays

Cascading menus and full-screen dialogs share the keyboard and focus layer:

```rust
use iced_m3::{button, dialog, focus, full_screen_dialog, menu, MenuItem, Element, typography, TypeScale};
#[derive(Clone)]
enum Message { Pdf, Save, Close }

let actions = menu("Actions", [MenuItem::submenu("Export", [
    MenuItem::new("PDF", Message::Pdf),
])]);
let editor = full_screen_dialog("Workspace details", typography("Review before saving.", TypeScale::BodyLarge))
    .on_dismiss(Message::Close)
    .action(button("Save").on_press(Message::Save));
let open = true; // Application state; set false to animate closing.
let _: Element<'_, Message> = focus::scope(dialog::modal(actions, editor.into(), open));
```

A docked calendar retains month navigation across app updates and closes after
selection is complete. Keep this widget mounted and rebuild with the new values:

```rust
use iced_m3::{Date, DateSelection, date_picker, docked_date_picker, typography, TypeScale, Element};
#[derive(Clone)]
enum Message { Month(Date), Selection(DateSelection) }

let calendar = date_picker(Date::new(2026, 9, 1).unwrap(), DateSelection::Single(None))
    .on_month(Message::Month)
    .on_select(Message::Selection);
let _: Element<'_, Message> = docked_date_picker(typography("Choose date", TypeScale::LabelLarge), calendar);
```

`modal_navigation_rail(background, rail, open, on_dismiss)` provides a leading
modal rail. Keep the host mounted through closing, and handle destination
selection and dismissal in application state. Desktop behavior and limits (`docs/DESKTOP.md` in the source checkout)
includes keyboard commands, initial focus and the gallery walkthrough.

For animated dialog dismissal, retain the dialog in `dialog::modal(background,
dialog, open)` and set `open` to false. Snackbar hosts similarly retain an outgoing
notice with `.visible(false)`; passing `None` removes it immediately. See
motion and desktop interactions (`docs/MOTION_POLISH.md` in the source checkout) for timings and scope.
