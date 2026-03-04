pub mod cli;
pub mod tui;

use anyhow::Result;
use sprctl_core::config::load_global_config;
use sprctl_core::discovery::scan::{scan_workspaces, ScanOptions};
use sprctl_core::planner::plan::{ExecutionPlan, Mode, Step, plan_simple};
use sprctl_core::runtime::{Supervisor, Command as RtCmd};
use sprctl_core::domain::model::{Workspace, Service, ServiceRef};
use sprctl_core::util::default_roots;

pub struct App {
	pub cfg: sprctl_core::config::model::GlobalConfig,
	pub registry: sprctl_core::provider_api::ProviderRegistry,
	pub runtime: Supervisor,
	pub workspaces: Vec<Workspace>,
}

impl App {
	pub fn new() -> Result<Self> {
		let cfg = load_global_config()?;
		let registry = sprctl_providers::default_registry();
		let runtime = Supervisor::start();
		Ok(Self { cfg, registry, runtime, workspaces: vec![] })
	}

	pub fn scan(&mut self, roots: Vec<std::path::PathBuf>) -> Result<()> {
		let mut opt = ScanOptions::default();
		opt.max_depth = self.cfg.max_depth;
		opt.excludes.extend(self.cfg.excludes.clone());
		self.workspaces = scan_workspaces(&roots, &self.registry, &opt)?;
		Ok(())
	}

	pub fn roots_from_args_or_config(&self, cli_roots: Vec<std::path::PathBuf>) -> Vec<std::path::PathBuf> {
		if !cli_roots.is_empty() {
			return cli_roots;
		}
		if !self.cfg.roots.is_empty() {
			return self.cfg.roots.iter().map(|s| std::path::PathBuf::from(expand_tilde(s))).collect();
		}
		default_roots()
	}

	pub fn resolve_display(&self, display: &str) -> anyhow::Result<(Workspace, Service)> {
		let (ws_part, svc_part) = display.split_once('/')
			.ok_or_else(|| anyhow::anyhow!("Use <workspace>/<service>"))?;
		let ws = self.workspaces.iter().find(|w| w.label == ws_part)
			.ok_or_else(|| anyhow::anyhow!("workspace not found: {ws_part}"))?;
		let svc = ws.services.iter().find(|s| s.name == svc_part)
			.ok_or_else(|| anyhow::anyhow!("service not found: {svc_part}"))?;
		Ok((ws.clone(), svc.clone()))
	}

	pub fn build_spec(&self, svc: &Service) -> anyhow::Result<sprctl_core::domain::model::CommandSpec> {
		let p = self.registry.provider_for_kind(svc.kind)
			.ok_or_else(|| anyhow::anyhow!("No provider for kind"))?;
		Ok(p.build_run_command(svc))
	}

	pub fn start_one(&self, ws: &Workspace, svc: &Service) -> anyhow::Result<()> {
		let spec = self.build_spec(svc)?;
		let sref = ServiceRef { workspace_id: ws.id.clone(), service_id: svc.id.clone() };
		self.runtime.send(RtCmd::Start { svc: sref, spec })
	}

	pub fn stop_one(&self, sref: ServiceRef) -> anyhow::Result<()> {
		self.runtime.send(RtCmd::Stop { svc: sref })
	}

	pub fn clear_logs(&self, sref: ServiceRef) -> anyhow::Result<()> {
		self.runtime.send(RtCmd::ClearLogs { svc: sref })
	}

	pub fn plan_and_execute(&self, refs: Vec<ServiceRef>, mode: Mode, limit: usize) -> anyhow::Result<()> {
		let plan = plan_simple(refs, mode, limit);
		self.execute_plan(plan)
	}

	pub fn execute_plan(&self, plan: ExecutionPlan) -> anyhow::Result<()> {
		// В продукте: readiness, failure policy, retries.
		for step in plan.steps {
			match step {
				Step::Sequential(list) => {
					for sref in list {
						let (ws, svc) = self.find_by_ref(&sref)?;
						self.start_one(&ws, &svc)?;
					}
				}
				Step::Parallel(list) => {
					for sref in list {
						let (ws, svc) = self.find_by_ref(&sref)?;
						self.start_one(&ws, &svc)?;
					}
				}
			}
		}
		Ok(())
	}

	pub fn find_by_ref(&self, sref: &ServiceRef) -> anyhow::Result<(Workspace, Service)> {
		let ws = self.workspaces.iter().find(|w| w.id == sref.workspace_id)
			.ok_or_else(|| anyhow::anyhow!("workspace not found"))?;
		let svc = ws.services.iter().find(|s| s.id == sref.service_id)
			.ok_or_else(|| anyhow::anyhow!("service not found"))?;
		Ok((ws.clone(), svc.clone()))
	}
}

fn expand_tilde(s: &str) -> String {
	if let Some(rest) = s.strip_prefix("~/") {
		let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
		format!("{home}/{}", rest)
	} else {
		s.to_string()
	}
}