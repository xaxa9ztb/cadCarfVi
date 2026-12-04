# craft-dwg, patched for the CADCraft web build

A copy of `crates/dwg` from [storytold/craft-libs at 8678a116](https://github.com/storytold/craft-libs/tree/8678a11602697e0f2e39440dd3df2dc5d7d9a93e/crates/dwg)
(MIT OR Apache-2.0, see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`), used through
`[patch."https://github.com/storytold/craft-libs"]` in the workspace `Cargo.toml`. `src/` is
unchanged except one sentence of the crate documentation in `src/lib.rs`.

## The change

- `Cargo.toml`: `acadrust` (the same unmodified storytold fork, 468b9d8e, MPL-2.0) and `log` are
  dependencies on wasm32 too; only aarch64 FreeBSD still leaves them out. Workspace-inherited
  fields are written out, since this copy is outside the craft-libs workspace.
- `build.rs`: `no_dwg_bridge` is set only on aarch64 FreeBSD, so the web build gets the real
  `dwg_to_dxf` / `dxf_to_dwg` instead of the "save as DXF" stubs.

`acadrust` builds for `wasm32-unknown-unknown` as is: it uses `web-time` for its clocks, gates
`memmap2` and `rayon` to native targets, and the bridge hands it bytes, never paths.

## Isolation on the web

The desktop app runs the third-party decoder in a child process (`worker.rs`), so a hostile file
that makes it abort costs only that open. A browser page can't start a process, so the web app
(`apps/cadcraft-web/src/main.rs`) calls `allow_in_process()`: the size limits still apply, but a
DWG that makes the decoder panic or run out of memory ends the page, because wasm32 can't catch a
panic. `docs/web-vi.md` tells users to save other drawings before opening a DWG they don't trust.

## Why a copy

The change belongs in storytold/craft-libs (an upstream PR to build the bridge for wasm32). This
Vietnamese edition can't wait for it; drop the patch and this folder once craft-libs builds the
bridge for the web at the revision the workspace uses.
