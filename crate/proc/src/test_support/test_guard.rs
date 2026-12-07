use std::cell::RefCell;
use std::rc::Rc;

use ui::{Label, Prose, TaskOutcome, prose};

use crate::error::ProcError;
use crate::guard::Guard;
use crate::program::Program;
use crate::runner::LocalFuture;
use crate::session::{Finished, Session};

pub(crate) type ReleaseList = Rc<RefCell<Vec<Label>>>;

pub(crate) struct TestGuard {
	label: Label,
	program: Option<Program>,
	registered: Option<Box<Self>>,
	release_list: ReleaseList,
	result: Result<(), Prose>,
}

impl TestGuard {
	pub(crate) fn failing(mut self, prose: Prose) -> Self {
		self.result = Err(prose);
		self
	}

	pub(crate) fn new(label: Label, release_list: &ReleaseList) -> Self {
		Self {
			label,
			result: Ok(()),
			program: None,
			registered: None,
			release_list: Rc::clone(release_list),
		}
	}

	pub(crate) fn registering(mut self, guard: Self) -> Self {
		self.registered = Some(Box::new(guard));
		self
	}

	pub(crate) fn running(mut self, program: Program) -> Self {
		self.program = Some(program);
		self
	}
}

impl Guard for TestGuard {
	fn label(&self) -> Label {
		self.label.clone()
	}

	fn release<'guard>(
		self: Box<Self>,
		session: &'guard Session<'_>,
	) -> LocalFuture<'guard, Result<(), Prose>> {
		Box::pin(async move {
			self.release_list.borrow_mut().push(self.label.clone());
			if let Some(guard) = self.registered {
				session.guard(guard);
			}
			let ran = match self.program {
				Some(program) => passed(session.run(self.label, None, program).await),
				None => Ok(()),
			};
			ran.and(self.result)
		})
	}
}

fn passed(finished: Result<Finished, ProcError>) -> Result<(), Prose> {
	if finished.is_ok_and(|done| done.outcome == TaskOutcome::Passed) {
		Ok(())
	} else {
		Err(prose!("release program failed"))
	}
}
