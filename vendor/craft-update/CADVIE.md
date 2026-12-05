# craft-update, patched for CADVie

A copy of `crates/update` from [storytold/craft-libs at 8678a116](https://github.com/storytold/craft-libs/tree/8678a11602697e0f2e39440dd3df2dc5d7d9a93e/crates/update)
(MIT OR Apache-2.0, see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`), used through
`[patch."https://github.com/storytold/craft-libs"]` in the workspace `Cargo.toml`. The crate's
`tests/` folder is left out; nothing else in `src/` and `assets/` differs from upstream except:

## The change

- `src/suite.rs`: the `CADCRAFT` entry's `developer` is `Mr Tung`. The update prompt and the
  Check for Updates window look the running app up by its host id (`cadcraft`) and show
  "by <developer>" under its name; upstream that is always `ArtCraft`, which this edition must not
  show (docs/brand/LICENSE-brand.txt). `crates/ui-egui/src/lib.rs` (`DEVELOPER`) holds the same name
  for the About window, and a test checks the two agree.
- `Cargo.toml`: workspace-inherited fields and dependencies are written out at the same versions,
  since this copy is outside the craft-libs workspace; the dev-dependencies and the test harness
  setting are dropped with `tests/`.

## Updating

When the workspace moves to another craft-libs `rev`, copy `crates/update` from that revision again
and reapply the change above, or drop this folder if upstream lets an app set its developer
through `craft_update::app::App` alone (the dialogs read the suite entry, not the app's).
