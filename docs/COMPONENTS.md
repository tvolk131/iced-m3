# Component catalog

Every family below has an executable visual showcase in `guide::components`.
Run `cargo xtask doc-media build` for the illustrated reference; see
[visual documentation](DOC_MEDIA.md) for coverage, generation, and validation.

| Component | Public API | Behavior |
| --- | --- | --- |
| Buttons | `button(label)`, `Button::new(content)` | Filled, elevated, outlined, text, tonal; disabled, hover and pressed states; animated tonal release |
| Text fields | `text_field(label, value)`, `text_area(label, &content)` | [Baseline and Expressive fields](FIELDS.md) with native editing, read-only selection, secure entry, suggestions, growing or fixed-height notes and soft character limits |
| Dialogs | `dialog(content)`, `dialog::modal(background, dialog, open)`, `dialog::stack`, `full_screen_dialog` | Initial focus on the first enabled control, retained entrance/exit, nested focus restoration, scrim, Escape/outside dismissal and scrollable long content; `.actions(...)` pins a footer and `.max_height(...)` caps the panel |
| Typography | `typography(text, TypeScale)` | All 15 baseline M3 roles; bundled Roboto Regular/Medium; returns an iced `Text` |
| Surfaces/cards | `surface(content)`, `card(content)` | Filled, outlined, elevated; arbitrary children, width and padding; interactive cards support disabled/dragged states |
| Dividers | `divider()` | Semantic outline-variant role |
| Icon buttons | `icon_button(content)` | Circular 40px action; standard, outlined, filled and tonal colors; controlled toggle selection |
| Checkboxes | `checkbox(checked).label(...)` | Circular hover/press feedback; animated check/mixed marks; error and disabled states; 48px target |
| Switches | `switch(checked).label(...)` | 52×32 track; 40px hover halo around the thumb, pressed thumb growth and finite selection motion |
| Chips | `assist_chip`, `suggestion_chip`, `filter_chip`, `input_chip` | Four [baseline families](SEARCH.md#chips) and Expressive filter, input and people chips with independent menu and removal actions |
| Search | `search_bar(placeholder, query)`, `search_app_bar(search)` | [Divided or contained search](SEARCH.md#contained-search), independent actions, docked or full-window results, autofocus, clear/back/submit and outside/Escape dismissal |
| Radio buttons/groups | `radio(label, value, selected)`, `radio_group(options, selected)` | Controlled single selection; animated dot and circular hover/press feedback; disabled options |
| Menus/selects | `menu(label, items)`, `menu_button(content, items)`, `context_menu(content, items)`, `select(label, options, selected)` | Baseline and Expressive select fields, standard or vibrant grouped menus, cascading submenus, multiple selection, scrolling and keyboard navigation |
| Tooltips | `tooltip(content, hint)` | Plain text hint after 500ms; fits/flips within the window; does not intercept input |
| Snackbars | `snackbar(text)`, `snackbar::host(background, notice)` | Actions persist by default. With `on_dismiss`, actionable notices have a close button and plain notices time out after four seconds. See [timing options](COOKBOOK.md#snackbar-feedback) |
| Badges | `badge(count)`, `badge_dot()`, `badged(content, count)` | Count pill including `99+`; pass `None` to `badged` for a positioned dot |
| Tabs | `tabs(items, selected)` | Primary/secondary; icons, badges, disabled items, animated indicator and optional horizontal scrolling |
| Lists | `list(items)`, `list_item(headline)`, `segmented_list(rows)` | Supporting text, overlines, leading and trailing content, selectable grouped rows and independent child controls |
| App bar | `app_bar(title)` | Small, centered, medium and large bars with flexible titles, subtitles, controlled collapse, scrolled fill and optional shadow |
| Navigation rail | `navigation_rail(items, selected)` | 80 or 96px collapsed and 280px expanded, animated width, roving focus, scrolling and a modal host |
| Navigation bar/adaptive layout | `navigation_bar`, `adaptive_navigation` | [Adaptive layouts](NAVIGATION.md) with app-owned selection, baseline bar or 64px flexible bar with vertical and horizontal labels |
| Sliders | `slider(range, value)`, `range_slider(range, (lower, upper))` | Single or two-handle selection; continuous/stepped values, ticks/value bubble, hover/drag feedback, release callback and disabled states |
| Segmented buttons | `segmented_buttons(items, selection)` | Controlled single/multiple selection, optional icons replaced by checks, connected outlines and animated selection colors |
| Progress | `linear_progress(value)`, `circular_progress(value)` | Fractions in 0..=1, buffering, color cycles, indeterminate motion, wavy variants and pause; hidden indicators stop requesting frames |
| Loading | `loading_indicator()` | Canonical seven-shape morph sequence, optional container and explicit pause |
| Scroll fields | `scroll_field(options, selected)`, `ScrollFieldSize` | [Finite and looping lists](EXPRESSIVE.md#scroll-fields-and-time-pickers), snapping, keyboard, direct editing and text completion |
| Date/time pickers | `date_picker`, `docked_date_picker`, `date_input`, `time_picker`, `scroll_time_picker`, `time_input` | App-owned dates/times, single/range dates, calendar/text entry, 12/24-hour wheels, dial and validated numeric entry |
| Carousels | `carousel`, `lazy_carousel` | Fitted keylines, snapping and lazy construction of nearby items; durable item state belongs to the app |
| Action groups and hints | `button_group`, `split_button`, `SplitButton`, `toolbar`, `action_toolbar`, `fab_menu`, `FabMenu`, `rich_tooltip` | [Expressive actions](EXPRESSIVE.md#expressive-actions) with independent split targets, adaptive overflow and scrolling FAB menus |
| Sheets | `side_sheet(content)`, `bottom_sheet(content)`, `sheet::host(background, sheet)` | Standard/modal side and bottom sheets, optional bottom-sheet handle resizing; reversible entrance/exit motion, scrolling, configurable Escape/outside dismissal and modal input blocking |
| Floating action buttons | `fab(icon)`, `extended_fab(icon, label)` | 40/56/80/96px, extended label at 56/80/96px, accent and container colors, raised or lowered elevation and optional disabled treatment |

`Button::new` and icon buttons accept passive custom content such as an icon/text row. Interactive child controls are not supported inside a button. Icon buttons provide a centered 24×24px content area. The gallery uses small vector drawings that inherit the button foreground, including disabled/selected colors. The optional `material-symbols` feature supplies the complete pinned catalog of official Google SVGs with typed names; see the [icon guide](ICONS.md) for defaults, licensing and a navigation rail example. Custom SVGs remain supported. Text symbols can appear off-center because their font baseline and line height differ from their visible shape.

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
