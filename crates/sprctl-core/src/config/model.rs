use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GlobalConfig {
	#[serde(default)]
	pub roots: Vec<String>,
	#[serde(default)]
	pub excludes: Vec<String>,
	#[serde(default = "default_max_depth")]
	pub max_depth: usize,
	#[serde(default = "default_parallelism")]
	pub parallelism: usize,
}
fn default_max_depth() -> usize { 10 }
fn default_parallelism() -> usize { 3 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceConfig {
	#[serde(default)]
	pub groups: std::collections::HashMap<String, Vec<GroupStep>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GroupStep {
	Parallel { parallel: Vec<String> },
	Sequential { sequential: Vec<String> },
}