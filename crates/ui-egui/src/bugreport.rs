//! Help ▸ Report a Problem…: the user describes what went wrong, the app adds what a developer
//! needs (version, platform, recent log records and command history), and the user sends it as a
//! new issue on the project's GitHub page, or copies or saves it. There is no server: nothing
//! leaves the computer until the user presses Send, and the window shows the whole report first.
//!
//! The recent log records come from [`remember`], which the desktop logger and the web logger
//! ([`Tee`]) call for every record they write.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use egui::{RichText, vec2};
use serde_json::{Value, json};

use crate::CadApp;
use crate::theme::Tokens;

/// The project whose issue tracker receives reports.
pub const REPO: &str = "xaxa9ztb/cadCarfVi";
/// Log records kept in memory for a report.
const KEEP_RECORDS: usize = 200;
/// A kept record is cut to this many characters (a record can quote a whole file).
const MAX_RECORD_CHARS: usize = 600;
/// Command-line lines a report includes.
const HISTORY_LINES: usize = 40;
/// GitHub refuses longer new-issue addresses; the report body is shortened to fit.
const MAX_URL_BYTES: usize = 7_500;

static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static PLATFORM: Mutex<String> = Mutex::new(String::new());

/// Keep a formatted log record for the next report (the oldest go first).
pub fn remember(line: &str) {
    let line = line.trim_end();
    if line.is_empty() {
        return;
    }
    let line: String = if line.chars().count() > MAX_RECORD_CHARS {
        line.chars().take(MAX_RECORD_CHARS).chain("…".chars()).collect()
    } else {
        line.to_string()
    };
    let mut recent = RECENT.lock().unwrap_or_else(PoisonError::into_inner);
    if recent.len() >= KEEP_RECORDS {
        recent.pop_front();
    }
    recent.push_back(line);
}

/// The kept log records, oldest first.
pub fn recent_records() -> Vec<String> {
    RECENT.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect()
}

/// Say what the app runs on, where the operating system name alone says too little (the web
/// build passes the browser's user agent).
pub fn set_platform(text: &str) {
    *PLATFORM.lock().unwrap_or_else(PoisonError::into_inner) = text.trim().to_string();
}

fn platform() -> String {
    let set = PLATFORM.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if set.is_empty() { format!("{} {}", std::env::consts::OS, std::env::consts::ARCH) } else { set }
}

/// A logger that keeps every record it passes on for a report.
pub struct Tee<L>(pub L);

impl<L: log::Log> log::Log for Tee<L> {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        self.0.enabled(metadata)
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.0.enabled(record.metadata()) {
            remember(&format!("{:<5} {}: {}", record.level(), record.target(), record.args()));
        }
        self.0.log(record);
    }

    fn flush(&self) {
        self.0.flush();
    }
}

/// What the Report a Problem window holds between frames.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    /// What the user wrote.
    pub comment: String,
    /// Include the recent log records.
    pub include_log: bool,
    /// Include the recent command history.
    pub include_history: bool,
    /// An internal error the report is about (set when the report starts from its notice).
    pub error: Option<String>,
    /// What happened after the last button, shown under them.
    pub status: Option<String>,
}

impl Default for Draft {
    fn default() -> Self {
        Self { comment: String::new(), include_log: true, include_history: true, error: None, status: None }
    }
}

/// The facts a report is made of, gathered from the app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub app: String,
    pub version: String,
    pub platform: String,
    pub language: String,
    pub screen: String,
    pub drawings: usize,
    pub error: Option<String>,
    pub crash_report: Option<String>,
    pub history: Vec<String>,
    pub log: Vec<String>,
}

/// Gather the report's facts; what the draft leaves out is left empty.
pub fn facts(app: &CadApp, ctx: Option<&egui::Context>, draft: &Draft) -> Facts {
    let history = if draft.include_history {
        let log = &app.session.log;
        log[log.len().saturating_sub(HISTORY_LINES)..].to_vec()
    } else {
        Vec::new()
    };
    let screen = ctx.map(|c| {
        let r = c.content_rect();
        format!("{:.0}×{:.0} pt, scale {:.2}", r.width(), r.height(), c.pixels_per_point())
    });
    Facts {
        app: crate::os_window::drawn_name().to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: platform(),
        language: app.language().to_string(),
        screen: screen.unwrap_or_default(),
        drawings: app.session.docs.len(),
        error: draft.error.clone(),
        crash_report: if draft.include_log { crash_report() } else { None },
        history,
        log: if draft.include_log { recent_records() } else { Vec::new() },
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn crash_report() -> Option<String> {
    let path = crate::fault::last_report()?;
    std::fs::read_to_string(path).ok().map(|t| t.lines().take(60).collect::<Vec<_>>().join("\n"))
}

#[cfg(target_arch = "wasm32")]
fn crash_report() -> Option<String> {
    None
}

/// The report as Markdown (GitHub shows it formatted; it reads as plain text too). `log_lines`
/// caps the log records kept, newest kept, so the text can be shortened to fit an address.
pub fn render(comment: &str, f: &Facts, log_lines: usize) -> String {
    let mut s = String::new();
    s.push_str("### What happened\n\n");
    let comment = comment.trim();
    s.push_str(if comment.is_empty() { "(no description)" } else { comment });
    s.push_str("\n\n### System\n\n");
    s.push_str(&format!("- App: {} {}\n- Platform: {}\n- Language: {}\n", f.app, f.version, f.platform, f.language));
    if !f.screen.is_empty() {
        s.push_str(&format!("- Screen: {}\n", f.screen));
    }
    s.push_str(&format!("- Open drawings: {}\n", f.drawings));
    if let Some(e) = &f.error {
        s.push_str("\n### Internal error\n\n");
        s.push_str(&fenced(e));
    }
    if let Some(c) = &f.crash_report {
        s.push_str("\n### Crash report\n\n");
        s.push_str(&fenced(c));
    }
    if !f.history.is_empty() {
        s.push_str("\n### Recent command history\n\n");
        s.push_str(&fenced(&f.history.join("\n")));
    }
    if !f.log.is_empty() {
        let kept = &f.log[f.log.len().saturating_sub(log_lines)..];
        s.push_str("\n### Recent log\n\n");
        if kept.len() < f.log.len() {
            s.push_str(&format!("({} older records left out)\n\n", f.log.len() - kept.len()));
        }
        s.push_str(&fenced(&kept.join("\n")));
    }
    s
}

/// A fenced code block that the text inside can't close.
fn fenced(text: &str) -> String {
    let mut fence = "```".to_string();
    while text.contains(&fence) {
        fence.push('`');
    }
    format!("{fence}\n{}\n{fence}\n", text.trim_end())
}

/// The issue's title: the start of the comment, else a generic one.
pub fn title(comment: &str, error: Option<&str>) -> String {
    let first = comment.lines().map(str::trim).find(|l| !l.is_empty()).or(error).unwrap_or("Problem report");
    let short: String = first.chars().take(80).collect();
    format!("[Report] {short}")
}

/// The address of a new GitHub issue holding the report, and whether the report had to be
/// shortened to fit it (the full one then goes to the clipboard).
pub fn issue_url(comment: &str, f: &Facts) -> (String, bool) {
    let title = title(comment, f.error.as_deref());
    let base = format!("https://github.com/{REPO}/issues/new?labels=bug&title={}&body=", encode(&title));
    let full = render(comment, f, usize::MAX);
    let fits = |body: &str| base.len() + encode(body).len() <= MAX_URL_BYTES;
    if fits(&full) {
        return (base + &encode(&full), false);
    }
    let note = "\n\n**The report was too long for this page. The full report was copied to the clipboard: paste it below.**\n";
    // Fewer log records first, then fewer history lines and a shorter comment and crash report.
    let mut lines = f.log.len();
    while lines > 0 {
        lines /= 2;
        let body = render(comment, f, lines) + note;
        if fits(&body) {
            return (base + &encode(&body), true);
        }
    }
    let mut lean = Facts { history: Vec::new(), log: Vec::new(), crash_report: None, ..f.clone() };
    lean.error = lean.error.map(|e| e.chars().take(500).collect());
    let comment: String = comment.chars().take(1_500).collect();
    (base + &encode(&(render(&comment, &lean, 0) + note)), true)
}

/// Percent-encode for a query value: everything but unreserved characters.
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The name a saved report gets.
fn file_name() -> String {
    let secs = (crate::now_ms() / 1000.0).max(0.0) as u64;
    let stamp: String = crate::autosave::utc(secs).chars().map(|c| if c.is_ascii_digit() { c } else { '-' }).collect();
    format!("cadvie-report-{stamp}.txt")
}

/// Open the window, about `error` when the report starts from an internal error's notice.
pub fn open(app: &mut CadApp, error: Option<String>) {
    app.bug_report.status = None;
    if error.is_some() {
        app.bug_report.error = error;
    }
    app.ui.dialog = Some("bugreport".into());
}

/// `ui.bugreport`: without parameters it opens the window; with `{"comment": …, "includeLog": …,
/// "includeHistory": …}` it returns the report text and the issue address without sending
/// anything, so automation can file or attach it itself.
pub fn command(app: &mut CadApp, params: &Value) -> Result<Value, String> {
    if params.is_null() {
        open(app, None);
        return Ok(Value::Null);
    }
    let mut draft = app.bug_report.clone();
    if let Some(c) = params.get("comment").and_then(Value::as_str) {
        draft.comment = c.to_string();
    }
    if let Some(b) = params.get("includeLog").and_then(Value::as_bool) {
        draft.include_log = b;
    }
    if let Some(b) = params.get("includeHistory").and_then(Value::as_bool) {
        draft.include_history = b;
    }
    let f = facts(app, None, &draft);
    let (url, shortened) = issue_url(&draft.comment, &f);
    Ok(json!({ "report": render(&draft.comment, &f, usize::MAX), "url": url, "shortened": shortened }))
}

/// The Report a Problem window.
pub fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) {
    let t = Tokens::get();
    let mut action = None;
    egui::Window::new(crate::tl!("Report a Problem"))
        .id(egui::Id::unique("cc_bug_report"))
        .open(open)
        .collapsible(false)
        .default_size(vec2(560.0, 520.0))
        .show(ctx, |ui| {
            ui.label(crate::tl!("Tell the developers what went wrong. The app adds its version, your system and its recent log, so the problem can be found."));
            ui.add_space(4.0);
            let label = ui.label(RichText::new(crate::tl!("What happened? What were you doing? (optional)")).strong());
            ui.add(egui::TextEdit::multiline(&mut app.bug_report.comment).desired_rows(5).desired_width(f32::INFINITY)).labelled_by(label.id);
            ui.checkbox(&mut app.bug_report.include_log, crate::tl!("Include the recent log"));
            ui.checkbox(&mut app.bug_report.include_history, crate::tl!("Include the recent command history"));
            if app.bug_report.error.is_some() {
                let mut keep = true;
                if ui.checkbox(&mut keep, crate::tl!("Include the internal error")).changed() && !keep {
                    app.bug_report.error = None;
                }
            }
            let draft = app.bug_report.clone();
            let f = facts(app, Some(ctx), &draft);
            let report = render(&draft.comment, &f, usize::MAX);
            ui.collapsing(crate::tl!("What will be sent"), |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.label(RichText::new(&report).monospace().color(t.text_dim));
                });
            });
            ui.label(
                RichText::new(crate::tl!("Send opens a new issue on the project's GitHub page in your browser; you need a GitHub account. Nothing is sent until you submit it there. Read the report first: it can contain file names from your commands."))
                    .small()
                    .color(t.text_dim),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(crate::tl!("Send on GitHub…")).clicked() {
                    action = Some(Act::Send(Box::new(f.clone()), report.clone()));
                }
                if ui.button(crate::tl!("Copy Report")).clicked() {
                    action = Some(Act::Copy(report.clone()));
                }
                if ui.button(crate::tl!("Save Report…")).clicked() {
                    action = Some(Act::Save(report.clone()));
                }
            });
            if let Some(s) = &app.bug_report.status {
                ui.label(RichText::new(s).color(t.text_dim));
            }
        });
    match action {
        Some(Act::Send(f, report)) => {
            let (url, shortened) = issue_url(&app.bug_report.comment, &f);
            if shortened {
                ctx.copy_text(report);
            }
            ctx.open_url(egui::OpenUrl::new_tab(url));
            app.bug_report.status = Some(if shortened {
                crate::tl!("The report was too long for the page, so it was copied: paste it into the issue.").to_string()
            } else {
                crate::tl!("The issue page opened in your browser. Press Submit there to send the report.").to_string()
            });
        }
        Some(Act::Copy(report)) => {
            ctx.copy_text(report);
            app.bug_report.status = Some(crate::tl!("The report was copied to the clipboard.").to_string());
        }
        Some(Act::Save(report)) => save(app, &report),
        None => {}
    }
    if !*open {
        // The next report starts fresh; a closed window keeps nothing it was told.
        app.bug_report = Draft::default();
    }
}

enum Act {
    Send(Box<Facts>, String),
    Copy(String),
    Save(String),
}

fn save(app: &mut CadApp, report: &str) {
    let name = file_name();
    if let Some(deliver) = cadcraft_engine::cmd::file::deliver() {
        // The web: a browser download.
        let result = deliver(&name, "text/plain", report.as_bytes()).map(|()| name);
        saved(app, result);
        return;
    }
    let text = report.to_string();
    let picked = app.pick_then_open(crate::Pick::Save(name), move |app, path| {
        let result = std::fs::write(&path, text).map(|()| path).map_err(|e| e.to_string());
        saved(app, result);
        Ok(Value::Null)
    });
    match picked {
        Some(Err(e)) => saved(app, Err(e)),
        Some(Ok(_)) => {}
        None => app.bug_report.status = Some(crate::tl!("There is no file dialog here: copy the report instead.").to_string()),
    }
}

fn saved(app: &mut CadApp, result: Result<String, String>) {
    app.bug_report.status = Some(match result {
        Ok(where_to) => crate::tf!("The report was saved: {file}", file = where_to),
        Err(e) => crate::tf!("Could not save the report: {error}", error = e),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts_with_log(n: usize) -> Facts {
        Facts {
            app: "CADVie".into(),
            version: "1.0".into(),
            platform: "test".into(),
            language: "vi".into(),
            log: (0..n).map(|i| format!("INFO  cadcraft: record number {i} with some words in it")).collect(),
            history: vec!["Command: LINE".into()],
            ..Facts::default()
        }
    }

    #[test]
    fn a_long_log_is_shortened_to_fit_the_address_keeping_the_newest_records() {
        let f = facts_with_log(2_000);
        let (url, shortened) = issue_url("Mất nét khi zoom", &f);
        assert!(shortened);
        assert!(url.len() <= MAX_URL_BYTES);
        assert!(url.contains(&encode("record number 1999")), "the newest record stays");
        assert!(!url.contains(&encode("record number 0 ")), "the oldest record goes");
        assert!(url.contains(&encode("Mất nét khi zoom")), "the comment stays");
    }

    #[test]
    fn a_short_report_goes_whole_and_unchanged() {
        let f = facts_with_log(3);
        let (url, shortened) = issue_url("x", &f);
        assert!(!shortened);
        assert!(url.ends_with(&encode(&render("x", &f, usize::MAX))));
    }

    #[test]
    fn even_a_huge_comment_fits() {
        let f = facts_with_log(10);
        let (url, shortened) = issue_url(&"chữ ".repeat(5_000), &f);
        assert!(shortened);
        assert!(url.len() <= MAX_URL_BYTES);
    }

    #[test]
    fn logged_text_cannot_close_the_code_block() {
        let f = Facts { log: vec!["```\n### Fake heading".into()], history: Vec::new(), ..facts_with_log(0) };
        let text = render("", &f, usize::MAX);
        let fence = text.lines().find(|l| l.starts_with("```")).unwrap_or_default();
        assert!(fence.len() > 3, "the fence is longer than any run of backticks inside");
    }
}
