//! The ribbon: a band of tabs across the top of the window, each holding panels of tools: large
//! buttons with their name under the icon for the tools used most, and columns of small buttons
//! with the name beside the icon for the rest. A click starts the command, as a Tool Sets button
//! does, so the command line shows what it does. Window ▸ Ribbon (`ui.toggle.ribbon`), or typing
//! RIBBON and RIBBONCLOSE, shows and hides it; the tab shown is kept with the workspace.
//!
//! It can also be made smaller, as AutoCAD's can ([`RibbonState`]): the button at the right of
//! the tab row steps from the full ribbon to one button per panel, to the panel titles, to the
//! tabs alone, and back; the arrow beside it picks one of them. A minimized ribbon shows a panel's
//! tools in a flyout under the button clicked (or a whole tab's under the tab, minimized to tabs),
//! which closes when a tool starts, on Escape or on a click elsewhere. Double-clicking a tab
//! switches between the full ribbon and the last minimized state. The state is kept with the
//! workspace (`ui.ribbon.state`, `ui.ribbon.cycle`, `ui.ribbon.toggle`).
//!
//! The tools are the commands the menus and Tool Sets already run, grouped by task; a command
//! this build does not have shows disabled.

use egui::{Rect, Sense, Stroke, pos2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::CadApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// A tool: icon, command id, label (English; translated when drawn).
type Tool = (Icon, &'static str, &'static str);

/// A panel: title, large tools, small tools (three to a column).
type PanelDef = (&'static str, &'static [Tool], &'static [Tool]);

/// The tabs, in order: name and panels.
pub const TABS: &[(&str, &[PanelDef])] = &[
    (
        "Home",
        &[
            (
                "Draw",
                &[(Icon::Line, "line", "Line"), (Icon::Polyline, "pline", "Polyline"), (Icon::Circle, "circle", "Circle"), (Icon::Arc, "arc", "Arc")],
                &[
                    (Icon::Rectangle, "rectang", "Rectangle"),
                    (Icon::Ellipse, "ellipse", "Ellipse"),
                    (Icon::Polygon, "polygon", "Polygon"),
                    (Icon::Spline, "spline", "Spline"),
                    (Icon::Hatch, "hatch", "Hatch"),
                    (Icon::Point, "point.multiple", "Multiple Point"),
                ],
            ),
            (
                "Modify",
                &[(Icon::Move, "move", "Move"), (Icon::Copy, "copy", "Copy")],
                &[
                    (Icon::Rotate, "rotate", "Rotate"),
                    (Icon::Mirror, "mirror", "Mirror"),
                    (Icon::Scale, "scale", "Scale"),
                    (Icon::Trim, "trim", "Trim"),
                    (Icon::Extend, "extend", "Extend"),
                    (Icon::Offset, "offset", "Offset"),
                    (Icon::Fillet, "fillet", "Fillet"),
                    (Icon::Chamfer, "chamfer", "Chamfer"),
                    (Icon::Stretch, "stretch", "Stretch"),
                    (Icon::ArrayRect, "arrayrect", "Rectangular Array"),
                    (Icon::Explode, "explode", "Explode"),
                    (Icon::Erase, "erase", "Erase"),
                ],
            ),
            (
                "Annotation",
                &[(Icon::MText, "mtext", "Multiline Text"), (Icon::DimLinear, "dimlinear", "Linear")],
                &[(Icon::MLeader, "mleader", "Multileader"), (Icon::Table, "table", "Table"), (Icon::Text, "text", "Single Line Text")],
            ),
            (
                "Layers",
                &[(Icon::LayerProps, "ui.dialog.layers", "Layer Properties")],
                &[
                    (Icon::MakeCurrent, "laymcur", "Make Current"),
                    (Icon::LayerMatch, "laymch", "Match Layer"),
                    (Icon::LayerPrev, "layerp", "Previous"),
                    (Icon::LayerOff, "layoff", "Off"),
                    (Icon::LayerIso, "layiso", "Isolate"),
                    (Icon::LayerFreeze, "layfrz", "Freeze"),
                ],
            ),
            (
                "Block",
                &[(Icon::Insert, "insert", "Insert"), (Icon::BlockCreate, "block", "Create")],
                &[(Icon::BlockEdit, "bedit", "Edit"), (Icon::Blocks, "blockmanager", "Manage"), (Icon::AttDef, "attdef", "Define Attributes")],
            ),
            ("Properties", &[(Icon::MatchProp, "matchprop", "Match Properties")], &[(Icon::Properties, "ui.panel.properties", "Properties")]),
            (
                "Utilities",
                &[(Icon::Measure, "dist", "Measure")],
                &[(Icon::Area, "area", "Area"), (Icon::List, "list", "List"), (Icon::QuickSelect, "qselect", "Quick Select")],
            ),
        ],
    ),
    (
        "Insert",
        &[
            (
                "Block",
                &[(Icon::Insert, "insert", "Insert"), (Icon::BlockCreate, "block", "Create"), (Icon::BlockEdit, "bedit", "Edit")],
                &[
                    (Icon::Blocks, "blockmanager", "Block Manager"),
                    (Icon::AttDef, "attdef", "Define Attributes"),
                    (Icon::Blocks, "ui.dialog.blocks", "Blocks Palette"),
                ],
            ),
            (
                "Reference",
                &[(Icon::Attach, "attach", "Attach")],
                &[(Icon::Attach, "xattach", "Attach DWG"), (Icon::Layers, "xref", "References"), (Icon::Wipeout, "xclip", "Clip")],
            ),
            ("Import", &[(Icon::Import, "import", "Import")], &[(Icon::Import, "pdfimport", "Import PDF")]),
        ],
    ),
    (
        "Annotate",
        &[
            (
                "Text",
                &[(Icon::MText, "mtext", "Multiline Text"), (Icon::Text, "text", "Single Line Text")],
                &[(Icon::Search, "find", "Find and Replace"), (Icon::TextStyle, "style", "Text Style")],
            ),
            (
                "Dimensions",
                &[(Icon::DimLinear, "dimlinear", "Linear"), (Icon::DimAligned, "dimaligned", "Aligned")],
                &[
                    (Icon::DimRadius, "dimradius", "Radius"),
                    (Icon::DimDiameter, "dimdiameter", "Diameter"),
                    (Icon::DimAngular, "dimangular", "Angular"),
                    (Icon::DimArc, "dimarc", "Arc Length"),
                    (Icon::DimBaseline, "dimbaseline", "Baseline"),
                    (Icon::DimContinue, "dimcontinue", "Continue"),
                    (Icon::QDim, "qdim", "Quick Dimension"),
                    (Icon::DimOrdinate, "dimordinate", "Ordinate"),
                    (Icon::DimStyle, "dimstyle", "Dimension Style"),
                ],
            ),
            (
                "Leaders",
                &[(Icon::MLeader, "mleader", "Multileader")],
                &[
                    (Icon::AddLeader, "mleaderedit", "Add Leader"),
                    (Icon::RemoveLeader, "mleaderedit.remove", "Remove Leader"),
                    (Icon::AlignLeaders, "mleaderalign", "Align"),
                ],
            ),
            ("Tables", &[(Icon::Table, "table", "Table")], &[]),
        ],
    ),
    (
        "Parametric",
        &[
            (
                "Geometric",
                &[(Icon::Constraint, "autoconstrain", "Auto Constrain")],
                &[
                    (Icon::Coincident, "gccoincident", "Coincident"),
                    (Icon::Parallel, "gcparallel", "Parallel"),
                    (Icon::Perpendicular, "gcperpendicular", "Perpendicular"),
                    (Icon::Horizontal, "gchorizontal", "Horizontal"),
                    (Icon::Vertical, "gcvertical", "Vertical"),
                    (Icon::Tangent, "gctangent", "Tangent"),
                    (Icon::Concentric, "gcconcentric", "Concentric"),
                    (Icon::Equal, "gcequal", "Equal"),
                    (Icon::Fix, "gcfix", "Fix"),
                ],
            ),
            (
                "Dimensional",
                &[(Icon::DimLinear, "dclinear", "Linear"), (Icon::DimAligned, "dcaligned", "Aligned")],
                &[(Icon::DimAngular, "dcangular", "Angular"), (Icon::DimRadius, "dcradius", "Radius"), (Icon::DimDiameter, "dcdiameter", "Diameter")],
            ),
            ("Manage", &[(Icon::Parameters, "parameters", "Parameters Manager")], &[(Icon::DelConstraint, "delconstraint", "Delete Constraints")]),
        ],
    ),
    (
        "View",
        &[
            (
                "Navigate",
                &[(Icon::ZoomExtents, "zoom.extents", "Zoom Extents"), (Icon::ZoomWindow, "zoom.window", "Zoom Window")],
                &[(Icon::Pan, "pan", "Pan"), (Icon::Orbit, "3dorbit", "Orbit")],
            ),
            (
                "Palettes",
                &[(Icon::Properties, "ui.panel.properties", "Properties"), (Icon::Layers, "ui.dialog.layers", "Layers")],
                &[(Icon::Blocks, "ui.dialog.blocks", "Blocks"), (Icon::Switcher, "ui.toggle.toolsets", "Tool Sets")],
            ),
        ],
    ),
    (
        "Output",
        &[
            (
                "Plot",
                &[(Icon::Plot, "plot", "Print"), (Icon::Preview, "preview", "Plot Preview")],
                &[(Icon::PageSetup, "pagesetup", "Page Setup Manager")],
            ),
            (
                "Export",
                &[(Icon::Export, "exportpdf", "Export to PDF"), (Icon::Publish, "publish", "Batch Publish")],
                &[(Icon::Export, "export", "Export")],
            ),
        ],
    ),
];

/// How much of the ribbon shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RibbonState {
    /// Tabs, tools and panel titles.
    #[default]
    Full,
    /// Tabs, and one button per panel of the tab shown (its first tool's icon and its title).
    PanelButtons,
    /// Tabs, and the panel titles of the tab shown.
    PanelTitles,
    /// The tab row alone.
    Tabs,
}

impl RibbonState {
    pub const ALL: [RibbonState; 4] = [RibbonState::Full, RibbonState::PanelButtons, RibbonState::PanelTitles, RibbonState::Tabs];

    /// The saved name.
    pub fn as_str(self) -> &'static str {
        match self {
            RibbonState::Full => "full",
            RibbonState::PanelButtons => "panelButtons",
            RibbonState::PanelTitles => "panelTitles",
            RibbonState::Tabs => "tabs",
        }
    }

    pub fn parse(s: &str) -> Option<RibbonState> {
        RibbonState::ALL.into_iter().find(|r| r.as_str().eq_ignore_ascii_case(s.trim()))
    }

    /// The menu item that picks it (English; translated when drawn).
    pub fn label(self) -> &'static str {
        match self {
            RibbonState::Full => "Full Ribbon",
            RibbonState::PanelButtons => "Panel Buttons Only",
            RibbonState::PanelTitles => "Panel Titles Only",
            RibbonState::Tabs => "Tabs Only",
        }
    }

    /// The state the minimize button steps to.
    pub fn next(self) -> RibbonState {
        match self {
            RibbonState::Full => RibbonState::PanelButtons,
            RibbonState::PanelButtons => RibbonState::PanelTitles,
            RibbonState::PanelTitles => RibbonState::Tabs,
            RibbonState::Tabs => RibbonState::Full,
        }
    }

    /// The ribbon's height in this state.
    pub fn height(self) -> f32 {
        match self {
            RibbonState::Full => HEIGHT,
            RibbonState::PanelButtons => TAB_H + BUTTONS_H + 1.0,
            RibbonState::PanelTitles => TAB_H + TITLES_H + 1.0,
            RibbonState::Tabs => TAB_H + 1.0,
        }
    }
}

/// What a minimized ribbon shows open over the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flyout {
    /// Every panel of the tab shown (minimized to tabs).
    Tab,
    /// One panel of the tab shown, by its position.
    Panel(usize),
}

/// Heights: the tab row, the tools and the panel title row.
const TAB_H: f32 = 24.0;
const TOOLS_H: f32 = 72.0;
const TITLE_H: f32 = 16.0;
/// The ribbon's whole height.
pub const HEIGHT: f32 = TAB_H + TOOLS_H + TITLE_H + 2.0;
/// The row of panel buttons and the row of panel titles of a minimized ribbon.
const BUTTONS_H: f32 = 42.0;
const TITLES_H: f32 = 20.0;
/// A large button's width and icon size.
const LARGE_W: f32 = 54.0;
const LARGE_ICON: f32 = 30.0;
/// A small button's height and icon size.
const SMALL_H: f32 = 23.0;
const SMALL_ICON: f32 = 16.0;
/// A panel button's icon size.
const PANEL_ICON: f32 = 20.0;

fn command_known(id: &str) -> bool {
    cadcraft_engine::find_command(id).is_some() || crate::menus::is_ui_command(id)
}

/// The tab shown for the saved name `name`: that tab, or the first when no tab has that name.
fn shown_tab(name: &str) -> &'static str {
    TABS.iter().find(|(n, _)| *n == name).or_else(|| TABS.first()).map_or("", |(n, _)| n)
}

/// The panels of tab `name` (the first tab's when no tab has that name).
fn panels(name: &str) -> &'static [PanelDef] {
    let name = shown_tab(name);
    TABS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, p)| p)
}

/// The ribbon's commands: RIBBON and RIBBONCLOSE (typed), and the minimize states. `None` when
/// `id` is not one of them.
pub fn route(app: &mut CadApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    let r = match id {
        "ribbon" => {
            app.ui.show_ribbon = true;
            Ok(state_json(app))
        }
        "ribbonclose" => {
            app.ui.show_ribbon = false;
            app.ui.ribbon_flyout = None;
            Ok(state_json(app))
        }
        "ui.ribbon.cycle" => Ok(set_state(app, app.ui.ribbon_state.next())),
        "ui.ribbon.toggle" => {
            let to = match (app.ui.ribbon_state, app.ui.ribbon_last_minimized) {
                (RibbonState::Full, RibbonState::Full) => RibbonState::Tabs,
                (RibbonState::Full, last) => last,
                _ => RibbonState::Full,
            };
            Ok(set_state(app, to))
        }
        // `{"state": "full"|"panelButtons"|"panelTitles"|"tabs"}` sets it; without it, reports it.
        "ui.ribbon.state" => match params.get("state").and_then(Value::as_str) {
            Some(name) => match RibbonState::parse(name) {
                Some(s) => Ok(set_state(app, s)),
                None => {
                    Err(format!("unknown ribbon state \"{}\" (full, panelButtons, panelTitles or tabs)", name.chars().take(40).collect::<String>()))
                }
            },
            None => Ok(state_json(app)),
        },
        _ => return None,
    };
    Some(r)
}

fn set_state(app: &mut CadApp, s: RibbonState) -> Value {
    if s != RibbonState::Full {
        app.ui.ribbon_last_minimized = s;
    }
    app.ui.ribbon_state = s;
    app.ui.ribbon_flyout = None;
    state_json(app)
}

fn state_json(app: &CadApp) -> Value {
    json!({ "on": app.ui.show_ribbon, "state": app.ui.ribbon_state.as_str() })
}

/// A large button: the icon over its name, wrapped to two lines.
fn large(ui: &mut egui::Ui, tool: &Tool) -> egui::Response {
    let t = Tokens::get();
    let (icon, _, label) = *tool;
    let text = crate::i18n::t(label);
    let (rect, resp) = ui.allocate_exact_size(vec2(LARGE_W, TOOLS_H - 4.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    if resp.hovered() && ui.is_enabled() {
        ui.painter().rect_filled(rect, 3.0, t.control_hover.gamma_multiply(0.6));
    }
    let art = Rect::from_center_size(pos2(rect.center().x, rect.top() + 4.0 + LARGE_ICON / 2.0), vec2(LARGE_ICON, LARGE_ICON));
    icons::paint(ui.painter(), art, icon, !ui.is_enabled());
    let mut job = egui::text::LayoutJob::simple(
        text.to_string(),
        egui::FontId::proportional(11.0),
        if ui.is_enabled() { t.text } else { t.text_dim },
        LARGE_W - 2.0,
    );
    job.wrap.max_rows = 2;
    job.wrap.break_anywhere = false;
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(rect.center().x, art.bottom() + 3.0), galley, t.text);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), 3.0, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    }
    resp.on_hover_text(text)
}

/// A small button: the icon and its name beside it.
fn small(ui: &mut egui::Ui, tool: &Tool, width: f32) -> egui::Response {
    let t = Tokens::get();
    let (icon, _, label) = *tool;
    let text = crate::i18n::t(label);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, SMALL_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    if resp.hovered() && ui.is_enabled() {
        ui.painter().rect_filled(rect, 3.0, t.control_hover.gamma_multiply(0.6));
    }
    let art = Rect::from_center_size(pos2(rect.left() + 4.0 + SMALL_ICON / 2.0, rect.center().y), vec2(SMALL_ICON, SMALL_ICON));
    icons::paint(ui.painter(), art, icon, !ui.is_enabled());
    ui.painter().with_clip_rect(rect).text(
        pos2(art.right() + 5.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(11.5),
        if ui.is_enabled() { t.text } else { t.text_dim },
    );
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), 3.0, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    }
    resp.on_hover_text(text)
}

/// The width a column of small buttons needs: its longest name.
fn column_width(ui: &egui::Ui, tools: &[Tool]) -> f32 {
    let widest = tools.iter().map(|(_, _, label)| text_width(ui, crate::i18n::t(label), 11.5)).fold(0.0_f32, f32::max);
    (widest + SMALL_ICON + 12.0).clamp(56.0, 128.0)
}

fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), egui::FontId::proportional(size), egui::Color32::WHITE).size().x)
}

/// A small triangle pointing down (`down`) or up, centred on `c`.
fn chevron(p: &egui::Painter, c: egui::Pos2, half: f32, down: bool, color: egui::Color32) {
    let (tip, base) = if down { (half * 0.6, -half * 0.6) } else { (-half * 0.6, half * 0.6) };
    p.add(egui::Shape::convex_polygon(vec![pos2(c.x - half, c.y + base), pos2(c.x + half, c.y + base), pos2(c.x, c.y + tip)], color, Stroke::NONE));
}

/// One panel: its tools, then its title under them from `top + TOOLS_H` and the line that ends it.
fn draw_panel(ui: &mut egui::Ui, panel: &PanelDef, top: f32, clicked: &mut Option<&'static str>) {
    let t = Tokens::get();
    let (title, big, little) = panel;
    let col_w = column_width(ui, little);
    let start = ui.cursor().min.x;
    ui.vertical(|ui| {
        ui.add_space(3.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            ui.add_space(4.0);
            for tool in big.iter() {
                ui.add_enabled_ui(command_known(tool.1), |ui| {
                    if large(ui, tool).clicked() {
                        *clicked = Some(tool.1);
                    }
                });
            }
            for column in little.chunks(3) {
                ui.vertical(|ui| {
                    for tool in column {
                        ui.add_enabled_ui(command_known(tool.1), |ui| {
                            if small(ui, tool, col_w).clicked() {
                                *clicked = Some(tool.1);
                            }
                        });
                    }
                });
            }
            ui.add_space(4.0);
        });
    });
    let end = ui.cursor().min.x;
    let title_rect = Rect::from_min_max(pos2(start, top + TOOLS_H + 1.0), pos2(end, top + TOOLS_H + TITLE_H + 1.0));
    ui.painter().rect_filled(title_rect, 0.0, t.chrome);
    ui.painter().text(title_rect.center(), egui::Align2::CENTER_CENTER, crate::i18n::t(title), egui::FontId::proportional(11.0), t.text_dim);
    ui.painter().vline(end, (top + 4.0)..=(top + TOOLS_H + TITLE_H), Stroke::new(1.0, t.border));
    ui.add_space(1.0);
}

/// Panels side by side, their tools from `top`.
fn draw_panels(ui: &mut egui::Ui, list: &[PanelDef], top: f32, clicked: &mut Option<&'static str>) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.add_space(4.0);
        for panel in list {
            draw_panel(ui, panel, top, clicked);
        }
    });
}

/// What a click in the ribbon asked for, done once it is drawn.
enum Ask {
    /// Start a tool.
    Start(&'static str),
    /// Run a ribbon command (a state change).
    Run(&'static str, Value),
}

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    // While a text is edited in place the ribbon opens in full on its Text Editor tab, with the
    // editor's tools, whatever its state.
    let editing = crate::mtext_editor::active(app);
    let state = if editing { RibbonState::Full } else { app.ui.ribbon_state };
    if state == RibbonState::Full {
        app.ui.ribbon_flyout = None;
    }
    let mut clicked: Option<&'static str> = None;
    let mut ask: Option<Ask> = None;
    // Where the flyout opens: under the panel button or title clicked, or the ribbon's left edge.
    let mut anchors: Vec<Rect> = Vec::new();
    let mut ribbon_rect = Rect::NOTHING;
    egui::Panel::top("cc_ribbon").exact_size(state.height()).resizable(false).frame(egui::Frame::NONE.fill(t.panel)).show(ui, |ui| {
        let r = ui.max_rect();
        ribbon_rect = r;
        // Tabs.
        let p = ui.painter().clone();
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), TAB_H)), 0.0, t.chrome);
        let mut x = r.left() + 6.0;
        let current = if editing { "" } else { shown_tab(&app.ui.ribbon_tab) };
        for (name, _) in TABS {
            let text = crate::i18n::t(name);
            let w = text_width(ui, text, 13.0) + 22.0;
            let tr = Rect::from_min_size(pos2(x, r.top()), vec2(w, TAB_H));
            let active = *name == current;
            let resp = ui.interact(tr, ui.scope_id().with(("ribbon_tab", *name)), Sense::click());
            let open = active && app.ui.ribbon_flyout == Some(Flyout::Tab);
            if active && (state != RibbonState::Tabs || open) {
                p.rect_filled(tr, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, t.panel);
            } else if resp.hovered() {
                p.rect_filled(tr, 3.0, t.hover);
            }
            p.text(tr.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), if active { t.text } else { t.text_dim });
            if active && state == RibbonState::Tabs {
                // Minimized to tabs, the tab shown is underlined, as no panel is under it.
                p.hline((tr.left() + 6.0)..=(tr.right() - 6.0), tr.bottom() - 2.0, Stroke::new(2.0, t.accent));
            }
            icons::describe_control(ui, &resp, name, Some(active), true);
            if resp.double_clicked() {
                ask = Some(Ask::Run("ui.ribbon.toggle", Value::Null));
            } else if resp.clicked() {
                app.ui.ribbon_tab = (*name).to_string();
                app.ui.ribbon_flyout = match state {
                    RibbonState::Tabs if !open => Some(Flyout::Tab),
                    _ => None,
                };
            }
            x += w + 2.0;
        }
        if editing {
            // The contextual tab, after the others and marked in the accent colour.
            let name = "Text Editor";
            let text = crate::i18n::t(name);
            let w = text_width(ui, text, 13.0) + 22.0;
            let tr = Rect::from_min_size(pos2(x, r.top()), vec2(w, TAB_H));
            let resp = ui.interact(tr, ui.scope_id().with(("ribbon_tab", name)), Sense::click());
            p.rect_filled(tr, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, t.panel);
            p.hline((tr.left() + 4.0)..=(tr.right() - 4.0), tr.top() + 1.0, Stroke::new(2.0, t.accent));
            p.text(tr.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), t.accent);
            icons::describe_control(ui, &resp, name, Some(true), true);
        }
        // The minimize button and the arrow that picks a state, at the right of the tab row.
        let size = TAB_H - 4.0;
        let menu_rect = Rect::from_min_size(pos2(r.right() - size - 4.0, r.top() + 2.0), vec2(size * 0.8, size));
        let min_rect = Rect::from_min_size(pos2(menu_rect.left() - size - 1.0, r.top() + 2.0), vec2(size, size));
        let min_resp = ui.interact(min_rect, ui.scope_id().with("ribbon_minimize"), Sense::click());
        if min_resp.hovered() || min_resp.has_focus() {
            p.rect_filled(min_rect, 3.0, t.hover);
        }
        // Up while the full ribbon shows (it minimizes), down once minimized.
        let next = state.next();
        chevron(&p, min_rect.center(), 4.5, state != RibbonState::Full, t.text);
        icons::describe_control(ui, &min_resp, next.label(), None, false);
        crate::control::record_widget(ui, &min_resp, next.label(), "button", None);
        if min_resp.clicked() {
            ask = Some(Ask::Run("ui.ribbon.cycle", Value::Null));
        }
        min_resp.on_hover_text(crate::i18n::t(next.label()));
        let menu_resp = ui.interact(menu_rect, ui.scope_id().with("ribbon_states"), Sense::click());
        if menu_resp.hovered() || menu_resp.has_focus() {
            p.rect_filled(menu_rect, 3.0, t.hover);
        }
        chevron(&p, menu_rect.center(), 3.0, true, t.text);
        icons::describe_control(ui, &menu_resp, "Ribbon State", None, false);
        crate::control::record_widget(ui, &menu_resp, "Ribbon State", "button", None);
        egui::Popup::menu(&menu_resp).show(|ui| {
            for s in RibbonState::ALL {
                let item = ui.selectable_label(s == state, crate::i18n::t(s.label()));
                crate::control::record_widget(ui, &item, s.label(), "button", None);
                if item.clicked() {
                    ask = Some(Ask::Run("ui.ribbon.state", json!({ "state": s.as_str() })));
                    ui.close();
                }
            }
            ui.separator();
            let close = ui.button(crate::tl!("Close Ribbon"));
            crate::control::record_widget(ui, &close, "Close Ribbon", "button", None);
            if close.clicked() {
                ask = Some(Ask::Run("ribbonclose", Value::Null));
                ui.close();
            }
        });
        menu_resp.on_hover_text(crate::tl!("Ribbon State"));

        let body = Rect::from_min_max(pos2(r.left(), r.top() + TAB_H), r.max);
        let list = panels(&app.ui.ribbon_tab);
        match state {
            RibbonState::Full if editing => {
                ui.scope_builder(egui::UiBuilder::new().max_rect(body.shrink2(vec2(6.0, 0.0))), |ui| {
                    crate::mtext_editor::ribbon_tools(app, ui);
                });
            }
            RibbonState::Full => {
                ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                    egui::ScrollArea::horizontal().id_salt("cc_ribbon_scroll").auto_shrink([false, true]).show(ui, |ui| {
                        draw_panels(ui, list, body.top(), &mut clicked);
                    });
                });
            }
            RibbonState::PanelButtons | RibbonState::PanelTitles => {
                let buttons = state == RibbonState::PanelButtons;
                let mut x = r.left() + 6.0;
                for (i, (title, big, little)) in list.iter().enumerate() {
                    let text = crate::i18n::t(title);
                    let open = app.ui.ribbon_flyout == Some(Flyout::Panel(i));
                    let (w, h) = if buttons {
                        ((text_width(ui, text, 11.0) + 14.0).max(LARGE_W), BUTTONS_H - 4.0)
                    } else {
                        (text_width(ui, text, 12.0) + 26.0, TITLES_H - 3.0)
                    };
                    let br = Rect::from_min_size(pos2(x, body.top() + 2.0), vec2(w, h));
                    anchors.push(br);
                    let resp = ui.interact(br, ui.scope_id().with(("ribbon_panel", i)), Sense::click());
                    if open {
                        p.rect_filled(br, 3.0, t.control_hover);
                    } else if resp.hovered() {
                        p.rect_filled(br, 3.0, t.control_hover.gamma_multiply(0.6));
                    }
                    if resp.has_focus() {
                        p.rect_stroke(br.shrink(1.0), 3.0, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
                    }
                    if buttons {
                        if let Some((icon, _, _)) = big.first().or_else(|| little.first()) {
                            let art = Rect::from_center_size(pos2(br.center().x, br.top() + 3.0 + PANEL_ICON / 2.0), vec2(PANEL_ICON, PANEL_ICON));
                            icons::paint(&p, art, *icon, false);
                        }
                        p.text(
                            pos2(br.center().x - 4.0, br.bottom() - 8.0),
                            egui::Align2::CENTER_CENTER,
                            text,
                            egui::FontId::proportional(11.0),
                            t.text,
                        );
                        chevron(&p, pos2(br.center().x + text_width(ui, text, 11.0) / 2.0 + 2.0, br.bottom() - 8.0), 2.5, true, t.text_dim);
                    } else {
                        p.text(pos2(br.left() + 9.0, br.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(12.0), t.text);
                        chevron(&p, pos2(br.right() - 9.0, br.center().y), 3.0, true, t.text_dim);
                    }
                    icons::describe_control(ui, &resp, title, Some(open), false);
                    crate::control::record_widget(ui, &resp, title, "button", None);
                    if resp.clicked() {
                        app.ui.ribbon_flyout = if open { None } else { Some(Flyout::Panel(i)) };
                    }
                    resp.on_hover_text(text);
                    x += w + 4.0;
                    if i + 1 < list.len() {
                        p.vline(x - 2.0, (br.top() + 3.0)..=(br.bottom() - 3.0), Stroke::new(1.0, t.border));
                    }
                }
            }
            RibbonState::Tabs => {}
        }
        p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, t.border));
    });

    // The flyout of a minimized ribbon.
    if let Some(flyout) = app.ui.ribbon_flyout {
        let list = panels(&app.ui.ribbon_tab);
        let (shown, left): (&[PanelDef], f32) = match flyout {
            Flyout::Tab => (list, ribbon_rect.left()),
            Flyout::Panel(i) => match (list.get(i..=i), anchors.get(i)) {
                (Some(one), Some(a)) => (one, a.left()),
                _ => (&[], 0.0),
            },
        };
        if shown.is_empty() {
            app.ui.ribbon_flyout = None;
        } else {
            let area = egui::Area::new(egui::Id::unique("cc_ribbon_flyout"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(left, ribbon_rect.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.border)).corner_radius(3.0).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        ui.vertical(|ui| {
                            let top = ui.cursor().top();
                            draw_panels(ui, shown, top, &mut clicked);
                            ui.add_space(TITLE_H + 2.0);
                        });
                    });
                });
            let outside = ui.input(|i| {
                i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !area.response.rect.contains(p) && !ribbon_rect.contains(p))
            });
            if clicked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.ui.ribbon_flyout = None;
            }
        }
    }

    if let Some(c) = clicked {
        ask = Some(Ask::Start(c));
    }
    match ask {
        Some(Ask::Start(c)) => {
            app.cmd.buffer.clear();
            app.start(c);
        }
        Some(Ask::Run(id, params)) => {
            if let Err(e) = app.run(id, params) {
                app.set_status(e);
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ribbon tool runs a command this build has, so no button shows disabled by a typo.
    #[test]
    fn every_ribbon_tool_names_a_known_command() {
        let unknown: Vec<&str> = TABS
            .iter()
            .flat_map(|(_, ps)| ps.iter())
            .flat_map(|(_, a, b)| a.iter().chain(b.iter()))
            .map(|(_, id, _)| *id)
            .filter(|id| !command_known(id))
            .collect();
        assert!(unknown.is_empty(), "unknown commands on the ribbon: {unknown:?}");
    }

    #[test]
    fn an_unknown_tab_shows_the_first() {
        assert_eq!(shown_tab("nope"), TABS[0].0);
        assert_eq!(panels("nope").len(), TABS[0].1.len());
        assert_eq!(shown_tab(TABS[1].0), TABS[1].0);
    }

    fn app() -> CadApp {
        CadApp::new(cadcraft_engine::Session::new(), crate::Services::default())
    }

    /// The minimize button visits every state and comes back to the full ribbon; double-clicking
    /// a tab goes back and forth between the full ribbon and the last minimized state.
    #[test]
    fn the_ribbon_minimizes_and_comes_back() {
        let mut app = app();
        let mut seen = vec![app.ui.ribbon_state];
        for _ in 0..RibbonState::ALL.len() {
            app.run("ui.ribbon.cycle", Value::Null).unwrap();
            seen.push(app.ui.ribbon_state);
        }
        assert_eq!(seen.first(), seen.last(), "back to where it started");
        for s in RibbonState::ALL {
            assert!(seen.contains(&s), "{s:?} is on the way");
        }
        app.run("ui.ribbon.state", json!({"state": "panelTitles"})).unwrap();
        app.run("ui.ribbon.toggle", Value::Null).unwrap();
        assert_eq!(app.ui.ribbon_state, RibbonState::Full);
        app.run("ui.ribbon.toggle", Value::Null).unwrap();
        assert_eq!(app.ui.ribbon_state, RibbonState::PanelTitles, "the last minimized state comes back");
        assert!(app.run("ui.ribbon.state", json!({"state": "nope"})).is_err());
        assert_eq!(app.ui.ribbon_state, RibbonState::PanelTitles, "a bad state changes nothing");
    }

    /// Each smaller state takes less room than the one before it.
    #[test]
    fn minimized_ribbons_are_shorter() {
        let mut s = RibbonState::Full;
        while s.next() != RibbonState::Full {
            assert!(s.next().height() < s.height(), "{:?} is shorter than {s:?}", s.next());
            s = s.next();
        }
    }

    /// RIBBON and RIBBONCLOSE typed on the command line show and hide it.
    #[test]
    fn typed_ribbon_and_ribbonclose() {
        let mut app = app();
        app.cmdline("RIBBON");
        assert!(app.ui.show_ribbon);
        app.cmdline("ribbonclose");
        assert!(!app.ui.show_ribbon);
    }

    /// The state is kept with the workspace (the saved interface state).
    #[test]
    fn the_state_is_kept() {
        let mut app = app();
        app.run("ui.ribbon.state", json!({"state": "tabs"})).unwrap();
        let saved = serde_json::to_value(&app.ui).unwrap();
        let back: crate::UiState = serde_json::from_value(saved).unwrap();
        assert_eq!(back.ribbon_state, RibbonState::Tabs);
    }
}
