use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::Redaction;

fn canonical_tempdir() -> (tempfile::TempDir, PathBuf) {
	let tmp = tempfile::tempdir().unwrap();
	let base = fs::canonicalize(tmp.path()).unwrap();
	(tmp, base)
}

fn text_of(path: &Path) -> String {
	path.to_string_lossy().into_owned()
}

fn redaction(home: &str, log_root: &str) -> Redaction {
	Redaction::new(Some(PathBuf::from(home)), Some(PathBuf::from(log_root)))
}

#[test]
fn redaction_replaces_prefix_only() {
	let redaction = redaction("/home/a", "/tmp/log");
	assert_eq!(redaction.text("/home/a"), "~");
	assert_eq!(redaction.text("/home/a/x"), "~/x");
	assert_eq!(redaction.text("/home/ab"), "/home/ab");
	assert_eq!(redaction.text("/tmp/log/run"), "<log>/run");
	assert_eq!(redaction.text("/tmp/logs"), "/tmp/logs");
}

#[test]
fn redaction_normalizes_a_trailing_or_doubled_slash() {
	let redaction = redaction("/home/a/", "//tmp//log/");
	assert_eq!(redaction.text("/home/a/x"), "~/x");
	assert_eq!(redaction.text("/home/ab"), "/home/ab");
	assert_eq!(redaction.text("/tmp/log/run"), "<log>/run");
	assert_eq!(redaction.text("/tmp/logs"), "/tmp/logs");
}

#[test]
fn redaction_replaces_log_root_before_home() {
	let redaction = redaction("/home/a", "/home/a/tmp/log");
	assert_eq!(
		redaction.text("/home/a/tmp/log/run /home/a/tmp"),
		"<log>/run ~/tmp"
	);
}

#[test]
fn redaction_replaces_a_path_inside_an_argument() {
	let redaction = redaction("/home/a", "/tmp/log");
	assert_eq!(redaction.text("--out=/tmp/log/x"), "--out=<log>/x");
	assert_eq!(redaction.text("cd /home/a/dev"), "cd ~/dev");
}

#[test]
fn redaction_of_a_byte_slice_matches_text_and_keeps_invalid_utf8() {
	let redaction = redaction("/home/a", "/tmp/log");
	assert_eq!(
		redaction.byte_slice(b"\xff /tmp/log/r /home/a"),
		b"\xff <log>/r ~"
	);
	assert_eq!(redaction.byte_slice(b"\xff\xfe"), b"\xff\xfe");
}

#[test]
fn redaction_without_path_keeps_text() {
	let redaction = Redaction::new(None, None);
	assert_eq!(redaction.text("/home/a/x"), "/home/a/x");
}

#[test]
fn redaction_ignores_a_root_path() {
	let root = || Some(PathBuf::from("/"));
	for redaction in [Redaction::new(root(), None), Redaction::new(None, root())] {
		assert_eq!(redaction.text("/usr/bin"), "/usr/bin");
		assert_eq!(redaction.text("cd / && ls //"), "cd / && ls //");
	}
}

#[test]
fn redaction_ignores_an_empty_path() {
	let redaction = Redaction::new(Some(PathBuf::new()), Some(PathBuf::new()));
	assert_eq!(redaction.text("/home/a/x"), "/home/a/x");
}

#[test]
fn redaction_covers_the_canonical_form_of_a_symlinked_path() {
	let (_tmp, base) = canonical_tempdir();
	fs::create_dir_all(base.join("var/home/a")).unwrap();
	fs::create_dir_all(base.join("var/log")).unwrap();
	symlink(base.join("var/home"), base.join("home")).unwrap();
	symlink(base.join("var/log"), base.join("log")).unwrap();
	let redaction = Redaction::new(Some(base.join("home/a")), Some(base.join("log")));
	for home in [base.join("home/a"), base.join("var/home/a")] {
		assert_eq!(redaction.text(&text_of(&home.join("x"))), "~/x");
	}
	for log_root in [base.join("log"), base.join("var/log")] {
		assert_eq!(redaction.text(&text_of(&log_root.join("run"))), "<log>/run");
	}
}

#[test]
fn redaction_tries_the_longest_form_first() {
	let (_tmp, base) = canonical_tempdir();
	symlink(".", base.join("link")).unwrap();
	let redaction = Redaction::new(Some(base.join("link")), None);
	assert_eq!(redaction.text(&text_of(&base.join("link/x"))), "~/x");
	assert_eq!(redaction.text(&text_of(&base.join("x"))), "~/x");
}

#[test]
fn redaction_keeps_one_prefix_when_the_canonical_form_is_the_same() {
	let (_tmp, base) = canonical_tempdir();
	let redaction = Redaction::new(Some(base.clone()), None);
	assert_eq!(redaction.prefix_count(), 1);
	assert_eq!(redaction.text(&text_of(&base.join("x"))), "~/x");
}
