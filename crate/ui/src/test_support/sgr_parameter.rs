use anstyle_parse::{Params, Parser, Perform};

const SGR_FINAL: u8 = b'm';

#[derive(Debug, Default)]
struct LastCsi {
	action: u8,
	params: Params,
}

impl Perform for LastCsi {
	fn csi_dispatch(&mut self, params: &Params, _intermediates: &[u8], _ignore: bool, action: u8) {
		self.params = params.clone();
		self.action = action;
	}
}

pub(crate) fn sgr_parameter(parameter: &str) -> Params {
	let mut parser: Parser = Parser::default();
	let mut last = LastCsi::default();
	for byte in format!("\x1b[{parameter}m").bytes() {
		parser.advance(&mut last, byte);
	}
	assert_eq!(last.action, SGR_FINAL, "{parameter:?} is not one SGR");
	last.params
}
