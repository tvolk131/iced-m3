# Gallery and sample applications

Run these commands from the source checkout.

```sh
cargo run --locked --example gallery
```

The gallery is a small app with **Workspace, Activity and Settings** pages. Bottom navigation switches pages below 600px; an 80px rail appears from 600px and a 280px expanded rail from 1200px. Workspace includes Files, Components, Export and Schedule tabs, menus, tooltips and a working Duplicate/Undo flow. Activity has an unread filter and interactive list rows. Settings contains light/dark and accent controls, the editable form and selection controls. Open **More → Narrow view** to resize or **More → Review preferences** for the dialog. Changes are held in memory for the session.

**Workspace → Export** demonstrates segmented format/options selection, a stepped
quality slider, preparation and export progress, cancellation and a completion
snackbar. This is a four-second simulation; it does not create or modify files.
**Components → Values and progress** also demonstrates a continuous slider,
disabled steps and both progress shapes.
In **Components → Slider layouts**, switch between baseline and Expressive
while keeping the values. Move the intensity control to the minimum to see
its icon change sides. The vertical control adjusts the same value around 50%.
Tab through the range handles and use Space with an arrow for a larger step.

In **Components → Expressive fields**, type a meeting location, choose a
suggestion with the arrow keys or try the two extra-small square buttons.
Copy the read-only project ID, change access and add review notes. The editor
grows to five lines and shows an error past 120 characters. Toggle Shared,
select Avery or remove and restore the person chip.

In **Components → Scroll fields**, change the review time and choose a
duration in 15-minute increments. The time also appears under Schedule.
Tap a neighboring number, drag or scroll, or tap the center and type a value
followed by Enter. The keyboard icon opens both numeric drafts. Try an
invalid minute, then correct it and choose Apply. Switch to a 24-hour clock
or choose Show dial to compare the layouts.

**Workspace → Files** now opens editable file details: a standard side sheet on
wide windows and a detached modal bottom sheet below 900px. Notes survive closing and
reopening. **More → File details in modal sheet** demonstrates a modal side sheet
on wide windows. The floating **New workspace** action opens a naming dialog and
updates the gallery's session workspace. **Components → Floating action buttons**
shows the original sizes and colors.

In **Components → Expressive actions**, change the Create button's size and
hide its label. Try Save and its separate menu. Pin the workspace and resize
the window to move trailing tools into the overflow menu. Switch the toolbar
palette, then open the floating + menu. Scroll through its actions or use
arrow keys and Escape. The close button stays in place.

In **Workspace → Components → Navigation and search**, check **Use Expressive
navigation in the gallery**. Resize through 600, 840 and 1200px to compare
vertical and horizontal bar items, a collapsed rail and the expanded rail.
Drag the slider to collapse the sample title. The Filters menu stays open
while you change multiple selections. Its choices, the segmented rows and
the search entry all use the Files tab's query and filters. The star limits
results to pinned files. The separate settings button opens Settings.

**Workspace → Files** also supports search, recent queries, Shared/Pinned filters,
and a two-handle age range. Search expands into a docked panel or a full-window
view on narrow windows. Selecting a result opens its detail sheet. **Components →
Chips** demonstrates assist, suggestion, filter and removable input chips.

**Workspace → Schedule** demonstrates calendar and year selection, date ranges,
12/24-hour clock entry, text entry and validation. **Components → More ways to
work** demonstrates carousels, filled fields, elevated actions, switch icons,
button groups, split buttons, toolbars, rich hints and expandable FABs. It also
contains **Reduce motion** and **Increase contrast** controls. Bottom file-detail
sheets offer three snap heights, limited by window size. Drag the handle or
cycle heights with a click, Enter or Space. **Components → Interaction lab**
shows two icon buttons and a filter chip with 48px interaction targets.

**Components → Loading with expression** demonstrates canonical loading shapes
and wavy linear/circular progress, with loading/measured switching, pause and
optional wave travel. See [usage and reference timings](LOADING_PROGRESS.md).

```sh
cargo run --locked --example minimal
cargo run --locked --example gallery --no-default-features
```

See [renderer configuration and development profiles](GETTING_STARTED.md#rendering-and-development-builds).

The **More** menu now includes a full-screen workspace editor and a **Navigation**
submenu for rail expansion and modal navigation. **Schedule → Open calendar**
demonstrates a compact docked date picker with an integrated calendar/text toggle. Edited workspace drafts now show a nested discard confirmation. See [desktop behavior and variants](DESKTOP.md).

## Expressive comparison

`cargo run --release --example expressive` compares Standard and Expressive spring
schemes, reduced motion and light/dark themes. It includes five common/icon button
sizes, narrow/default/wide icon containers, round/square shapes, connected groups
and a retained dialog. Hold and release controls or reverse an animation early.
See [the API and remaining scope](EXPRESSIVE.md).

## Independent consumer app

The repository also contains **Northstar Studio**, a separate package with its own
manifest, lockfile and application model. It imports only public APIs and mixes
Material controls with native iced widgets and a generic application component.
Its editor supports validation, save/cancel, nested discard confirmation and native
popups. All changes stay in memory.

```sh
cargo run --locked --manifest-path consumers/desktop/Cargo.toml
cargo run --locked --manifest-path consumers/desktop/Cargo.toml --no-default-features
```

This fixture lives in the source checkout, outside the distributable crate. Its
tests also run against an extracted `.crate` archive. See [the integration and
release checks](BETA_READINESS.md).
