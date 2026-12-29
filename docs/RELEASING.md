# Release process

The latest published desktop beta is [`iced-m3` 0.1.0-beta.6](https://crates.io/crates/iced-m3/0.1.0-beta.6).
The [master branch](https://github.com/tvolk131/iced-m3) has [unreleased changes](../CHANGELOG.md#unreleased)
and can still carry the last published version in its manifests. Choose a new
version in a release PR. CI runs a publication dry run. Uploading and tagging
require explicit maintainer authorization.

See the [release notes and compatibility policy](../CHANGELOG.md),
[support boundaries](LIMITATIONS.md), [validation record](VALIDATION.md), and
[beta.5 validation](VALIDATION.md#rendering-performance-and-wave-defaults--2026-10-09).
Review the [current coverage and gaps](COMPONENTS.md) for the release notes.

## Prepare a release PR

1. Update both package versions and the exact companion dependency. Refresh
   the library and consumer lockfiles, changelog, release date, README install
   example, getting-started guide and versioned documentation links. Review
   the source-only notes in the embedded guides. Update `xtask/Cargo.lock` if
   tooling dependencies change. The unpublished tool keeps its version.
   Commit all intended source files. Leave generated media out of Git.
2. Review the `component-documentation` CI artifact, including motion/variants.
   CI generates images twice, checks exact asset membership and freshness,
   compiles the shown snippets, verifies the actual `.crate` documentation, and
   builds that archive on Linux with the docs.rs settings.
3. Merge the release PR to `master`. Wait for **all checks on the merged commit**,
   including `doc-media` and `packaged-docs-linux`, to pass. Successful checks on
   an earlier PR revision are insufficient.

## Optional Material Symbols companion

The optional `iced-m3-material-symbols` workspace member holds the typed catalog, cached SVG loader and complete
compressed Google asset bundle. Keep its version and the exact optional dependency
in iced-m3 consistent. Current stable Cargo packages and dry-runs the workspace
together, supporting the dependency before its first publication. CI uploads both
archives. Each archive retains a separate 9.8 MB compressed budget.

Extracted-archive tests verify the companion archive against the checksum in
iced-m3's packaged lockfile, then use a temporary path patch to consume that exact
extracted companion. The patch never enters either published archive. Documentation
freshness normalizes only the companion's added registry source/checksum in the
packaged lockfile; its version and all other locked dependencies remain hashed.

With explicit release authorization, publish the prepared **companion first**,
then publish iced-m3 from the prepared staging directory after the registry has
indexed the companion. Do not use `cargo publish --workspace` from the repository
root; the main crate must contain its generated documentation media.

## Prepare the merged candidate

From a clean, up-to-date checkout of that exact `master` commit:

```sh
git switch master
git pull --ff-only
cargo xtask prepare-release
cargo xtask check-package --source target/doc-media/stage --require-doc-media
```

The command refuses a dirty checkout, another branch, or a commit different
from local `origin/master`. It does not fetch Git refs or attest GitHub status;
verify the fresh remote state and CI yourself. See [tool prerequisites](DOC_MEDIA.md).
The staging step copies tracked package sources for both crates and adds
freshly rendered media. A direct `cargo package` in a working copy can also
include local files matched by manifest globs. Use the stage for the archive
check. These commands verify docs and doctests from the **extracted archive**
and run `cargo publish --dry-run`. Nothing is uploaded.

Review `target/doc/iced_m3/guide/components/index.html` and
`target/doc-media/release.json` (source commit, input hashes and archive checksum).
Do not edit the staged sources or generated assets. If source changes, repeat
preparation from the new merged, CI-approved commit. Retain the existing
independent consumer/platform checks in CI; headless checks do not certify
native accessibility, IME or platform scaling.

## Hosted documentation

Use a versioned URL like [the beta.6 API](https://docs.rs/iced-m3/0.1.0-beta.6/iced_m3/).
Check the new version after publication and a successful docs.rs build.
The metadata uses `x86_64-unknown-linux-gnu` and disables default features to
document the public API without the optional GPU backend, and enables
`material-symbols` to document the optional icon integration. Linux CI checks
that target/feature combination with rustdoc warnings denied. The metadata also
enables `iced_m3_doc_media`, which includes the prepared, self-contained media
fragments. No rendering or downloads are needed by the docs.rs build. Docs.rs runs its
own service/toolchain, so this is a preflight check rather than a hosted-build
guarantee.

## Publish and verify

With release authorization, recheck the exact commit, registry state and dry run,
then upload the prepared staging crate using the maintainer's crates.io credentials.
Do **not** publish directly from the repository root: generated media is absent
there. We intentionally rely on this documented workflow rather than a build-script
guard or a publish hook:

```sh
cargo xtask doc-media verify --root target/doc-media/stage
cargo publish --manifest-path target/doc-media/stage/Cargo.toml --locked --registry crates-io
```

Verify the registry version, its archived source revision, an independent
application using the registry dependency, and the hosted documentation. Then
create the matching `v<version>` Git tag and GitHub prerelease from that exact
commit. Keep later documentation changes separate from the released source.

## References

- [Cargo publication and dry runs](https://doc.rust-lang.org/cargo/commands/cargo-publish.html)
- [Cargo compatibility conventions](https://doc.rust-lang.org/cargo/reference/semver.html)
- [Docs.rs build metadata](https://docs.rs/about/metadata)
