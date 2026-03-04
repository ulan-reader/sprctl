use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct RingLog {
	cap: usize,
	buf: VecDeque<String>,
}

impl RingLog {
	pub fn new(cap: usize) -> Self {
		Self { cap, buf: VecDeque::new() }
	}

	pub fn push(&mut self, line: String) {
		if self.buf.len() >= self.cap {
			self.buf.pop_front();
		}
		self.buf.push_back(line);
	}

	pub fn clear(&mut self) {
		self.buf.clear();
	}

	pub fn to_string(&self) -> String {
		self.buf.iter().cloned().collect::<Vec<_>>().join("\n")
	}
}