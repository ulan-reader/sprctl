use anyhow::Result;
use crossterm::{
	event::{self, Event, KeyCode, KeyEventKind},
	terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
	ExecutableCommand,
};
use ratatui::{
	backend::CrosstermBackend,
	layout::{Constraint, Direction, Layout},
	style::{Color, Modifier, Style},
	text::{Line, Text},
	widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
	Frame, Terminal,
};
use sprctl_core::domain::model::ServiceRef;
use sprctl_core::runtime::{Command as RtCmd, Event as RtEvent};
use sprctl_core::runtime::RingLog;

use std::collections::HashMap;
use std::io::stdout;
use std::time::Duration;

use crate::App;

pub fn run_tui(mut app: App) -> Result<()> {
	enable_raw_mode()?;
	stdout().execute(EnterAlternateScreen)?;
	let backend = CrosstermBackend::new(stdout());
	let mut terminal = Terminal::new(backend)?;

	let mut state = UiState::new(&app);
	let mut logs: HashMap<ServiceRef, RingLog> = HashMap::new();
	let mut show_logs = true;

	loop {
		drain_events(&app, &mut logs);
		terminal.draw(|f| draw_ui(f, &mut state, &app, &logs, show_logs))?;

		if event::poll(Duration::from_millis(50))? {
			if let Event::Key(key) = event::read()? {
				if key.kind != KeyEventKind::Press { continue; }
				match key.code {
					KeyCode::Char('q') => {
						let _ = app.runtime.send(RtCmd::StopAll);
						break;
					}
					KeyCode::Down | KeyCode::Char('j') => state.move_sel(1),
					KeyCode::Up | KeyCode::Char('k') => state.move_sel(-1),
					KeyCode::Enter => {
						if let Some((ws, svc)) = state.selected_ws_svc(&app) {
							let spec = app.build_spec(svc)?;
							let sref = ServiceRef { workspace_id: ws.id.clone(), service_id: svc.id.clone() };
							logs.entry(sref.clone()).or_insert_with(|| RingLog::new(2000));
							app.runtime.send(RtCmd::Start { svc: sref, spec })?;
						}
					}
					KeyCode::Char('x') => {
						if let Some(sref) = state.selected_ref(&app) {
							app.runtime.send(RtCmd::Stop { svc: sref })?;
						}
					}
					KeyCode::Char('c') => {
						if let Some(sref) = state.selected_ref(&app) {
							logs.remove(&sref);
							app.runtime.send(RtCmd::ClearLogs { svc: sref })?;
						}
					}
					KeyCode::Char('l') => show_logs = !show_logs,
					_ => {}
				}
			}
		}
	}

	disable_raw_mode()?;
	stdout().execute(LeaveAlternateScreen)?;
	Ok(())
}

fn drain_events(app: &App, logs: &mut HashMap<ServiceRef, RingLog>) {
	while let Ok(evt) = app.runtime.evt_rx.try_recv() {
		if let RtEvent::LogLine { svc, line, is_stderr } = evt {
			let prefix = if is_stderr { "[stderr] " } else { "" };
			logs.entry(svc).or_insert_with(|| RingLog::new(2000)).push(format!("{prefix}{line}"));
		}
	}
}

struct UiState {
	items: Vec<String>, // "<workspace>/<service>"
	list: ListState,
}

impl UiState {
	fn new(app: &App) -> Self {
		let mut items = Vec::new();
		for ws in &app.workspaces {
			for svc in &ws.services {
				items.push(format!("{}/{}", ws.label, svc.name));
			}
		}
		let mut list = ListState::default();
		if !items.is_empty() { list.select(Some(0)); }
		Self { items, list }
	}

	fn move_sel(&mut self, delta: i32) {
		if self.items.is_empty() { return; }
		let cur = self.list.selected().unwrap_or(0) as i32;
		let next = (cur + delta).clamp(0, (self.items.len() - 1) as i32) as usize;
		self.list.select(Some(next));
	}

	fn selected_display(&self) -> Option<&str> {
		let i = self.list.selected()?;
		self.items.get(i).map(|s| s.as_str())
	}

	fn selected_ws_svc<'a>(&self, app: &'a App) -> Option<(&'a sprctl_core::domain::model::Workspace, &'a sprctl_core::domain::model::Service)> {
		let disp = self.selected_display()?;
		let (ws_label, svc_name) = disp.split_once('/')?;
		let ws = app.workspaces.iter().find(|w| w.label == ws_label)?;
		let svc = ws.services.iter().find(|s| s.name == svc_name)?;
		Some((ws, svc))
	}

	fn selected_ref(&self, app: &App) -> Option<ServiceRef> {
		let (ws, svc) = self.selected_ws_svc(app)?;
		Some(ServiceRef { workspace_id: ws.id.clone(), service_id: svc.id.clone() })
	}
}

fn draw_ui(
	frame: &mut Frame,
	state: &mut UiState,
	app: &App,
	logs: &HashMap<ServiceRef, RingLog>,
	show_logs: bool,
) {
	let main = Layout::default()
		.direction(Direction::Horizontal)
		.constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
		.split(frame.area());

	let items: Vec<ListItem> = state.items.iter().map(|s| ListItem::new(Line::from(s.clone()))).collect();
	let list = List::new(items)
		.block(Block::default().title("Services").borders(Borders::ALL))
		.highlight_symbol("➜ ")
		.highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

	frame.render_stateful_widget(list, main[0], &mut state.list);

	let right = Layout::default()
		.direction(Direction::Vertical)
		.constraints([Constraint::Min(0), Constraint::Length(1)])
		.split(main[1]);

	let selected = state.selected_ws_svc(app);

	let content = if show_logs {
		let text = if let Some((ws, svc)) = selected {
			let sref = ServiceRef { workspace_id: ws.id.clone(), service_id: svc.id.clone() };
			logs.get(&sref).map(|r| r.to_string()).unwrap_or_else(|| "No logs yet.".into())
		} else {
			"No selection.".into()
		};
		Paragraph::new(Text::from(text))
			.block(Block::default().title("Logs (l toggle)").borders(Borders::ALL))
	} else {
		let text = if let Some((ws, svc)) = selected {
			format!(
				"Workspace: {}\nRoot: {}\n\nService: {}\nKind: {:?}\nPath: {}\n\nKeys:\nEnter=start  x=stop  c=clear logs  l=toggle  q=quit",
				ws.label,
				ws.root.display(),
				svc.name,
				svc.kind,
				svc.root.display(),
			)
		} else { "No selection.".into() };

		Paragraph::new(text).block(Block::default().title("Info (l toggle)").borders(Borders::ALL))
	};

	frame.render_widget(content, right[0]);

	let bar = Paragraph::new("Enter=start  x=stop  c=clear logs  l=toggle  q=quit")
		.style(Style::default().bg(Color::DarkGray).fg(Color::White));
	frame.render_widget(bar, right[1]);
}