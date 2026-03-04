use crate::domain::model::ServiceRef;

#[derive(Debug, Clone)]
pub enum Event {
	ServiceStarting { svc: ServiceRef },
	ServiceRunning { svc: ServiceRef, pid: u32 },
	ServiceStopped { svc: ServiceRef },
	ServiceFailed { svc: ServiceRef, error: String },
	LogLine { svc: ServiceRef, line: String, is_stderr: bool },
}