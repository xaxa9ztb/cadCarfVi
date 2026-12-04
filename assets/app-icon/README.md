# App icons (CADVie)

The CADVie icon is a red tile with a faint drafting grid, a white "V" drawn as two connected line
segments, and yellow grip squares on its three points, the way a selected line looks in a CAD
program. It is drawn from shapes by [`packaging/cadvie-icon.py`](../../packaging/cadvie-icon.py),
which is its source and writes every file here (needs Pillow):

```sh
python3 packaging/cadvie-icon.py
cargo xtask ico assets/app-icon/cadcraft.ico <the stable ico-*.png files it prints>
cargo xtask ico assets/app-icon/cadcraft-nightly.ico <the nightly ico-*.png files it prints>
```

File names still say `cadcraft`, so the build and packaging scripts that embed them need no change.

| File | Where it goes |
|---|---|
| `cadcraft-1024.png` | the full-bleed master |
| `cadcraft.ico` | `cadcraft.exe` resources and the MSI shortcuts (Windows) |
| `cadcraft.icns` | the macOS bundle |
| `cadcraft-macos-512.png` | the macOS window icon, on Apple's grid (47 px margin) |
| `cadcraft-256.png`, `cadcraft-64.png` | the window and About icon on Linux, and the AppImage/menu entry |
| `hicolor/<size>/apps/ai.storyteller.cadcraft.png` | the freedesktop icon theme, so docks and menus find the app by its id |

## Nightly

The Nightly channel uses the same drawing on a deeper red, so a nightly window is not mistaken for
the stable app: `cadcraft-nightly-1024.png`, `cadcraft-nightly.png` (256 px, Linux tar),
`cadcraft-nightly.ico` and `cadcraft-nightly.icns`. `nightly-provenance.json` records the colours.
Check the result at 16 px before replacing a file.
