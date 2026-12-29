# Documentation

Start with [getting started](GETTING_STARTED.md) to choose between the
[published beta.6 API](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/)
and this checkout. See [upgrading from beta.6](../CHANGELOG.md#upgrading-from-beta6)
for the new enum variant and behavior changes.

## Using the library

| Guide | What you will find |
| --- | --- |
| [Getting started](GETTING_STARTED.md) | Dependencies, a complete application, rendering and keyboard setup |
| [Material 3 and Expressive comparison](COMPONENTS.md) | December 29, 2026 review of supported families, sources and remaining gaps |
| [Cookbook](COOKBOOK.md) | Composed controls, navigation, dialogs, sheets and feedback |
| [Theming and native widgets](THEMING.md) | Semantic colors, typography, surfaces and theme adapters |
| [Fields and selects](FIELDS.md) | Editing, counters, suggestions, read-only values and layout choices |
| [Icons and Material Symbols](ICONS.md) | Optional official SVGs, typed names, fixed axis defaults and selected navigation artwork |
| [Expressive actions and motion](EXPRESSIVE.md) | Theme defaults, spring schemes, action recipes and reference pins |
| [Gallery and sample apps](GALLERY.md) | Run and explore the gallery or independent consumer |
| [Support and limitations](LIMITATIONS.md) | Platform, accessibility, localization and fidelity boundaries |

Build the API reference with `cargo doc --open --no-deps`. Its homepage has direct
component links; the `guide` module includes getting started, the cookbook and
theming. The examples remain compiled doctests. These guides are included in
the distributable and work in locally generated rustdoc without a hosted repository.

## Development and release

- [Contributing and validation commands](CONTRIBUTING.md)
- [Modernization checklist and compatibility review](MODERNIZATION.md)
- [Rendering and menu performance](PERFORMANCE.md)
- [Visual regression tests](VISUAL_TESTS.md)
- [Executable component documentation](DOC_MEDIA.md)
- [Historical validation findings and measurements](VALIDATION.md)
- [Desktop beta integration checks](BETA_READINESS.md)
- [Release process](RELEASING.md)
- [Release notes and compatibility](../CHANGELOG.md)
- [Architecture](ARCHITECTURE.md), [roadmap](ROADMAP.md), and [references/licensing](REFERENCES.md)

## Detailed design notes

These record implementation decisions and historical milestones. Use the
[component comparison](COMPONENTS.md) for current coverage.

| Topic | Notes |
| --- | --- |
| Fidelity and scope | [Component audit](FIDELITY.md), [MUI/M3 comparison](MATERIAL_AUDIT.md), [catalog completion](COMPLETION.md) |
| Input and workflows | [Values and progress](VALUES.md), [search and filtering](SEARCH.md), [workflow controls](WORKFLOWS.md) |
| Navigation and overlays | [Navigation](NAVIGATION.md), [sheets and FABs](SHEETS.md), [desktop behavior](DESKTOP.md) |
| Composition and accessibility | [Surface/renderer composition](COMPOSITION.md), [screen-reader feasibility](ACCESSIBILITY.md) |
| Motion | [Interaction motion](MOTION_POLISH.md), [loading and wavy progress](LOADING_PROGRESS.md) |
| Desktop milestones | [Completion](DESKTOP_COMPLETION.md), [variants](DESKTOP_VARIANTS.md), [fidelity](DESKTOP_FIDELITY.md), [baseline](BASELINE_COMPLETION.md), [finish](DESKTOP_FINISH.md) |
