//! Download for Windows: the web build offers the desktop edition from this fork's releases, as
//! the installer (`.msi`) or the portable copy (`.zip`). The web build is published from the same
//! tag as the Windows release (`web-pages.yml` runs on `v*`), so the asset names carry this
//! build's version. `ui.download.msi` and `ui.download.zip` open the file in a new browser tab;
//! the menu bar button and the Start page act through them.

use serde_json::{Value, json};

/// The fork whose releases hold the Windows builds (the same one the desktop update check reads).
const REPO: &str = "xaxa9ztb/cadCarfVi";

/// Which Windows build to download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The installer: Start menu entry, file associations, uninstall from Settings.
    Installer,
    /// The portable copy: unzip and run, nothing is installed.
    Portable,
}

impl Kind {
    /// The kind's name in [`COMMANDS`].
    pub fn param(self) -> &'static str {
        match self {
            Kind::Installer => "msi",
            Kind::Portable => "zip",
        }
    }

    fn from_param(param: &str) -> Option<Self> {
        match param.trim().to_ascii_lowercase().as_str() {
            "msi" | "installer" | "install" => Some(Kind::Installer),
            "zip" | "portable" => Some(Kind::Portable),
            _ => None,
        }
    }

    /// The menu and Start page label (English key, translated where shown).
    pub fn label(self) -> &'static str {
        match self {
            Kind::Installer => "Installer (.msi)",
            Kind::Portable => "Portable (.zip)",
        }
    }
}

/// The release asset of `kind` for `version` (the file names `packaging/windows/package.ps1` writes and `windows-portable.yml` uploads).
pub fn asset_url(kind: Kind, version: &str) -> String {
    let file = match kind {
        Kind::Installer => format!("CADVie-{version}-windows-x64.msi"),
        Kind::Portable => format!("CADVie-{version}-windows-x64-portable.zip"),
    };
    format!("https://github.com/{REPO}/releases/download/v{version}/{file}")
}

/// The newest release's page, for other versions and the checksums.
pub fn releases_url() -> String {
    format!("https://github.com/{REPO}/releases/latest")
}

/// The commands, by id, with what each opens: Help ▸ Download for Windows and the menu bar button.
pub const COMMANDS: [(&str, &str); 3] = [("ui.download.msi", "msi"), ("ui.download.zip", "zip"), ("ui.download.releases", "releases")];

/// The URL `kind` (`msi`, `zip` or `releases`) opens.
fn url_for(kind: &str) -> Option<String> {
    if kind == "releases" {
        return Some(releases_url());
    }
    Kind::from_param(kind).map(|kind| asset_url(kind, env!("CARGO_PKG_VERSION")))
}

/// Run `ui.download.msi`, `ui.download.zip` or `ui.download.releases`: queue the page for the
/// next frame (the browser opens it in a new tab) and return its URL. `None` for other ids.
pub fn route(app: &mut crate::CadApp, id: &str) -> Option<Result<Value, String>> {
    let (_, kind) = COMMANDS.iter().find(|(command, _)| *command == id)?;
    let url = url_for(kind)?;
    app.ui.open_url = Some(url.clone());
    Some(Ok(json!({ "url": url })))
}

/// The menu bar's "Download for Windows" button and its choices. Returns the command picked.
pub fn bar_button(ui: &mut egui::Ui) -> Option<&'static str> {
    let mut picked = None;
    let title = ui.add(egui::Button::new(format!("⬇ {}", crate::tl!("Download for Windows"))));
    let title = title.on_hover_text(crate::tl!("Get the desktop edition: faster, works offline, opens files from your computer"));
    egui::Popup::menu(&title).show(|ui| {
        picked = choices(ui);
    });
    picked
}

/// The choices of the download menu (Help ▸ Download for Windows and the bar button).
fn choices(ui: &mut egui::Ui) -> Option<&'static str> {
    let mut picked = None;
    for kind in [Kind::Installer, Kind::Portable] {
        if ui.button(crate::i18n::t(kind.label())).clicked() {
            picked = command_of(kind.param());
        }
    }
    ui.separator();
    if ui.button(crate::tl!("All releases…")).clicked() {
        picked = command_of("releases");
    }
    picked
}

fn command_of(kind: &str) -> Option<&'static str> {
    COMMANDS.iter().find(|(_, k)| *k == kind).map(|(id, _)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guards the link against the file names the Windows release workflow uploads: a renamed
    /// asset or tag scheme makes the web build's download button a dead link.
    #[test]
    fn asset_urls_match_the_release_file_names() {
        let msi = asset_url(Kind::Installer, "1.2.3");
        let zip = asset_url(Kind::Portable, "1.2.3");
        assert!(msi.ends_with("/releases/download/v1.2.3/CADVie-1.2.3-windows-x64.msi"));
        assert!(zip.ends_with("/releases/download/v1.2.3/CADVie-1.2.3-windows-x64-portable.zip"));
        // The names the Windows packaging script writes (x64 is the architecture the release builds).
        let script = include_str!("../../../packaging/windows/package.ps1");
        assert!(script.contains("\"CADVie-$Version-windows-$Arch-portable.zip\""));
        assert!(script.contains("\"CADVie-$Version-windows-$Arch.msi\""));
    }

    /// The update check of an installed copy must still recognise the release files once they
    /// are named CADVie-…: a stem it doesn't know means it never offers the update.
    #[test]
    fn the_update_check_recognises_the_release_file_names() {
        let stems: Vec<&str> = crate::UPDATE_APP.stems().collect();
        for kind in [Kind::Installer, Kind::Portable] {
            let url = asset_url(kind, "1.2.3");
            let name = url.rsplit('/').next().unwrap_or_default();
            let parsed = craft_update::platform::parse_asset_name(name, &stems);
            assert_eq!(parsed.map(|a| (a.version, a.token)), Some(("1.2.3".to_string(), "windows-x64".to_string())), "{name}");
        }
    }
}
