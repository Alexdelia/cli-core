use app::Exit;
use proc::Finished;
use ui::TaskOutcome;

pub fn passed_output(finished: &Finished) -> Result<Vec<u8>, Exit> {
	if finished.outcome == TaskOutcome::Passed {
		Ok(finished.stdout.clone())
	} else {
		Err(Exit::from(finished.end))
	}
}
