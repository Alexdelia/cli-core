use std::fs;

use ui::label;

use crate::real_session::{bash, real_session};

#[test]
fn two_tasks_of_one_label_have_their_own_log_path() {
	let run = real_session(async |session| {
		let (first, second) = tokio::join!(
			session.run(label!("bash"), None, bash("echo first")),
			session.run(label!("bash"), None, bash("echo second")),
		);
		let first_path = session.log_path(first.unwrap().id).await.unwrap();
		let second_path = session.log_path(second.unwrap().id).await.unwrap();
		(
			fs::read_to_string(&first_path).unwrap(),
			fs::read_to_string(&second_path).unwrap(),
			first_path,
			second_path,
			session.run_dir().to_path_buf(),
		)
	});
	let (first, second, first_path, second_path, run_dir) = run.value;
	assert_eq!(first, "first\n");
	assert_eq!(second, "second\n");
	assert_eq!(first_path, run_dir.join("bash.log"));
	assert_eq!(second_path, run_dir.join("bash-2.log"));
	assert!(run_dir.is_absolute());
}
