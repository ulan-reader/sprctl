use anyhow::{anyhow, Result};
use crossbeam_channel::Sender;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::thread;

use crate::domain::model::{CommandSpec, ServiceRef};
use crate::runtime::events::Event;

pub struct ProcessHandle {
	pub child: Child,
}

pub fn spawn_process(
	svc: ServiceRef,
	spec: CommandSpec,
	tx: Sender<Event>,
) -> Result<ProcessHandle> {
	let mut cmd = Command::new(&spec.program);
	cmd.args(&spec.args)
		.current_dir(&spec.cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	for (k, v) in &spec.env {
		cmd.env(k, v);
	}

	let mut child = cmd.spawn().map_err(|e| anyhow!("spawn failed: {e}"))?;
	let pid = child.id();
	tx.send(Event::ServiceRunning { svc: svc.clone(), pid }).ok();

	if let Some(out) = child.stdout.take() {
		let tx2 = tx.clone();
		let svc2 = svc.clone();
		thread::spawn(move || {
			let rdr = BufReader::new(out);
			for line in rdr.lines().flatten() {
				let _ = tx2.send(Event::LogLine { svc: svc2.clone(), line, is_stderr: false });
			}
		});
	}

	if let Some(err) = child.stderr.take() {
		let tx2 = tx.clone();
		let svc2 = svc.clone();
		thread::spawn(move || {
			let rdr = BufReader::new(err);
			for line in rdr.lines().flatten() {
				let _ = tx2.send(Event::LogLine { svc: svc2.clone(), line, is_stderr: true });
			}
		});
	}

	Ok(ProcessHandle { child })
}

pub fn stop_process(mut handle: ProcessHandle) -> Result<()> {
	let _ = handle.child.kill();
	let _ = handle.child.wait();
	Ok(())
}