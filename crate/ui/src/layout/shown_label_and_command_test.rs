use super::shown_label_and_command::{names_the_program, shown_label_and_command};
use crate::resource::{self, Command};
use crate::{Fragment, label};

fn command(argv: &[&str]) -> Command {
	Command::from(argv)
}

#[test]
fn label_equal_to_the_program_file_name_is_left_out() {
	let command = command(&["/bin/sh", "-c", "x"]);
	assert!(names_the_program(&label!("sh"), Some(&command)));
	assert_eq!(
		shown_label_and_command(&label!("sh"), Some(&command)),
		[Fragment::from(command.clone())]
	);
	assert_eq!(
		shown_label_and_command(&label!("escape"), Some(&command)),
		[resource::label(label!("escape")), Fragment::from(command)]
	);
}

#[test]
fn label_without_a_command_is_kept() {
	assert!(!names_the_program(&label!("build"), None));
	assert!(!names_the_program(&label!("build"), Some(&command(&[]))));
	assert_eq!(
		shown_label_and_command(&label!("build"), None),
		[resource::label(label!("build"))]
	);
}
