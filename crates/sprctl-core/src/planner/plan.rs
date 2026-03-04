use crate::domain::model::ServiceRef;

#[derive(Debug, Clone)]
pub enum Step {
	Sequential(Vec<ServiceRef>),
	Parallel(Vec<ServiceRef>),
}

#[derive(Debug, Clone)]
pub struct ExecutionPlan {
	pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy)]
pub enum Mode {
	Seq,
	Par,
}

pub fn plan_simple(selected: Vec<ServiceRef>, mode: Mode, parallelism: usize) -> ExecutionPlan {
	match mode {
		Mode::Seq => ExecutionPlan { steps: vec![Step::Sequential(selected)] },
		Mode::Par => {
			let mut steps = Vec::new();
			let mut chunk = Vec::new();
			for s in selected {
				chunk.push(s);
				if chunk.len() >= parallelism {
					steps.push(Step::Parallel(chunk));
					chunk = Vec::new();
				}
			}
			if !chunk.is_empty() {
				steps.push(Step::Parallel(chunk));
			}
			ExecutionPlan { steps }
		}
	}
}