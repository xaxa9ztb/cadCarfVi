//! The ribbon: a band of tabs across the top of the window, each holding panels of tools: large
//! buttons with their name under the icon for the tools used most, and columns of small buttons
//! with the name beside the icon for the rest. A click starts the command, as a Tool Sets button
//! does, so the command line shows what it does. Window ▸ Ribbon (`ui.toggle.ribbon`) shows and
//! hides it; the tab shown is kept with the workspace.
//!
//! The tools are the commands the menus and Tool Sets already run, grouped by task; a command
//! this build does not have shows disabled.

use egui::{Rect, Sense, Stroke, pos2, vec2};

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
            ("Utilities", &[(Icon::Measure, "dist", "Measure")], &[(Icon::Area, "area", "Area"), (Icon::List, "list", "List"), (Icon::QuickSelect, "qselect", "Quick Select")]),
        ],
    ),
    (
        "Insert",
        &[
            (
                "Block",
                &[(Icon::Insert, "insert", "Insert"), (Icon::BlockCreate, "block", "Create"), (Icon::BlockEdit, "bedit", "Edit")],
                &[(Icon::Blocks, "blockmanager", "Block Manager"), (Icon::AttDef, "attdef", "Define Attributes"), (Icon::Blocks, "ui.dialog.blocks", "Blocks Palette")],
            ),
            ("Reference", &[(Icon::Attach, "attach", "Attach")], &[(Icon::Attach, "xattach", "Attach DWG"), (Icon::Layers, "xref", "References"), (Icon::Wipeout, "xclip", "Clip")]),
            ("Import", &[(Icon::Import, "import", "Import")], &[(Icon::Import, "pdfimport", "Import PDF")]),
        ],
    ),
    (
        "Annotate",
        &[
            ("Text", &[(Icon::MText, "mtext", "Multiline Text"), (Icon::Text, "text", "Single Line Text")], &[(Icon::Search, "find", "Find and Replace"), (Icon::TextStyle, "style", "Text Style")]),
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
                &[(Icon::AddLeader, "mleaderedit", "Add Leader"), (Icon::RemoveLeader, "mleaderedit.remove", "Remove Leader"), (Icon::AlignLeaders, "mleaderalign", "Align")],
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
            ("Plot", &[(Icon::Plot, "plot", "Print"), (Icon::Preview, "preview", "Plot Preview")], &[(Icon::PageSetup, "pagesetup", "Page Setup Manager")]),
            ("Export", &[(Icon::Export, "exportpdf", "Export to PDF"), (Icon::Publish, "publish", "Batch Publish")], &[(Icon::Export, "export", "Export")]),
        ],
    ),
];

/// Heights: the tab row, the tools and the panel title row.
const TAB_H: f32 = 24.0;
const TOOLS_H: f32 = 72.0;
const TITLE_H: f32 = 16.0;
/// The ribbon's whole height.
pub const HEIGHT: f32 = TAB_H + TOOLS_H + TITLE_H + 2.0;
/// A large button's width and icon size.
const LARGE_W: f32 = 54.0;
const LARGE_ICON: f32 = 30.0;
/// A small button's height and icon size.
const SMALL_H: f32 = 23.0;
const SMALL_ICON: f32 = 16.0;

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
    let mut job = egui::text::LayoutJob::simple(text.to_string(), egui::FontId::proportional(11.0), if ui.is_enabled() { t.text } else { t.text_dim }, LARGE_W - 2.0);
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
    let widest = tools
        .iter()
        .map(|(_, _, label)| ui.fonts_mut(|f| f.layout_no_wrap(crate::i18n::t(label).to_string(), egui::FontId::proportional(11.5), egui::Color32::WHITE).size().x))
        .fold(0.0_f32, f32::max);
    (widest + SMALL_ICON + 12.0).clamp(56.0, 128.0)
}

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let mut clicked: Option<&'static str> = None;
    egui::Panel::top("cc_ribbon").exact_size(HEIGHT).resizable(false).frame(egui::Frame::NONE.fill(t.panel)).show(ui, |ui| {
        let r = ui.max_rect();
        // Tabs.
        let p = ui.painter().clone();
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), TAB_H)), 0.0, t.chrome);
        let mut x = r.left() + 6.0;
        let current = shown_tab(&app.ui.ribbon_tab);
        for (name, _) in TABS {
            let text = crate::i18n::t(name);
            let w = ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), t.text).size().x) + 22.0;
            let tr = Rect::from_min_size(pos2(x, r.top()), vec2(w, TAB_H));
            let active = *name == current;
            let resp = ui.interact(tr, ui.scope_id().with(("ribbon_tab", *name)), Sense::click());
            if active {
                p.rect_filled(tr, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, t.panel);
            } else if resp.hovered() {
                p.rect_filled(tr, 3.0, t.hover);
            }
            p.text(tr.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), if active { t.text } else { t.text_dim });
            icons::describe_control(ui, &resp, name, Some(active), true);
            if resp.clicked() {
                app.ui.ribbon_tab = (*name).to_string();
            }
            x += w + 2.0;
        }
        // Panels.
        let body = Rect::from_min_max(pos2(r.left(), r.top() + TAB_H), r.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::horizontal().id_salt("cc_ribbon_scroll").auto_shrink([false, true]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    ui.add_space(4.0);
                    for (title, big, little) in panels(&app.ui.ribbon_tab) {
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
                                            clicked = Some(tool.1);
                                        }
                                    });
                                }
                                for column in little.chunks(3) {
                                    ui.vertical(|ui| {
                                        for tool in column {
                                            ui.add_enabled_ui(command_known(tool.1), |ui| {
                                                if small(ui, tool, col_w).clicked() {
                                                    clicked = Some(tool.1);
                                                }
                                            });
                                        }
                                    });
                                }
                                ui.add_space(4.0);
                            });
                        });
                        let end = ui.cursor().min.x;
                        // The panel's title under its tools, and the line that ends it.
                        let title_rect = Rect::from_min_max(pos2(start, body.bottom() - TITLE_H - 1.0), pos2(end, body.bottom() - 1.0));
                        ui.painter().rect_filled(title_rect, 0.0, t.chrome);
                        ui.painter().text(title_rect.center(), egui::Align2::CENTER_CENTER, crate::i18n::t(title), egui::FontId::proportional(11.0), t.text_dim);
                        ui.painter().vline(end, (body.top() + 4.0)..=(body.bottom() - 2.0), Stroke::new(1.0, t.border));
                        ui.add_space(1.0);
                    }
                });
            });
        });
        p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, t.border));
    });
    if let Some(c) = clicked {
        app.cmd.buffer.clear();
        app.start(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ribbon tool runs a command this build has, so no button shows disabled by a typo.
    #[test]
    fn every_ribbon_tool_names_a_known_command() {
        let unknown: Vec<&str> =
            TABS.iter().flat_map(|(_, ps)| ps.iter()).flat_map(|(_, a, b)| a.iter().chain(b.iter())).map(|(_, id, _)| *id).filter(|id| !command_known(id)).collect();
        assert!(unknown.is_empty(), "unknown commands on the ribbon: {unknown:?}");
    }

    #[test]
    fn an_unknown_tab_shows_the_first() {
        assert_eq!(shown_tab("nope"), TABS[0].0);
        assert_eq!(panels("nope").len(), TABS[0].1.len());
        assert_eq!(shown_tab(TABS[1].0), TABS[1].0);
    }
}
