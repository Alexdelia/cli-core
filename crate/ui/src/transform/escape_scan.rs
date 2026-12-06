use std::mem;

use anstyle_parse::{Params, Parser, Perform};

use super::token::Token;
use crate::visible_char::{is_escaped, push_visible};

const BACKSPACE: u8 = 0x08;
const CARRIAGE_RETURN: u8 = b'\r';
const ERASE_LINE_FINAL: u8 = b'K';
const ERASE_TO_LINE_END: u16 = 0;
const ERASE_WHOLE_LINE: u16 = 2;
const SGR_FINAL: u8 = b'm';
const TAB: u8 = b'\t';

#[derive(Debug, Default)]
struct Scan {
	printed: bool,
	text: String,
	token_list: Vec<Token>,
}

impl Scan {
	fn copy_plain_run<'text>(&mut self, text: &'text str) -> &'text str {
		let (plain, rest) = text.split_at(text.find(is_escaped).unwrap_or(text.len()));
		self.text.push_str(plain);
		rest
	}

	fn finish(mut self) -> Vec<Token> {
		self.flush_text();
		self.token_list
	}

	fn flush_text(&mut self) {
		if !self.text.is_empty() {
			self.token_list.push(Token::Text(mem::take(&mut self.text)));
		}
	}

	fn parse(&mut self, text: &str) {
		let mut parser: Parser = Parser::default();
		let mut rest = text;
		while let Some(character) = rest.chars().next() {
			let (head, tail) = rest.split_at(character.len_utf8());
			self.printed = false;
			for byte in head.bytes() {
				parser.advance(self, byte);
			}
			rest = if self.printed {
				self.copy_plain_run(tail)
			} else {
				tail
			};
		}
	}

	fn push(&mut self, token: Token) {
		self.flush_text();
		self.token_list.push(token);
	}
}

impl Perform for Scan {
	fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _ignore: bool, action: u8) {
		if !intermediates.is_empty() {
			return;
		}
		match (action, params.iter().next()) {
			(SGR_FINAL, _) => self.push(Token::Sgr(Box::new(params.clone()))),
			(ERASE_LINE_FINAL, Some(&[ERASE_TO_LINE_END])) => self.push(Token::EraseToLineEnd),
			(ERASE_LINE_FINAL, Some(&[ERASE_WHOLE_LINE])) => self.push(Token::EraseLine),
			_ => {}
		}
	}

	fn execute(&mut self, byte: u8) {
		match byte {
			BACKSPACE => self.push(Token::Backspace),
			CARRIAGE_RETURN => self.push(Token::CarriageReturn),
			TAB => self.text.push('\t'),
			_ => {}
		}
	}

	fn print(&mut self, character: char) {
		push_visible(&mut self.text, character);
		self.printed = true;
	}
}

pub(super) fn token_list(text: &str) -> Vec<Token> {
	let mut scan = Scan::default();
	let rest = scan.copy_plain_run(text);
	if !rest.is_empty() {
		scan.parse(rest);
	}
	scan.finish()
}
