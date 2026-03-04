use anyhow::{anyhow, Result};
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::collections::HashMap;

use crate::domain::model::{CommandSpec, ServiceRef};
use crate::runtime::events::Event;
use crate::runtime::logs::RingLog;
use crate::runtime::process::{spawn_process, stop_process, ProcessHandle};

#[derive(Debug)]
pub enum Command {
	Start { svc: ServiceRef, spec: CommandSpec },
	Stop { svc: ServiceRef },
	StopMany { svcs: Vec<ServiceRef> },
	StopAll,
	ClearLogs { svc: ServiceRef },
}

pub struct Supervisor {
	cmd_tx: Sender<Command>,
	pub evt_rx: Receiver<Event>,
}

impl Supervisor {
	pub fn start() -> Self {
		let (cmd_tx, cmd_rx) = unbounded::<Command>();
		let (evt_tx, evt_rx) = unbounded::<Event>();
		std::thread::spawn(move || loop_run(cmd_rx, evt_tx));
		Self { cmd_tx, evt_rx }
	}

	pub fn send(&self, cmd: Command) -> Result<()> {
		self.cmd_tx.send(cmd).map_err(|e| anyhow!("send runtime command failed: {e}"))
	}
}

fn loop_run(cmd_rx: Receiver<Command>, evt_tx: Sender<Event>) {
	let mut handles: HashMap<ServiceRef, ProcessHandle> = HashMap::new();
	let mut logs: HashMap<ServiceRef, RingLog> = HashMap::new();
	let cap = 2000usize;

	while let Ok(cmd) = cmd_rx.recv() {
		match cmd {
			Command::Start { svc, spec } => {
				logs.entry(svc.clone()).or_insert_with(|| RingLog::new(cap));
				let _ = evt_tx.send(Event::ServiceStarting { svc: svc.clone() });
				match spawn_process(svc.clone(), spec, evt_tx.clone()) {
					Ok(handle) => { handles.insert(svc, handle); }
					Err(e) => {
						let _ = evt_tx.send(Event::ServiceFailed { svc, error: e.to_string() });
					}
				}
			}
			Command::Stop { svc } => {
				if let Some(h) = handles.remove(&svc) {
					let _ = stop_process(h);
				}
				let _ = evt_tx.send(Event::ServiceStopped { svc });
			}
			Command::StopMany { svcs } => {
				for svc in svcs {
					if let Some(h) = handles.remove(&svc) {
						let _ = stop_process(h);
					}
					let _ = evt_tx.send(Event::ServiceStopped { svc });
				}
			}
			Command::StopAll => {
				for (svc, h) in handles.drain() {
					let _ = stop_process(h);
					let _ = evt_tx.send(Event::ServiceStopped { svc });
				}
			}
			Command::ClearLogs { svc } => {
				if let Some(l) = logs.get_mut(&svc) { l.clear(); }
			}
		}
	}
}