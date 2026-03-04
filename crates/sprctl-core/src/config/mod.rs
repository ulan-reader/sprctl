pub mod model;

use anyhow::Result;
use std::path::Path;

use crate::util::global_config_path;

pub fn load_global_config() -> Result<model::GlobalConfig> {
    let Some(p) = global_config_path() else {
        return Ok(model::GlobalConfig::default());
    };
    if !p.exists() {
        return Ok(model::GlobalConfig::default());
    }
    let txt = std::fs::read_to_string(p)?;
    Ok(serde_yaml::from_str(&txt)?)
}

pub fn load_workspace_config(workspace_root: &Path) -> Result<Option<model::WorkspaceConfig>> {
    let p = workspace_root.join("sprctl.yaml");
    if !p.exists() {
        return Ok(None);
    }
    let txt = std::fs::read_to_string(p)?;
    Ok(Some(serde_yaml::from_str(&txt)?))
}
