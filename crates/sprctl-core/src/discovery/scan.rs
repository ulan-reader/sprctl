use crate::domain::model::{Workspace, WorkspaceId};
use crate::provider_api::ProviderRegistry;
use crate::util::{short_path_hint, stable_workspace_id};
use anyhow::Result;
use ignore::WalkBuilder;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ScanOptions {
	pub max_depth: usize,
	pub excludes: Vec<String>,
}

impl Default for ScanOptions {
	fn default() -> Self {
		Self {
			max_depth: 10,
			excludes: vec![
				"**/.git/**".into(),
				"**/target/**".into(),
				"**/node_modules/**".into(),
				"**/.gradle/**".into(),
				"**/.m2/**".into(),
				"**/.idea/**".into(),
				"**/build/**".into(),
				"**/dist/**".into(),
				"**/out/**".into(),
			],
		}
	}
}

pub fn scan_workspaces(
	roots: &[PathBuf],
	registry: &ProviderRegistry,
	opt: &ScanOptions,
) -> Result<Vec<Workspace>> {
	let mut grouped: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
	let mut seen_service_roots: HashSet<PathBuf> = HashSet::new();

	for root in roots {
		if !root.exists() {
			continue;
		}

		let mut builder = WalkBuilder::new(root);
		builder
			.hidden(false)
			.git_ignore(true)
			.git_global(true)
			.git_exclude(true)
			.follow_links(false)
			.max_depth(Some(opt.max_depth));

		builder.filter_entry(|e| {
			// Фильтруем только по имени папки (быстро и надёжно)
			let Some(name) = e.path().file_name().and_then(|s| s.to_str()) else {
				return true;
			};

			// Продуктовые “тяжёлые” папки, которые всегда пропускаем
			!matches!(
                name,
                ".git" | "node_modules" | "target" | ".gradle" | ".idea" | "build" | "dist" | "out" | ".m2"
            )
		});

		for dent in builder.build().flatten() {
			let Some(ft) = dent.file_type() else { continue };
			if !ft.is_dir() { continue; }

			let dir = dent.path();
			if let Some(cand) = registry.detect_any(dir) {
				let svc_root = cand.root.clone();
				if !seen_service_roots.insert(svc_root.clone()) {
					continue;
				}
				let ws_root = find_git_root(&svc_root).unwrap_or_else(|| svc_root.clone());
				grouped.entry(ws_root).or_default().push(svc_root);
			}
		}
	}

	// label disambiguation
	let mut label_counts: std::collections::HashMap<String, usize> = Default::default();
	for ws_root in grouped.keys() {
		let base = base_name(ws_root);
		*label_counts.entry(base).or_insert(0) += 1;
	}

	let mut workspaces = Vec::new();

	for (ws_root, service_dirs) in grouped {
		let ws_id = WorkspaceId(stable_workspace_id(&ws_root));
		let hint = short_path_hint(&ws_root, 3);
		let base = base_name(&ws_root);

		let label = if label_counts.get(&base).copied().unwrap_or(0) > 1 {
			format!("{base} ({hint})")
		} else {
			base
		};

		let mut services = Vec::new();
		for svc_dir in service_dirs {
			if let Some(cand) = registry.detect_any(&svc_dir) {
				if let Some(p) = registry.provider_for_kind(cand.kind) {
					services.push(p.finalize(ws_id.clone(), cand));
				}
			}
		}
		services.sort_by(|a, b| a.name.cmp(&b.name));

		workspaces.push(Workspace {
			id: ws_id,
			label,
			root: ws_root,
			hint,
			services,
		});
	}

	workspaces.sort_by(|a, b| a.label.cmp(&b.label));
	Ok(workspaces)
}

fn base_name(p: &Path) -> String {
	p.file_name().and_then(|s| s.to_str()).unwrap_or("workspace").to_string()
}

fn find_git_root(start: &Path) -> Option<PathBuf> {
	let mut cur = Some(start);
	while let Some(p) = cur {
		if p.join(".git").exists() {
			return Some(p.to_path_buf());
		}
		cur = p.parent();
	}
	None
}