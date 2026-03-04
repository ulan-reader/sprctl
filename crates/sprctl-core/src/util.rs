use directories::ProjectDirs;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn stable_workspace_id(root: &Path) -> String {
	hex_hash(&canonical_string(root))
}

pub fn stable_service_id(workspace_id: &str, service_root: &Path) -> String {
	hex_hash(&format!("{workspace_id}::{}", canonical_string(service_root)))
}

pub fn short_path_hint(p: &Path, segs: usize) -> String {
	let parts: Vec<_> = p.iter().map(|s| s.to_string_lossy().to_string()).collect();
	if parts.len() <= segs {
		return parts.join(std::path::MAIN_SEPARATOR_STR)
	}
	let tail = &parts[parts.len() - segs..];
	format!("…{}{}", std::path::MAIN_SEPARATOR, tail.join(std::path::MAIN_SEPARATOR_STR))
}

fn canonical_string(p: &Path) -> String {
	let pb = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
	pb.to_string_lossy().to_string()
}

fn hex_hash(s: &str) -> String {
	let mut h = Sha256::new();
	h.update(s.as_bytes());
	hex::encode(h.finalize())
}

pub fn global_config_path() -> Option<PathBuf> {
	let dirs = ProjectDirs::from("dev", "sprctl", "sprctl")?;
	Some(dirs.config_dir().join("config.yaml"))
}

pub fn cache_dir() -> Option<PathBuf> {
	let dirs = ProjectDirs::from("dev", "sprctl", "sprctl")?;
	Some(dirs.cache_dir().to_path_buf())
}

pub fn default_roots() -> Vec<PathBuf> {
	let mut roots = Vec::new();
	if let Some(home) = home_dir() {
		roots.push(home.join("work"));
		roots.push(home.join("projects"));
		roots.push(home.join("dev"));
		roots.push(home.join("code"));
		roots.push(home);
	}
	roots.sort();
	roots.dedup();
	roots.into_iter().filter(|p| p.exists()).collect()
}

fn home_dir() -> Option<PathBuf> {
	std::env::var("USERPROFILE").ok().map(PathBuf::from)
		.or_else(|| std::env::var("HOME").ok().map(PathBuf::from))
}