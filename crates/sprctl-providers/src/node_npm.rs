use sprctl_core::domain::model::{CommandSpec, Service, ServiceId, ServiceKind, WorkspaceId};
use sprctl_core::provider_api::{Provider, ServiceCandidate};
use sprctl_core::util::stable_service_id;
use std::path::Path;

pub struct NodeNpmProvider;

impl NodeNpmProvider {
	pub fn new() -> Self { Self }
}

impl Provider for NodeNpmProvider {
	fn id(&self) -> &'static str { "node-npm" }
	fn kind(&self) -> ServiceKind { ServiceKind::NodeNpm }

	fn detect(&self, dir: &Path) -> Option<ServiceCandidate> {
		let pkg = dir.join("package.json");
		if !pkg.exists() {
			return None;
		}

		// Быстрый фильтр: если это явно не проект (например package.json пустой/битый) — пропускаем.
		let txt = std::fs::read_to_string(&pkg).ok()?;
		if !txt.contains("\"scripts\"") && !txt.contains("\"dependencies\"") {
			return None;
		}

		let name = dir.file_name()?.to_string_lossy().to_string();
		Some(ServiceCandidate {
			root: dir.to_path_buf(),
			name,
			kind: ServiceKind::NodeNpm,
			markers: vec!["package.json".into()],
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
			tags: vec!["node".into(), "npm".into()],
			meta: Default::default(),
		};
		svc.meta.insert("build".into(), "npm".into());
		svc
	}

	fn build_run_command(&self, service: &Service) -> CommandSpec {
		// Выбираем script: dev -> start -> serve -> preview.
		// Это "продуктовая" эвристика: подхватит Vite/Next/Nuxt/CRA и т.п.
		let pkg = service.root.join("package.json");
		let script = pick_npm_script(&pkg).unwrap_or_else(|| "dev".to_string());

		CommandSpec {
			// Windows: npm.cmd обычно прокидывается через PATH как npm, так что ок.
			program: "npm".into(),
			args: vec!["run".into(), script],
			cwd: service.root.clone(),
			env: vec![],
		}
	}
}

fn pick_npm_script(pkg_path: &std::path::Path) -> Option<String> {
	let txt = std::fs::read_to_string(pkg_path).ok()?;
	let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
	let scripts = v.get("scripts")?.as_object()?;

	for k in ["dev", "start", "serve", "preview"] {
		if scripts.contains_key(k) {
			return Some(k.to_string());
		}
	}
	None
}