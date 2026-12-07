use std::path::Path;

use super::path_prefix::PathPrefix;

struct Home(PathPrefix);

impl Home {
	fn replace(&self, text: &str) -> String {
		String::from_utf8(self.0.replace(text.as_bytes())).unwrap()
	}
}

fn home() -> Home {
	Home(PathPrefix::new(Path::new("/home/a"), "~").unwrap())
}

#[test]
fn path_prefix_replaces_a_whole_path() {
	assert_eq!(home().replace("/home/a"), "~");
	assert_eq!(home().replace("/home/a/x/y"), "~/x/y");
}

#[test]
fn path_prefix_keeps_a_longer_component() {
	assert_eq!(home().replace("/home/ab"), "/home/ab");
	assert_eq!(home().replace("/home/a.bak/x"), "/home/a.bak/x");
	assert_eq!(home().replace("/home/a-b"), "/home/a-b");
}

#[test]
fn path_prefix_keeps_a_path_not_starting_there() {
	assert_eq!(home().replace("/x/home/a"), "/x/home/a");
	assert_eq!(home().replace("x/home/a"), "x/home/a");
	assert_eq!(home().replace("x//home/a"), "x//home/a");
}

#[test]
fn path_prefix_replaces_after_a_run_of_slashes() {
	assert_eq!(
		home().replace("file:///home/a/dev/x.dart:12"),
		"file://~/dev/x.dart:12"
	);
	assert_eq!(home().replace("//home/a"), "/~");
}

#[test]
fn path_prefix_replaces_every_path_inside_a_text() {
	assert_eq!(
		home().replace(r#"{"argv":["cat","/home/a/x"],"cwd":"/home/a"}"#),
		r#"{"argv":["cat","~/x"],"cwd":"~"}"#
	);
	assert_eq!(
		home().replace("--dir=/home/a/x /home/ab:/home/a"),
		"--dir=~/x /home/ab:~"
	);
}

#[test]
fn path_prefix_replaces_inside_a_byte_slice_that_is_not_utf8() {
	let prefix = home().0;
	assert_eq!(prefix.replace(b"\xff/home/a/x\xfe"), b"\xff~/x\xfe");
	assert_eq!(prefix.replace(b"\xff/home/a\xfe"), b"\xff~\xfe");
	assert_eq!(prefix.replace(b"a\xff/home/ab"), b"a\xff/home/ab");
}

#[test]
fn path_prefix_reads_a_multibyte_neighbour_as_a_name_char() {
	assert_eq!(home().replace("\u{e9}/home/a"), "\u{e9}/home/a");
	assert_eq!(home().replace("/home/a\u{e9}"), "/home/a\u{e9}");
	assert_eq!(home().replace("\u{2192}/home/a"), "\u{2192}~");
}
