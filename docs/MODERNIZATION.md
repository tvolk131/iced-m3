# Material 3 modernization

This is the implementation checklist for the December 2026 review. A checked
item describes the code in this revision. Each step goes through its own pull
request and CI before the next step starts.

## Foundations

- [x] **1. Fidelity fixes.** Stabilize connected button groups, add natural
  widths and size-dependent spacing, use fill for scrolled app bars, align tall
  list items from measured content, share state opacities and mark inactive
  slider endpoints. See [the fidelity notes](FIDELITY.md).
- [x] **2. Interaction targets and keyboard access.** Separate visual bounds
  from reserved hit areas, preserve compact layouts, check adjacent and nested
  actions, and make the bottom-sheet handle a 48-unit focusable control with
  click and keyboard snap cycling. Include a detached desktop sheet option.
  See [target sizing](THEMING.md#interaction-targets) and [sheets](SHEETS.md).
- [x] **3. Sliders.** Share single and range geometry, handle feedback, track
  gaps, stops, sizes, value labels, vertical orientation and centered values.
  Demonstrate explicit [baseline and Expressive layouts](VALUES.md#expressive-sliders).

**Step 3 checkpoint.** Keep the existing public slider types and constructors.
An explicit widget recipe wins in either builder order. Factory defaults apply
at construction, independently of theme motion and target size. Tests cover
both axes, clipped and scrolled targets, focus after separating handles,
interrupted and reduced motion, and double-size labels. The gallery switch
keeps the app's values across layout changes. Touch tests use simulated events.
Native accessibility and automatic RTL layout remain [open](LIMITATIONS.md).

## Component families

- [x] **4. Fields and chips.** Add [Expressive fields and selects](FIELDS.md),
  [filter, input and people chips](SEARCH.md#chips), and examples of
  extra-small button alternatives. Check single and multiline editing,
  selection, read-only values, counters and suggestions.
- [x] **5. Actions.** Coordinate [FAB and extended FAB sizes and colors](SHEETS.md#floating-actions),
  [FAB menus, split button states and toolbar overflow](EXPRESSIVE.md#expressive-actions).
- [x] **6. Navigation and collections.** Add [adaptive bars and rails](NAVIGATION.md), flexible
  app bars and search, segmented lists and vertical menu variants. Preserve
  keyboard and multi-selection behavior.

**Step 6 checkpoint.** Gallery references at 390, 720, 900 and 1220px cover
both bar orientations, both rail widths, light and dark colors and reduced
motion. Keyboard tests exercise resize, focus restoration in cascading menus
and repeated selection. The [search app bar](SEARCH.md#contained-search)
keeps inside and outside actions separate. Updated appearance grids share
the existing component pages and the 9.8 MB compressed package budget.

## New controls and release readiness

- [x] **7. Scroll fields and time picker.** Support wheel and keyboard input,
  snapping, direct entry and bounded or looping values. Add an inline scroll
  picker and [Expressive dial and numeric layouts](EXPRESSIVE.md#scroll-fields-and-time-pickers).
  Preserve the baseline dial and numeric defaults.
- [x] **8. Performance.** Build popup rows on demand. [Measure retained nodes,
  construction, first opening and painting](PERFORMANCE.md#select-popups)
  on software and GPU paths. Check focus, type-ahead, scrolling, dismissals
  and interrupted animations.
- [ ] **9. Public API and documentation.** Audit consistency and compatibility,
  refresh examples and release boundaries, and publish a dated coverage matrix
  with sources, intentional deviations and remaining gaps in the repository.

Checkpoint after step 9 — repeat the conformance review, test the downstream
consumer and verify the full workspace, visual references and staged docs.
Releases follow [the separate release process](RELEASING.md).

## Compatibility and evidence

Preserve existing constructors and compact layouts. Make new geometry explicit
where adopting it would reflow existing applications. Keep direct builder
overrides authoritative. `Theme::expressive()` continues to choose motion and
eligible action shape feedback. Update gallery examples and behavior tests with
each family, including [visual references](VISUAL_TESTS.md) for rendered changes.
Record deliberate desktop adaptations and any deferred work.

Compare against [Google's component guidance](https://m3.material.io/components)
(December 17, 2026 content revision) and the
[AndroidX Material 3 tokens](https://github.com/androidx/androidx/tree/bbf94b294788974f0712fe76f3ba0860da8a07cd/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens).
The pinned references catch rendering regressions. Source comparisons and
interaction tests establish the behavior those images are intended to show.
