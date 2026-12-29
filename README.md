# Better hitreg Starling

Better Hitreg Starling is a client-side rebuild of BetterHitreg by Jass. It aims to make combat
feel more responsive by playing hit feedback as soon as you attack, without waiting for the
server. Currently in development: features and settings are not finished yet.

Build and check this native mod with `cargo sunrise-mod build` and `cargo sunrise-mod check`.

## Releases

Follow [Releasing](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/how-to/publish.md#releasing)
to register the repository and publish a version. `cargo sunrise-mod release patch` pushes the tag;
the generated `.github/workflows/sunrise-release.yml` calls Sunrise's shared workflow to build and
attest the source package. Commit `Cargo.lock` before releasing to keep the release's dependencies pinned.
