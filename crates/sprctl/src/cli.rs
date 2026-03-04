use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use sprctl_core::planner::plan::Mode;
use sprctl_core::runtime::Command as RtCmd;
use sprctl_core::domain::model::ServiceRef;

use crate::App;

#[derive(Parser, Debug)]
#[command(name="sprctl", version, about="Local orchestration tool (Spring Boot first)")]
pub struct Args {
	#[command(subcommand)]
	pub cmd: Cmd,

	#[arg(long, global = true)]
	pub root: Vec<PathBuf>,

	#[arg(long, global = true)]
	pub limit: Option<usize>,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
	Scan,
	List {
		#[arg(long)]
		flat: bool,
	},
	Run {
		targets: Vec<String>, // "<workspace>/<service>"
		#[arg(long, default_value="seq")]
		mode: String,         // seq|par
	},
	Stop {
		targets: Vec<String>,
		#[arg(long)]
		all: bool,
	},
	Logs {
		target: String,
		#[arg(long)]
		follow: bool,
	},
	Clear {
		target: String,
	},
	Tui,
}

pub fn run(args: Args) -> Result<()> {
	let mut app = App::new()?;
	let roots = app.roots_from_args_or_config(args.root);
	app.scan(roots)?;

	match args.cmd {
		Cmd::Scan => {
			print_scan(&app);
		}
		Cmd::List { flat } => {
			if flat {
				for ws in &app.workspaces {
					for svc in &ws.services {
						println!("{}/{}", ws.label, svc.name);
					}
				}
			} else {
				print_scan(&app);
			}
		}
		Cmd::Run { targets, mode } => {
			let m = parse_mode(&mode)?;
			let limit = args.limit.unwrap_or(app.cfg.parallelism);

			let mut refs = Vec::new();
			for t in targets {
				let (ws, svc) = app.resolve_display(&t)?;
				refs.push(ServiceRef { workspace_id: ws.id, service_id: svc.id });
			}
			app.plan_and_execute(refs, m, limit)?;

			// простой “tail events”
			loop {
				let evt = app.runtime.evt_rx.recv()?;
				println!("{evt:?}");
			}
		}
		Cmd::Stop { targets, all } => {
			if all {
				app.runtime.send(RtCmd::StopAll)?;
				return Ok(());
			}
			for t in targets {
				let (ws, svc) = app.resolve_display(&t)?;
				app.stop_one(ServiceRef { workspace_id: ws.id, service_id: svc.id })?;
			}
		}
		Cmd::Logs { target, follow } => {
			let (ws, svc) = app.resolve_display(&target)?;
			let sref = ServiceRef { workspace_id: ws.id, service_id: svc.id };

			if !follow {
				return Err(anyhow!("Only --follow supported for now (prints from event stream)."));
			}

			loop {
				let evt = app.runtime.evt_rx.recv()?;
				if let sprctl_core::runtime::Event::LogLine { svc, line, is_stderr } = evt {
					if svc == sref {
						if is_stderr { eprintln!("{line}") } else { println!("{line}") }
					}
				}
			}
		}
		Cmd::Clear { target } => {
			let (ws, svc) = app.resolve_display(&target)?;
			let sref = ServiceRef { workspace_id: ws.id, service_id: svc.id };
			app.clear_logs(sref)?;
		}
		Cmd::Tui => {
			crate::tui::run_tui(app)?;
		}
	}

	Ok(())
}

fn parse_mode(s: &str) -> Result<Mode> {
	match s {
		"seq" => Ok(Mode::Seq),
		"par" => Ok(Mode::Par),
		_ => Err(anyhow!("mode must be seq|par")),
	}
}

fn print_scan(app: &App) {
	println!("Found {} workspaces", app.workspaces.len());
	for ws in &app.workspaces {
		println!("{}  ({})", ws.label, ws.root.display());
		for svc in &ws.services {
			println!("  - {}", svc.name);
		}
	}
}