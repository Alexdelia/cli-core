use std::fs;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::time::Instant;

use clap::{Args, value_parser};

use crate::pace::Pace;
use crate::report::Report;

#[derive(Args)]
pub(crate) struct LineCommand {
	#[arg(long, value_name = "N", help = "number of lines to write")]
	count: u64,
	#[arg(
		long,
		value_name = "LINES_PER_SECOND",
		value_parser = value_parser!(u64).range(1..),
		help = "pace lines at this rate, unpaced when absent"
	)]
	rate: Option<u64>,
	#[arg(
		long,
		value_name = "PATH",
		help = "report in JSON: elapsed_us from first write start to last write end, max_write_us"
	)]
	report: Option<PathBuf>,
}

impl LineCommand {
	pub(crate) fn run(&self) -> io::Result<()> {
		let pace = self.rate.map(Pace::start);
		let mut stdout = io::stdout().lock();
		let mut report = Report::new();
		(1..=self.count)
			.try_for_each(|number| {
				if let Some(active) = pace.as_ref() {
					active.wait_for(number);
				}
				let line = format!("line {number}\n");
				let start = Instant::now();
				stdout
					.write_all(line.as_bytes())
					.map(|()| report.record(start, Instant::now()))
			})
			.map_or_else(Err, |()| self.write_report(&report))
	}

	fn write_report(&self, report: &Report) -> io::Result<()> {
		self.report
			.as_ref()
			.map_or(Ok(()), |path| fs::write(path, report.json()))
	}
}
