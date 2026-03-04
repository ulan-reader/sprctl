pub mod springboot_maven;
mod node_npm;
mod rust_cargo;

use sprctl_core::provider_api::{ProviderRegistry};
use springboot_maven::SpringBootMavenProvider;
use node_npm::NodeNpmProvider;
use rust_cargo::RustCargoProvider;

pub fn default_registry() -> ProviderRegistry {
	ProviderRegistry::new(vec![
		Box::new(SpringBootMavenProvider::new()),
		Box::new(NodeNpmProvider::new()),
		Box::new(RustCargoProvider::new()),
	])
}