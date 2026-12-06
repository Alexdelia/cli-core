use std::io;

#[derive(Debug)]
pub enum EventFileError {
	Decode { line: u64 },
	Read(io::Error),
	Schema { expected: u32, found: u32 },
}
