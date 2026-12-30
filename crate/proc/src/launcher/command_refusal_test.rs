use std::fs;
use std::io;
use std::path::Path;

use ui::{Piece, Plain, Serializer as _, StyledLine, THEME, Tone};

use super::command_refusal::command_refusal;
use crate::runner::SpawnError;

fn shown(executable: &Path) -> String {
	let error = SpawnError::from_io(io::Error::from(io::ErrorKind::NotFound));
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Prose(command_refusal(
			executable.as_os_str(),
			&error,
		))],
		tone: Tone::Normal,
	})
}

#[test]
fn script_is_refused_by_the_name_of_its_missing_interpreter() {
	let tmp = tempfile::tempdir().unwrap();
	let script = tmp.path().join("tool");
	fs::write(&script, "#!/lost/interpreter\n").unwrap();
	assert_eq!(
		shown(&script),
		format!(
			"cannot run {tool}: its interpreter /lost/interpreter is missing",
			tool = script.display()
		)
	);
}

#[test]
fn every_other_command_is_refused_by_the_io_error() {
	assert_eq!(
		shown(Path::new("/lost/tool")),
		"cannot run /lost/tool: entity not found"
	);
}
