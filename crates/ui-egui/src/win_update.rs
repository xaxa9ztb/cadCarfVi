//! Updating the Windows release copies in place: the installer (`.msi`) and the portable copy (`.zip`).
//!
//! craft-update installs an update only into a copy with an Authenticode signature, and this
//! edition's releases are not signed, so its update prompt can only open the release page. Here
//! the same release file is downloaded instead, checked against the release's `SHA256SUMS.txt`
//! (craft-update's `Http::download` refuses a file without a published checksum or with a wrong
//! one), and put in place once CADVie has closed:
//!
//! | Copy | Recognised by | After CADVie exits |
//! |---|---|---|
//! | Installer | its `App Paths` entry names this exe (HKLM: for everyone, HKCU: for this account) | the new MSI runs with Windows Installer's progress window, in the same context (everyone asks for permission), then CADVie starts again |
//! | Portable | `portable.txt` beside the exe | the new zip is unpacked over the folder (settings in `CADCraftData` stay), then CADVie starts again |
//!
//! A running exe can't be replaced on Windows, so a helper finishes the update: a copy of this
//! program in the update folder, started at the exit with [`FINISH_FLAG`]. It waits for CADVie to
//! exit, installs, records how it went ([`take_outcome`]) and starts CADVie again. A file that
//! CADVie downloads itself carries no Mark of the Web, so SmartScreen does not stop the new copy.
//!
//! Anything else (a build from source, another platform, a copy no record names) keeps the
//! release page.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use craft_update::http::Transfer;
use craft_update::{Arch, Asset, Http, Os, PackageKind, Platform, Release, Stop};

use crate::CadApp;
use crate::theme::Tokens;

/// The first argument of the update helper (see the module docs).
pub const FINISH_FLAG: &str = "--cadvie-finish-update";

/// The program the releases install and the helper starts again.
const EXE: &str = "cadcraft.exe";

/// The version this build runs.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Who a copy installed by the MSI is installed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// This account (`App Paths` under HKCU).
    PerUser,
    /// Everyone (`App Paths` under HKLM); Windows asks for permission to update it.
    PerMachine,
}

impl Scope {
    fn arg(self) -> &'static str {
        match self {
            Scope::PerUser => "user",
            Scope::PerMachine => "machine",
        }
    }

    fn from_arg(arg: &str) -> Option<Self> {
        match arg {
            "user" => Some(Scope::PerUser),
            "machine" => Some(Scope::PerMachine),
            _ => None,
        }
    }
}

/// How the running copy was installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// By the release MSI.
    Msi(Scope),
    /// From the release's portable zip.
    Portable,
}

impl Install {
    fn kind(self) -> PackageKind {
        match self {
            Install::Msi(_) => PackageKind::Msi,
            Install::Portable => PackageKind::PortableZip,
        }
    }
}

/// The running copy, when this module can update it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copy {
    pub install: Install,
    pub exe: PathBuf,
}

/// How the copy at `exe` was installed: portable when `portable.txt` sits beside it, else by the
/// MSI when exactly one `App Paths` entry (everyone's or this account's) names it. Windows paths
/// compare without case. A copy both entries name, or neither, is not one to update.
pub fn classify(exe: &Path, portable_marker: bool, machine: Option<&Path>, user: Option<&Path>) -> Option<Install> {
    if portable_marker {
        return Some(Install::Portable);
    }
    let names = |entry: Option<&Path>| entry.is_some_and(|entry| same_path(entry, exe));
    match (names(machine), names(user)) {
        (true, false) => Some(Install::Msi(Scope::PerMachine)),
        (false, true) => Some(Install::Msi(Scope::PerUser)),
        _ => None,
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_matches('"').eq_ignore_ascii_case(b.to_string_lossy().trim_matches('"'))
}

/// The value `reg query <key> /ve` printed: the text after its type on the line that has one.
/// The `(Default)` name before it is in the system's language, so it is not read.
fn reg_value(output: &str) -> Option<PathBuf> {
    output.lines().find_map(|line| {
        let (_, value) = line.split_once("REG_EXPAND_SZ").or_else(|| line.split_once("REG_SZ"))?;
        let value = value.trim().trim_matches('"');
        (!value.is_empty()).then(|| PathBuf::from(value))
    })
}

/// A build from source runs from Cargo's `target/<profile>` folder: never replaced.
fn is_build_folder(exe: &Path) -> bool {
    exe.ancestors().skip(1).take(3).any(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("target")))
}

/// The running copy, read once per process.
pub fn this_copy() -> Option<&'static Copy> {
    static THIS: std::sync::OnceLock<Option<Copy>> = std::sync::OnceLock::new();
    THIS.get_or_init(detect).as_ref()
}

/// Whether the running copy updates through this module.
pub fn supported() -> bool {
    this_copy().is_some()
}

fn detect() -> Option<Copy> {
    if !cfg!(windows) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    if !exe.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(EXE)) || is_build_folder(&exe) {
        return None;
    }
    let marker = exe.parent().is_some_and(|dir| dir.join("portable.txt").is_file());
    let install = classify(&exe, marker, app_path(Scope::PerMachine).as_deref(), app_path(Scope::PerUser).as_deref())?;
    Some(Copy { install, exe })
}

/// The exe the MSI's `App Paths` entry names, for everyone or for this account (Windows only:
/// elsewhere there is no `reg.exe` to ask).
fn app_path(scope: Scope) -> Option<PathBuf> {
    let hive = match scope {
        Scope::PerMachine => "HKLM",
        Scope::PerUser => "HKCU",
    };
    let key = format!(r"{hive}\Software\Microsoft\Windows\CurrentVersion\App Paths\{EXE}");
    let reg = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join("System32").join("reg.exe");
    let output = craft_update::process::capture(&reg.to_string_lossy(), &["query", &key, "/ve", "/reg:64"], std::time::Duration::from_secs(10))?;
    reg_value(&output)
}

/// Where downloads, the helper and the outcome record go: this account's temporary folder.
fn update_dir() -> PathBuf {
    std::env::temp_dir().join("CADVie-update")
}

/// The release file that updates `install`.
pub fn pick(release: &Release, install: Install) -> Result<Asset, String> {
    let stems: Vec<&str> = crate::UPDATE_APP.stems().collect();
    let arch = if cfg!(target_arch = "aarch64") { Arch::Arm64 } else { Arch::X64 };
    craft_update::pick_asset(release, &stems, Platform { os: Os::Windows, arch }, &[install.kind()])
        .map(|(asset, _)| asset.clone())
        .ok_or_else(|| format!("release {} has no {} for this computer", release.tag, install.kind().label()))
}

/// The published SHA-256 of `asset`: GitHub's, else the release's `SHA256SUMS.txt`. Without one
/// nothing is downloaded.
fn checksum(http: &Http, release: &Release, asset: &Asset) -> Result<String, String> {
    if let Some(sha) = &asset.sha256 {
        return Ok(sha.clone());
    }
    let sums = release.sums_asset().ok_or("the release publishes no checksums, so its file can't be verified")?;
    craft_update::install::check_download_link(&crate::UPDATE_APP, release, sums)?;
    let text = http.get_text(&sums.url)?.ok_or("the release's checksums could not be read")?;
    craft_update::release::parse_sha256sums(&text)
        .into_iter()
        .find(|(_, name)| *name == asset.name)
        .map(|(sha, _)| sha)
        .ok_or_else(|| format!("the release's checksums don't list {}", asset.name))
}

/// Downloads the file that updates `install` into `dir`, checked against its published checksum.
fn download(release: &Release, install: Install, dir: &Path, stop: &Stop, progress: &mut dyn FnMut(u64, u64)) -> Result<PathBuf, String> {
    let asset = pick(release, install)?;
    if !craft_update::release::valid_file_name(&asset.name) {
        return Err("the release has an unexpected file name".into());
    }
    craft_update::install::check_download_link(&crate::UPDATE_APP, release, &asset)?;
    let http = Http::new(&format!("CADVie/{VERSION}"))?;
    let sha = checksum(&http, release, &asset)?;
    let dest = dir.join(&asset.name);
    http.download(&asset.url, &dest, asset.size, &sha, stop, &mut |transfer| match transfer {
        Transfer::Bytes { done, total } | Transfer::Reconnecting { done, total } => progress(done, total),
    })?;
    Ok(dest)
}

/// What the helper does once CADVie has exited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Run this MSI in this context.
    Msi { msi: PathBuf, scope: Scope },
    /// Unpack this zip over the exe's folder.
    Portable { zip: PathBuf },
}

impl Step {
    fn file(&self) -> &Path {
        match self {
            Step::Msi { msi, .. } => msi,
            Step::Portable { zip } => zip,
        }
    }
}

/// The helper's work: wait for `pid`, do `step`, record `version`, start `exe`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub pid: u32,
    pub exe: PathBuf,
    pub version: String,
    pub step: Step,
}

/// The helper's arguments, [`FINISH_FLAG`] first.
pub fn helper_args(job: &Job) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![FINISH_FLAG.into(), job.pid.to_string().into(), job.exe.clone().into(), job.version.clone().into()];
    match &job.step {
        Step::Msi { msi, scope } => args.extend(["msi".into(), msi.clone().into(), scope.arg().into()]),
        Step::Portable { zip } => args.extend(["portable".into(), zip.clone().into()]),
    }
    args
}

/// Reads [`helper_args`] back.
pub fn parse_helper_args(args: &[OsString]) -> Option<Job> {
    let [flag, pid, exe, version, step @ ..] = args else { return None };
    if flag != FINISH_FLAG {
        return None;
    }
    let step = match step {
        [kind, msi, scope] if kind == "msi" => Step::Msi { msi: msi.into(), scope: Scope::from_arg(scope.to_str()?)? },
        [kind, zip] if kind == "portable" => Step::Portable { zip: zip.into() },
        _ => return None,
    };
    Some(Job { pid: pid.to_str()?.parse().ok()?, exe: exe.into(), version: version.to_str()?.to_owned(), step })
}

/// Accepts only CADVie's own update: the program to start again is `cadcraft.exe`, and the file to
/// install is one this module downloaded into `dir`.
pub fn check_job(job: &Job, dir: &Path) -> Result<(), String> {
    let refused = || "the update helper only finishes CADVie's own update".to_string();
    if !job.exe.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(EXE)) {
        return Err(refused());
    }
    let canonical = |p: &Path| p.canonicalize().map_err(|_| refused());
    let file = canonical(job.step.file())?;
    if file.parent() != Some(canonical(dir)?.as_path()) {
        return Err(refused());
    }
    Ok(())
}

/// How the last update went, as the helper records it for the next start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Installed this version.
    Updated(String),
    /// Not installed, for this reason; the previous copy is still in place.
    Failed(String),
}

impl Outcome {
    fn to_record(&self) -> String {
        match self {
            Outcome::Updated(version) => format!("updated\n{version}"),
            Outcome::Failed(reason) => format!("failed\n{reason}"),
        }
    }

    fn from_record(text: &str) -> Option<Self> {
        let (kind, rest) = text.split_once('\n')?;
        match kind {
            "updated" => Some(Outcome::Updated(rest.trim().to_owned())),
            "failed" => Some(Outcome::Failed(rest.trim().to_owned())),
            _ => None,
        }
    }
}

fn outcome_file(dir: &Path) -> PathBuf {
    dir.join("outcome.txt")
}

/// How the update before this start went, once: the record is removed as it is read.
pub fn take_outcome(dir: &Path) -> Option<Outcome> {
    let file = outcome_file(dir);
    let text = std::fs::read_to_string(&file).ok()?;
    let _ = std::fs::remove_file(&file);
    Outcome::from_record(&text)
}

/// Finishes an update when this program was started as the helper; `args` are its arguments
/// without the program name. `None` when they don't start with [`FINISH_FLAG`]. CADVie is started
/// again even when the step fails: the previous copy is still in place then.
pub fn finish_if_asked(args: &[OsString]) -> Option<Result<(), String>> {
    if args.first().is_none_or(|a| a != FINISH_FLAG) {
        return None;
    }
    let dir = update_dir();
    let Some(job) = parse_helper_args(args) else { return Some(Err("the update helper's arguments are incomplete".into())) };
    if let Err(e) = check_job(&job, &dir) {
        return Some(Err(e));
    }
    let done = if wait_for_exit(job.pid) { install(&job, &dir) } else { Err("CADVie was still running after two minutes, so the update wasn't installed".into()) };
    let outcome = match &done {
        Ok(()) => Outcome::Updated(job.version.clone()),
        Err(reason) => Outcome::Failed(reason.clone()),
    };
    let _ = std::fs::write(outcome_file(&dir), outcome.to_record());
    if done.is_ok() {
        let _ = std::fs::remove_file(job.step.file());
    }
    let exe = exe_after(&job);
    let started = start(&exe);
    Some(done.and(started))
}

#[cfg(windows)]
fn wait_for_exit(pid: u32) -> bool {
    craft_update::process::wait_for_exit(pid, std::time::Duration::from_secs(120))
}

#[cfg(not(windows))]
fn wait_for_exit(_pid: u32) -> bool {
    false
}

#[cfg(windows)]
fn install(job: &Job, dir: &Path) -> Result<(), String> {
    match &job.step {
        Step::Msi { msi, scope } => {
            let scope = match scope {
                Scope::PerUser => craft_update::msi_context::MsiScope::PerUser,
                Scope::PerMachine => craft_update::msi_context::MsiScope::PerMachine,
            };
            craft_update::install::windows::reinstall(msi, craft_update::msi_context::scope_arguments(scope), None)
        }
        Step::Portable { zip } => {
            let folder = job.exe.parent().ok_or("CADVie isn't in a folder")?;
            craft_update::portable::unpack_over(zip, &dir.join("staging"), folder, std::ffi::OsStr::new(EXE), &|file| {
                if file.is_file() { Ok(()) } else { Err(format!("{} is not a file", file.display())) }
            })
        }
    }
}

#[cfg(not(windows))]
fn install(_job: &Job, _dir: &Path) -> Result<(), String> {
    Err("CADVie updates itself only on Windows".into())
}

/// The program to start after the update: for an MSI copy the one its `App Paths` entry names
/// now, else the one that ran.
fn exe_after(job: &Job) -> PathBuf {
    if let Step::Msi { scope, .. } = &job.step
        && let Some(exe) = app_path(*scope).filter(|exe| exe.is_file())
    {
        return exe;
    }
    job.exe.clone()
}

fn start(exe: &Path) -> Result<(), String> {
    let mut command = std::process::Command::new(exe);
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    craft_update::process::spawn_detached(command).map_err(|e| format!("couldn't start {} again ({e})", exe.display()))
}

/// What the download thread reports.
#[derive(Default)]
struct Progress {
    done: u64,
    total: u64,
    result: Option<Result<PathBuf, String>>,
}

/// A download in progress.
struct Download {
    version: String,
    copy: Copy,
    progress: Arc<Mutex<Progress>>,
    stop: Arc<Stop>,
}

/// What the update window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shown {
    Downloading,
    /// Downloaded and checked; installs when CADVie closes.
    Ready,
    Failed(String),
    /// The update before this start.
    Outcome(Outcome),
}

/// An update downloaded and waiting for the exit.
#[derive(Debug)]
struct Pending {
    job: Job,
}

/// The update's state between frames.
#[derive(Default)]
pub struct State {
    download: Option<Download>,
    pending: Option<Pending>,
    shown: Option<Shown>,
    /// The download finished this frame: the app is asked to close.
    close_wanted: bool,
    /// The last outcome was read (once per run).
    outcome_read: bool,
}

impl State {
    /// Starts downloading `release` for `copy`. Returns `false` while one is already downloading or waiting.
    pub fn start(&mut self, release: &Release, copy: &Copy, ctx: &egui::Context) -> bool {
        if self.download.is_some() || self.pending.is_some() {
            self.shown = Some(if self.pending.is_some() { Shown::Ready } else { Shown::Downloading });
            return false;
        }
        let progress = Arc::new(Mutex::new(Progress::default()));
        let stop = Arc::new(Stop::default());
        let (release_c, install, thread_progress, thread_stop, ctx_c) = (release.clone(), copy.install, Arc::clone(&progress), Arc::clone(&stop), ctx.clone());
        let spawned = std::thread::Builder::new().name("cadvie-update".into()).spawn(move || {
            let dir = update_dir();
            let result = std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create {} ({e})", dir.display())).and_then(|()| {
                download(&release_c, install, &dir, &thread_stop, &mut |done, total| {
                    if let Ok(mut p) = thread_progress.lock() {
                        (p.done, p.total) = (done, total);
                    }
                    ctx_c.request_repaint();
                })
            });
            if let Ok(mut p) = thread_progress.lock() {
                p.result = Some(result);
            }
            ctx_c.request_repaint();
        });
        if let Err(e) = spawned {
            self.shown = Some(Shown::Failed(format!("couldn't start the download ({e})")));
            return false;
        }
        self.download = Some(Download { version: release.version_label(), copy: copy.clone(), progress, stop });
        self.shown = Some(Shown::Downloading);
        true
    }

    /// Collects the download thread's answer.
    fn tick(&mut self) {
        let Some(download) = &self.download else { return };
        let result = download.progress.lock().ok().and_then(|mut p| p.result.take());
        let Some(result) = result else { return };
        let Some(download) = self.download.take() else { return };
        match result {
            Ok(file) => {
                let step = match download.copy.install {
                    Install::Msi(scope) => Step::Msi { msi: file, scope },
                    Install::Portable => Step::Portable { zip: file },
                };
                let job = Job { pid: std::process::id(), exe: download.copy.exe.clone(), version: download.version, step };
                self.pending = Some(Pending { job });
                self.shown = Some(Shown::Ready);
                self.close_wanted = true;
            }
            // Cancel closed the window already.
            Err(e) if e == craft_update::protocol::CANCELLED => {}
            Err(e) => self.shown = Some(Shown::Failed(e)),
        }
    }

    /// Whether an update waits for CADVie to close.
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Starts the helper that installs the waiting update once CADVie has exited. Call it when the
    /// exit is certain; it runs once.
    pub fn start_pending(&mut self) {
        let Some(Pending { job }) = self.pending.take() else { return };
        if let Err(e) = spawn_helper(&job) {
            log::error!("CADVie update: {e}");
            let _ = std::fs::write(outcome_file(&update_dir()), Outcome::Failed(e).to_record());
        }
    }
}

impl Drop for State {
    /// An app that exits without `on_exit` still installs the update it was asked for.
    fn drop(&mut self) {
        self.start_pending();
    }
}

/// Copies this program into the update folder and starts it there as the helper: run from there,
/// it doesn't hold the exe the update replaces.
fn spawn_helper(job: &Job) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|e| format!("couldn't find this program ({e})"))?;
    let dir = update_dir().join("helper");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't prepare the update ({e})"))?;
    let helper = dir.join(EXE);
    std::fs::copy(&program, &helper).map_err(|e| format!("couldn't prepare the update ({e})"))?;
    let mut command = std::process::Command::new(&helper);
    command.args(helper_args(job));
    craft_update::process::spawn_detached(command).map_err(|e| format!("couldn't start the update ({e})"))
}

impl CadApp {
    /// Starts the waiting update's helper (the desktop host calls it in `on_exit`).
    pub fn start_pending_update(&mut self) {
        self.updates_rt.windows.start_pending();
    }
}

/// Starts updating to `release` when this copy updates through this module. Returns whether it did.
pub fn offer(app: &mut CadApp, release: Option<&Release>, ctx: &egui::Context) -> bool {
    let (Some(copy), Some(release)) = (app.updates_rt.windows_copy.clone(), release) else { return false };
    app.updates_rt.windows.start(release, &copy, ctx);
    true
}

/// One pass: collects the download, asks the app to close once it is ready, and draws the window.
/// Returns whether the app should close for the update.
pub fn show(app: &mut CadApp, ctx: &egui::Context) -> bool {
    let state = &mut app.updates_rt.windows;
    if !std::mem::replace(&mut state.outcome_read, true)
        && app.updates_rt.windows_copy.is_some()
        && let Some(outcome) = take_outcome(&update_dir())
    {
        state.shown = Some(Shown::Outcome(outcome));
    }
    state.tick();
    let close = std::mem::take(&mut state.close_wanted);
    // Save Changes is drawn below; the window steps aside for it.
    if app.closing.is_none() {
        window(app, ctx);
    }
    close
}

/// What the user chose in the window.
enum Choice {
    Cancel,
    Close,
    Restart,
    ReleasePage,
}

fn window(app: &mut CadApp, ctx: &egui::Context) {
    let Some(shown) = app.updates_rt.windows.shown.clone() else { return };
    let t = Tokens::get();
    let mut choice = None;
    let (done, total) = app.updates_rt.windows.download.as_ref().and_then(|d| d.progress.lock().ok().map(|p| (p.done, p.total))).unwrap_or((0, 0));
    let version = app.updates_rt.windows.download.as_ref().map(|d| d.version.clone()).or_else(|| app.updates_rt.windows.pending.as_ref().map(|p| p.job.version.clone())).unwrap_or_default();
    crate::modal::instant(ctx, egui::Id::unique("cc_windows_update")).show(ctx, |ui| {
        ui.set_width(420.0);
        let size = egui::vec2(110.0, 22.0);
        let accent = |ui: &mut egui::Ui, text: &str| ui.add(egui::Button::new(egui::RichText::new(text).color(t.text)).fill(t.accent).min_size(size)).clicked();
        match &shown {
            Shown::Downloading => {
                ui.label(egui::RichText::new(crate::tf!("Downloading CADVie {version}…", version = version)).strong());
                ui.add_space(6.0);
                let fraction = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                let mb = |bytes: u64| format!("{:.1}", bytes as f64 / 1_048_576.0);
                let text = if total > 0 { crate::tf!("{done} of {total} MB", done = mb(done), total = mb(total)) } else { crate::tf!("{done} MB", done = mb(done)) };
                ui.add(egui::ProgressBar::new(fraction).text(text));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(crate::tl!("The file is checked against the release's published checksum before it is installed.")).color(t.text_dim));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(crate::tl!("Cancel")).min_size(size)).clicked() {
                        choice = Some(Choice::Cancel);
                    }
                });
            }
            Shown::Ready => {
                ui.label(egui::RichText::new(crate::tf!("CADVie {version} is downloaded and checked.", version = version)).strong());
                ui.add_space(4.0);
                let how = match app.updates_rt.windows_copy.as_ref().map(|c| c.install) {
                    Some(Install::Msi(Scope::PerMachine)) => crate::tl!("CADVie closes, the installer updates it (Windows asks for permission), and CADVie opens again."),
                    Some(Install::Msi(Scope::PerUser)) => crate::tl!("CADVie closes, the installer updates it, and CADVie opens again."),
                    _ => crate::tl!("CADVie closes, the new files replace the ones in its folder (your settings stay), and CADVie opens again."),
                };
                ui.label(how);
                ui.label(egui::RichText::new(crate::tl!("If you close it later, the update installs then.")).color(t.text_dim));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if accent(ui, crate::tl!("Restart to Update")) {
                        choice = Some(Choice::Restart);
                    }
                    if ui.add(egui::Button::new(crate::tl!("Later")).min_size(size)).clicked() {
                        choice = Some(Choice::Close);
                    }
                });
            }
            Shown::Failed(reason) => {
                ui.label(egui::RichText::new(crate::tl!("The update could not be downloaded.")).strong());
                ui.add_space(4.0);
                ui.label(reason.as_str());
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(crate::tl!("Close")).min_size(size)).clicked() {
                        choice = Some(Choice::Close);
                    }
                    if ui.add(egui::Button::new(crate::tl!("Download Page")).min_size(size)).clicked() {
                        choice = Some(Choice::ReleasePage);
                    }
                });
            }
            Shown::Outcome(outcome) => {
                match outcome {
                    Outcome::Updated(v) => {
                        ui.label(egui::RichText::new(crate::tf!("CADVie updated to {version}.", version = v)).strong());
                    }
                    Outcome::Failed(reason) => {
                        ui.label(egui::RichText::new(crate::tl!("The update could not be installed. This copy was not changed.")).strong());
                        ui.add_space(4.0);
                        ui.label(reason.as_str());
                    }
                }
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(crate::tl!("Close")).min_size(size)).clicked() {
                        choice = Some(Choice::Close);
                    }
                    if matches!(outcome, Outcome::Failed(_)) && ui.add(egui::Button::new(crate::tl!("Download Page")).min_size(size)).clicked() {
                        choice = Some(Choice::ReleasePage);
                    }
                });
            }
        }
        if crate::framework::escape_pressed(ui.ctx()) {
            choice = Some(if shown == Shown::Downloading { Choice::Cancel } else { Choice::Close });
        }
    });
    let state = &mut app.updates_rt.windows;
    match choice {
        Some(Choice::Cancel) => {
            if let Some(download) = state.download.take() {
                download.stop.cancel();
            }
            state.shown = None;
        }
        Some(Choice::Close) => state.shown = None,
        Some(Choice::Restart) => {
            state.shown = None;
            state.close_wanted = true;
        }
        Some(Choice::ReleasePage) => {
            state.shown = None;
            ctx.open_url(egui::OpenUrl::new_tab(crate::UPDATE_APP.releases_url()));
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new empty folder for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cadvie-update-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn release(names: &[&str]) -> Release {
        Release {
            tag: "v0.22.0".into(),
            version: craft_update::parse_version("0.22.0"),
            assets: names
                .iter()
                .map(|n| Asset {
                    name: (*n).into(),
                    size: 10,
                    url: format!("https://github.com/xaxa9ztb/cadCarfVi/releases/download/v0.22.0/{n}"),
                    sha256: None,
                })
                .collect(),
            repo: "xaxa9ztb/cadCarfVi".into(),
            ..Release::default()
        }
    }

    /// The installer copy gets the MSI and the portable copy the zip, from a release that has both
    /// (and the checksum list).
    #[test]
    fn each_copy_gets_its_own_release_file() {
        let r = release(&["CADVie-0.22.0-windows-x64.msi", "CADVie-0.22.0-windows-x64-portable.zip", "SHA256SUMS.txt"]);
        assert!(pick(&r, Install::Msi(Scope::PerUser)).unwrap().name.ends_with(".msi"));
        assert!(pick(&r, Install::Portable).unwrap().name.ends_with("-portable.zip"));
        assert!(pick(&release(&["CADVie-0.22.0-windows-x64.msi"]), Install::Portable).is_err(), "no zip, no update");
    }

    /// The MSI copy keeps the context its registration names; one both contexts name is not guessed.
    #[test]
    fn a_copy_is_recognised_by_its_marker_or_one_registration() {
        let exe = Path::new(r"C:\Program Files\CADVie\cadcraft.exe");
        let other = Path::new(r"D:\Old\cadcraft.exe");
        let upper = Path::new(r"C:\PROGRAM FILES\CADVie\CADCRAFT.EXE");
        assert_eq!(classify(exe, true, Some(exe), None), Some(Install::Portable));
        assert_eq!(classify(exe, false, Some(upper), Some(other)), Some(Install::Msi(Scope::PerMachine)));
        assert_eq!(classify(exe, false, None, Some(exe)), Some(Install::Msi(Scope::PerUser)));
        assert_eq!(classify(exe, false, Some(exe), Some(exe)), None);
        assert_eq!(classify(exe, false, Some(other), None), None, "an unzipped copy without its marker");
    }

    #[test]
    fn reg_query_value_is_read_in_any_system_language() {
        let out = "\r\nHKEY_LOCAL_MACHINE\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\cadcraft.exe\r\n    (Mặc định)    REG_SZ    C:\\Program Files\\CADVie\\cadcraft.exe\r\n\r\n";
        assert_eq!(reg_value(out), Some(PathBuf::from(r"C:\Program Files\CADVie\cadcraft.exe")));
        assert_eq!(reg_value("    (Default)    REG_SZ    \r\n"), None);
    }

    #[test]
    fn a_build_from_source_is_not_replaced() {
        assert!(is_build_folder(Path::new("/src/cadcraft/target/release/cadcraft.exe")));
        assert!(is_build_folder(Path::new("/src/cadcraft/target/x86_64-pc-windows-msvc/release/cadcraft.exe")));
        assert!(!is_build_folder(Path::new("/Apps/CADVie/cadcraft.exe")));
    }

    /// The helper reads back what the app passes, and refuses a program or file not its own.
    #[test]
    fn the_helper_finishes_only_its_own_update() {
        let dir = scratch("helper");
        let zip = dir.join("CADVie-0.22.0-windows-x64-portable.zip");
        std::fs::write(&zip, b"zip").unwrap();
        let job = Job { pid: 42, exe: Path::new("CADVie").join("cadcraft.exe"), version: "0.22.0".into(), step: Step::Portable { zip: zip.clone() } };
        assert_eq!(parse_helper_args(&helper_args(&job)), Some(job.clone()));
        let msi = Job { step: Step::Msi { msi: zip.clone(), scope: Scope::PerMachine }, ..job.clone() };
        assert_eq!(parse_helper_args(&helper_args(&msi)), Some(msi));
        assert!(check_job(&job, &dir).is_ok());
        assert!(check_job(&Job { exe: Path::new("System32").join("cmd.exe"), ..job.clone() }, &dir).is_err());
        assert!(check_job(&job, &scratch("elsewhere")).is_err(), "a file outside the update folder");
        assert_eq!(finish_if_asked(&["--sample".into()]), None, "an ordinary start");
    }

    #[test]
    fn the_outcome_is_reported_once() {
        let dir = scratch("outcome");
        std::fs::write(outcome_file(&dir), Outcome::Failed("disk full".into()).to_record()).unwrap();
        assert_eq!(take_outcome(&dir), Some(Outcome::Failed("disk full".into())));
        assert_eq!(take_outcome(&dir), None);
    }
}
