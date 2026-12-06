use std::io::{self, Write as _};
use std::net::TcpListener;
use std::thread;

use clap::Args;

const LOOPBACK: &str = "127.0.0.1";
const READY_LINE: &[u8] = b"listening\n";

#[derive(Args)]
pub(crate) struct ListenCommand {
	#[arg(
		long,
		value_name = "N",
		help = "exit after accepting N connections on each port, never when absent"
	)]
	accept_count: Option<usize>,
	#[arg(
		value_name = "PORT",
		required = true,
		help = "loopback ports to listen on"
	)]
	port_list: Vec<u16>,
}

impl ListenCommand {
	pub(crate) fn run(&self) -> io::Result<()> {
		let listener_list = self
			.port_list
			.iter()
			.map(|port| TcpListener::bind((LOOPBACK, *port)))
			.collect::<io::Result<Vec<TcpListener>>>()?;
		let accept_count = self.accept_count.unwrap_or(usize::MAX);
		announced().map(|()| served(&listener_list, accept_count))
	}
}

fn announced() -> io::Result<()> {
	let mut stdout = io::stdout().lock();
	stdout
		.write_all(READY_LINE)
		.map_or_else(Err, |()| stdout.flush())
}

fn served(listener_list: &[TcpListener], accept_count: usize) {
	thread::scope(|scope| {
		listener_list
			.iter()
			.map(|listener| scope.spawn(move || accepted(listener, accept_count)))
			.for_each(drop);
	});
}

fn accepted(listener: &TcpListener, accept_count: usize) {
	for connection in listener.incoming().take(accept_count) {
		drop(connection);
	}
}
