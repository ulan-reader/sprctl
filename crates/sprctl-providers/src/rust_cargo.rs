use sprctl_core::domain::model::{CommandSpec, Service, ServiceId, ServiceKind, WorkspaceId};
use sprctl_core::provider_api::{Provider, ServiceCandidate};
use sprctl_core::util::stable_service_id;
use std::path::Path;

pub struct RustCargoProvider;

impl RustCargoProvider {
	pub fn new() -> Self { Self }
}

impl Provider for RustCargoProvider {
	fn id(&self) -> &'static str { "rust-cargo" }
	fn kind(&self) -> ServiceKind { ServiceKind::RustCargo }

	fn detect(&self, dir: &Path) -> Option<ServiceCandidate> {
		let cargo = dir.join("Cargo.toml");
		if !cargo.exists() {
			return None;
		}

		// Быстрый фильтр: Cargo.toml должен содержать хотя бы [package] или [workspace]
		let txt = std::fs::read_to_string(&cargo).ok()?;
		if !txt.contains("[package]") && !txt.contains("[workspace]") {
			return None;
		}

		let name = dir.file_name()?.to_string_lossy().to_string();
		Some(ServiceCandidate {
			root: dir.to_path_buf(),
			name,
			kind: ServiceKind::RustCargo,
			markers: vec!["Cargo.toml".into()],
		})
	}

	fn finalize(&self, workspace_id: WorkspaceId, c: ServiceCandidate) -> Service {
		let sid = stable_service_id(&workspace_id.0, &c.root);
		let mut svc = Service {
			id: ServiceId(sid),
			workspace_id,
			name: c.name,
			root: c.root,
			kind: c.kind,
			tags: vec!["rust".into(), "cargo".into()],
			meta: Default::default(),
		};
		svc.meta.insert("build".into(), "cargo".into());
		svc
	}

	fn build_run_command(&self, service: &Service) -> CommandSpec {
		// Продуктово-минимальная команда.
		// Позже: если workspace и много пакетов -> cargo run -p <pkg> / выбрать bin.
		CommandSpec {
			program: "cargo".into(),
			args: vec!["run".into()],
			cwd: service.root.clone(),
			env: vec![],
		}
	}
}