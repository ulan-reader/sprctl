use sprctl_core::domain::model::{CommandSpec, Service, ServiceId, ServiceKind, WorkspaceId};
use sprctl_core::provider_api::{Provider, ServiceCandidate};
use sprctl_core::util::stable_service_id;
use std::path::Path;

pub struct SpringBootMavenProvider;

impl SpringBootMavenProvider {
	pub fn new() -> Self { Self }
}

impl Provider for SpringBootMavenProvider {
	fn id(&self) -> &'static str { "springboot-maven" }
	fn kind(&self) -> ServiceKind { ServiceKind::SpringBootMaven }

	fn detect(&self, dir: &Path) -> Option<ServiceCandidate> {
		let pom = dir.join("pom.xml");
		if !pom.exists() { return None; }
		let txt = std::fs::read_to_string(&pom).ok()?;
		let looks_like_boot = txt.contains("spring-boot-starter")
			|| txt.contains("spring-boot-maven-plugin")
			|| txt.contains("spring-boot-starter-parent");
		if !looks_like_boot { return None; }

		let name = dir.file_name()?.to_string_lossy().to_string();
		Some(ServiceCandidate {
			root: dir.to_path_buf(),
			name,
			kind: ServiceKind::SpringBootMaven,
			markers: vec!["pom.xml".into()],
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
			tags: vec!["spring".into(), "maven".into()],
			meta: Default::default(),
		};
		svc.meta.insert("build".into(), "maven".into());
		svc
	}

	fn build_run_command(&self, service: &Service) -> CommandSpec {
		CommandSpec {
			program: "mvn".into(),
			args: vec!["-q".into(), "spring-boot:run".into()],
			cwd: service.root.clone(),
			env: vec![],
		}
	}
}