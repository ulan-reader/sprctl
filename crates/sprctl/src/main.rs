use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
	let args = sprctl::cli::Args::parse();
	sprctl::cli::run(args)
}