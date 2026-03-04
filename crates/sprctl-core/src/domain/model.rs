use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ServiceKind {
	SpringBootMaven,
	NodeNpm,
	RustCargo,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkspaceId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServiceId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServiceRef {
	pub workspace_id: WorkspaceId,
	pub service_id: ServiceId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
	pub id: WorkspaceId,
	pub label: String,
	pub root: PathBuf,
	pub hint: String,
	pub services: Vec<Service>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
	pub id: ServiceId,
	pub workspace_id: WorkspaceId,
	pub name: String,
	pub root: PathBuf,
	pub kind: ServiceKind,
	pub tags: Vec<String>,
	pub meta: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSpec {
	pub program: String,
	pub args: Vec<String>,
	pub cwd: PathBuf,
	pub env: Vec<(String, String)>,
}

impl CommandSpec {
	pub fn display(&self) -> String {
		let mut s = self.program.clone();
		for a in &self.args {
			s.push(' ');
			s.push_str(a);
		}
		s
	}
}