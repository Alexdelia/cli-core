mod fake_tool;
mod line_command;
mod listen_command;
mod pace;
#[cfg(test)]
mod pace_test;
mod report;
#[cfg(test)]
mod report_test;
mod tool_command;

use std::io;

use clap::Parser as _;

use crate::fake_tool::FakeTool;

fn main() -> io::Result<()> {
	FakeTool::parse().run()
}
