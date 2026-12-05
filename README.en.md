<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.cadcraft.png" width="128" height="128" alt="CADVie icon: a white V drawn as two line segments with three yellow grip squares on a red grid tile">
</p>

<h1 align="center">CADVie</h1>

<p align="center"><b>A simple, lightweight, free and open-source CAD application for Vietnamese users.</b></p>

> [!IMPORTANT]
> **CADVie is a modified version of [CADCraft](https://github.com/storytold/cadcraft) by the ArtCraft
> team** (MIT OR Apache-2.0). It is a separate project: not an ArtCraft product, not made, sponsored or
> endorsed by the ArtCraft team, and not affiliated with Autodesk, Inc. The main README is in
> Vietnamese: [README.md](README.md).

## What CADVie adds

- Vietnamese interface by default, on the desktop and the web build (which embeds Be Vietnam Pro).
- A vertical tool strip with Export to PDF and a Vietnamese/English switch.
- A tabbed Ribbon (**Window ▸ Ribbon**).
- `PUBLISH`: choose Model and layouts, then one multi-page PDF or one PDF per layout.
- `BLOCKMANAGER` (`BMANAGER`): browse, edit, insert, select, delete, purge and write out blocks.
- Windows `.msi` installer and portable `.zip`, with an update check against CADVie's own releases.

## Download

Windows builds are on the [Releases](https://github.com/xaxa9ztb/cadCarfVi/releases) page:
`CADVie-<ver>-windows-x64.msi` (installer) and `CADVie-<ver>-windows-x64-portable.zip` (unzip and run
`cadcraft.exe`). The web version runs in the browser with nothing to install:
[xaxa9ztb.github.io/cadCarfVi](https://xaxa9ztb.github.io/cadCarfVi/). There are no prebuilt macOS,
Linux or FreeBSD builds; build from source.

> [!WARNING]
> **Unblock the ZIP before extracting it.** The files are not code-signed, so Windows marks them as
> downloaded from the Internet and may block the portable copy from running. Right-click the `.zip` ▸
> **Properties**, tick **Unblock** on the **General** tab, click **OK**, then extract. If you already
> extracted it, delete that folder, unblock the ZIP and extract again. SmartScreen may still warn on
> first run: choose **More info ▸ Run anyway**. If a work computer still blocks it, use the web
> version or ask your IT department.

Copies of 0.21.3 or earlier may not update themselves to newer releases, because the file names changed: download
the new version once by hand, and later updates are offered as usual.

## Build

Rust 1.95 or later:

```sh
git clone https://github.com/xaxa9ztb/cadCarfVi
cd cadCarfVi
cargo run --release -p cadcraft -- --sample
```

The crates, executables and settings folders keep their `cadcraft` / `CADCraft` names, so settings
and drawings from earlier versions carry over. Web build: `cd apps/cadcraft-web && trunk serve`.

<a id="fonts"></a>
## Fonts

CADVie uses the TrueType/OpenType fonts installed on the computer; no font files ship in this
repository. The built-in single-stroke font lacks some Vietnamese letters, which are drawn from an
installed font that has them. For uniform text, use a text style with a Vietnamese-capable TrueType
font (for example `style {"name":"VN","font":"Arial"}`) or set `FONTFALLBACK`. SHX fonts are not
read yet; set `FONTALT` to replace missing fonts.

## Licence and origin

The code is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
CADCraft's copyright notice (*Copyright (c) 2026 ArtCraft Team and the CADCraft contributors*), the
licence texts and [NOTICE](NOTICE) are kept, and NOTICE states that this is a modified version.
CADVie's own changes use the same licences.

The ArtCraft name, wordmark and logos are trademarks of the ArtCraft Team and are not covered by the
code licence ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)). As that file requires of
a modified version, CADVie ships no ArtCraft or CADCraft logo, uses its own name and its own icon
(drawn by [`packaging/cadvie-icon.py`](packaging/cadvie-icon.py), listed in
[ATTRIBUTION.md](ATTRIBUTION.md)), and names CADCraft and ArtCraft only in plain text to say where it
comes from.

AutoCAD is a trademark of Autodesk, Inc. CADVie is independent software, not affiliated with Autodesk.
