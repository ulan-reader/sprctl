use anyhow::Result;

fn main() -> Result<()> {
	// отдельный бинарник, который всегда запускает TUI
	let mut app = sprctl::App::new()?;
	// roots: config/default
	let roots = app.roots_from_args_or_config(vec![]);
	app.scan(roots)?;
	sprctl::tui::run_tui(app)
}