//! Browser panel layout storage, independent of drawings and native workspace files.

use cadcraft_ui_egui::{UiState, docking};
use serde_json::{Value, json};

#[cfg(target_arch = "wasm32")]
pub const KEY: &str = "cadcraft.panel-layout";
const MAX_BYTES: usize = 64 * 1024;

/// Serialize only validated panel placement and visibility, with a bounded record size.
pub fn save(ui: &UiState) -> Result<String, String> {
    docking::validate(&ui.docking)?;
    let saved = json!({
        "version": docking::LAYOUT_VERSION,
        "docking": ui.docking,
        "showToolsets": ui.show_toolsets,
        "showPalettes": ui.show_palettes,
        "showRibbon": ui.show_ribbon,
        "ribbonState": ui.ribbon_state,
        "ribbonLastMinimized": ui.ribbon_last_minimized,
        "toolsetOrder": ui.toolset_order,
        "hiddenTools": ui.hidden_tools,
        "collapsedGroups": ui.collapsed_groups,
        "addedTools": ui.added_tools,
    })
    .to_string();
    if saved.len() > MAX_BYTES {
        return Err("panel layout exceeds 64 KiB".into());
    }
    Ok(saved)
}

/// Validate the entire optional record before changing any UI field.
pub fn restore(ui: &mut UiState, saved: &str) -> Result<(), String> {
    if saved.len() > MAX_BYTES {
        return Err("panel layout exceeds 64 KiB".into());
    }
    let value: Value = serde_json::from_str(saved).map_err(|error| error.to_string())?;
    if value.get("version").and_then(Value::as_u64) != Some(u64::from(docking::LAYOUT_VERSION)) {
        return Err("unsupported panel layout version".into());
    }
    let workspace: docking::Workspace =
        serde_json::from_value(value.get("docking").cloned().ok_or("missing panel layout")?).map_err(|error| error.to_string())?;
    docking::validate(&workspace)?;
    let tools = value.get("showToolsets").and_then(Value::as_bool).ok_or("invalid Tool Sets visibility")?;
    let palettes = value.get("showPalettes").and_then(Value::as_bool).ok_or("invalid palette visibility")?;
    let names = |key: &str| -> Result<Option<Vec<String>>, String> {
        value.get(key).map(|v| serde_json::from_value(v.clone()).map_err(|error| format!("invalid {key}: {error}"))).transpose()
    };
    let (order, hidden, collapsed) = (names("toolsetOrder")?, names("hiddenTools")?, names("collapsedGroups")?);
    let added: Option<Vec<cadcraft_ui_egui::palettes::AddedTool>> =
        value.get("addedTools").map(|v| serde_json::from_value(v.clone()).map_err(|error| format!("invalid addedTools: {error}"))).transpose()?;
    ui.docking = workspace;
    // A record saved before the Tool Sets were customizable (and carried Export to PDF) keeps the
    // Tool Sets shown once, so a returning visitor sees them too; later records keep the choice.
    if order.is_some() {
        ui.show_toolsets = tools;
    }
    ui.toolset_order = order.unwrap_or_default();
    ui.hidden_tools = hidden.unwrap_or_default();
    ui.collapsed_groups = collapsed.unwrap_or_default();
    ui.added_tools = added.unwrap_or_default();
    ui.show_palettes = palettes;
    // Records saved before the ribbon existed keep the default.
    if let Some(ribbon) = value.get("showRibbon").and_then(Value::as_bool) {
        ui.show_ribbon = ribbon;
    }
    // A record saved before the ribbon could be minimized keeps the full ribbon.
    if let Some(state) = value.get("ribbonState").and_then(Value::as_str).and_then(cadcraft_ui_egui::ribbon::RibbonState::parse) {
        ui.ribbon_state = state;
    }
    if let Some(state) = value.get("ribbonLastMinimized").and_then(Value::as_str).and_then(cadcraft_ui_egui::ribbon::RibbonState::parse) {
        ui.ribbon_last_minimized = state;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_engine::Session;
    use cadcraft_ui_egui::{CadApp, Services};

    #[test]
    fn floating_and_hidden_panels_survive_storage_without_replacing_drawing_state() {
        let mut source = CadApp::new(Session::default(), Services::default());
        source.run("ui.dock", json!({"operation":"float","panel":"toolSets","rect":[120,90,340,410]})).unwrap();
        source.run("ui.dock", json!({"operation":"close","panel":"properties"})).unwrap();
        source.ui.show_ribbon = true;
        source.run("ui.ribbon.state", json!({"state":"panelTitles"})).unwrap();
        let saved = save(&source.ui).unwrap();
        let mut destination = CadApp::new(Session::default(), Services::default());
        destination.session.start("line").unwrap();
        let before = destination.session.doc().unwrap().clone();
        restore(&mut destination.ui, &saved).unwrap();
        assert_eq!(destination.ui.docking, source.ui.docking);
        assert_eq!(destination.ui.show_toolsets, source.ui.show_toolsets);
        assert_eq!(destination.ui.show_palettes, source.ui.show_palettes);
        assert!(destination.ui.show_ribbon, "the ribbon's visibility is kept");
        assert_eq!(destination.ui.ribbon_state, source.ui.ribbon_state, "so is how far it is minimized");
        assert_eq!(destination.session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
        assert_eq!(destination.session.doc().unwrap(), &before);
    }

    #[test]
    fn tool_sets_customization_survives_storage() {
        let mut source = UiState::default();
        source.toolset_order = vec!["Draw".into(), "Export".into()];
        source.hidden_tools = vec!["plot".into()];
        source.collapsed_groups = vec!["Hatch".into()];
        source.added_tools = vec![cadcraft_ui_egui::palettes::AddedTool { group: "Draw".into(), command: "dist".into() }];
        source.show_toolsets = false;
        let mut destination = UiState::default();
        restore(&mut destination, &save(&source).unwrap()).unwrap();
        assert_eq!(destination.toolset_order, source.toolset_order);
        assert_eq!(destination.hidden_tools, source.hidden_tools);
        assert_eq!(destination.collapsed_groups, source.collapsed_groups);
        assert_eq!(destination.added_tools, source.added_tools);
        assert!(!destination.show_toolsets, "a record that knows the customization keeps the Tool Sets hidden when they were");
    }

    #[test]
    fn a_record_from_before_the_customization_shows_the_tool_sets() {
        let mut hidden = UiState::default();
        hidden.show_toolsets = false;
        let mut record: Value = serde_json::from_str(&save(&hidden).unwrap()).unwrap();
        for key in ["toolsetOrder", "hiddenTools", "collapsedGroups", "addedTools"] {
            record.as_object_mut().unwrap().remove(key);
        }
        let mut ui = UiState::default();
        restore(&mut ui, &record.to_string()).unwrap();
        assert!(ui.show_toolsets, "an older record leaves the Tool Sets shown, so Export to PDF is in sight");
    }

    #[test]
    fn malformed_or_unsupported_storage_is_rejected_atomically() {
        let mut ui = UiState::default();
        let before = serde_json::to_value(&ui).unwrap();
        let valid: Value = serde_json::from_str(&save(&ui).unwrap()).unwrap();
        for (field, bad) in [
            ("version", json!(0)),
            ("version", json!(docking::LAYOUT_VERSION + 1)),
            ("docking", json!({})),
            ("showToolsets", json!("false")),
            ("showPalettes", Value::Null),
            ("toolsetOrder", json!("Draw")),
            ("addedTools", json!([{"group": 1}])),
        ] {
            let mut invalid = valid.clone();
            invalid[field] = bad;
            assert!(restore(&mut ui, &invalid.to_string()).is_err());
            assert_eq!(serde_json::to_value(&ui).unwrap(), before);
        }
        for invalid in ["not json".to_string(), " ".repeat(MAX_BYTES + 1)] {
            assert!(restore(&mut ui, &invalid).is_err());
            assert_eq!(serde_json::to_value(&ui).unwrap(), before);
        }
    }

    #[test]
    fn storage_cannot_remove_the_document_view() {
        let mut ui = UiState::default();
        let before = serde_json::to_value(&ui).unwrap();
        let mut invalid = ui.clone();
        invalid.docking = cadcraft_ui_egui::docking::Workspace::default();
        assert!(save(&invalid).is_err());
        let mut record: Value = serde_json::from_str(&save(&ui).unwrap()).unwrap();
        record["docking"] = serde_json::to_value(&invalid.docking).unwrap();
        assert!(restore(&mut ui, &record.to_string()).is_err());
        assert_eq!(serde_json::to_value(&ui).unwrap(), before);
    }
}
