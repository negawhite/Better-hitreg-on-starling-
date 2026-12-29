# Better hitreg Starling

Better Hitreg Starling is a client-side, cosmetic port inspired by BetterHitreg by Jass. It shows
a brief attack preview immediately when you target an entity, without waiting for the server.
Previews are not server-confirmed hits and never alter attack packets or damage.

Customize the feedback card and optional instant sound in **Options > Mods**. The sound is off by
default because it can overlap with the server's hit sound.

Build and check this native mod with `cargo sunrise-mod build` and `cargo sunrise-mod check`.

## Releases

Follow [Releasing](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/how-to/publish.md#releasing)
to register the repository and publish a version. `cargo sunrise-mod release patch` pushes the tag;
the generated `.github/workflows/sunrise-release.yml` calls Sunrise's shared workflow to build and
attest the source package. Commit `Cargo.lock` before releasing to keep the release's dependencies pinned.
