use crate::domain::model::{CommandSpec, Service, ServiceKind, WorkspaceId};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ServiceCandidate {
	pub root: PathBuf,
	pub name: String,
	pub kind: ServiceKind,
	pub markers: Vec<String>
}

pub trait Provider: Send + Sync {
	fn id(&self) -> &'static str;
	fn kind(&self) -> ServiceKind;

	fn detect(&self, dir: &Path) -> Option<ServiceCandidate>;

	fn finalize(&self, workspace_id: WorkspaceId, c: ServiceCandidate) -> Service;

	fn build_run_command(&self, service: &Service) -> CommandSpec;
}


#[derive(Default)]
pub struct ProviderRegistry {
	providers: Vec<Box<dyn Provider>>
}

impl ProviderRegistry {
	pub fn new(providers: Vec<Box<dyn Provider>>) -> Self {
		Self { providers }
	}

	pub fn detect_any(&self, dir: &Path) -> Option<ServiceCandidate> {
		for p in &self.providers {
			if let Some(c) = p.detect(dir) {
				return Some(c);
			}
		}
		None
	}

	pub fn provider_for_kind(&self, kind: ServiceKind) -> Option<&dyn Provider> {
		self.providers.iter().map(|p| p.as_ref()).find(|p| p.kind() == kind)
	}
}