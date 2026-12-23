use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::project_file;

const NAME: &str = "demo-project.toml";

struct Project {
	_dir: TempDir,
	nested: PathBuf,
	root: PathBuf,
}

impl Project {
	fn new() -> Self {
		let dir = TempDir::new().unwrap();
		let root = dir.path().join("project");
		let nested = root.join("crate").join("app");
		fs::create_dir_all(&nested).unwrap();
		Self {
			_dir: dir,
			nested,
			root,
		}
	}
}

fn written(dir: &Path) -> PathBuf {
	let file = dir.join(NAME);
	fs::write(&file, "").unwrap();
	file
}

#[test]
fn file_of_the_start_wins_over_a_parent() {
	let project = Project::new();
	let _parent = written(&project.root);
	let nearest = written(&project.nested);
	assert_eq!(project_file(&project.nested, NAME, None), Some(nearest));
}

#[test]
fn file_is_found_from_a_subdirectory() {
	let project = Project::new();
	let file = written(&project.root);
	assert_eq!(project_file(&project.nested, NAME, None), Some(file));
}

#[test]
fn ceiling_itself_is_searched() {
	let project = Project::new();
	let file = written(&project.root);
	for start in [&project.nested, &project.root] {
		assert_eq!(
			project_file(start, NAME, Some(&project.root)).as_ref(),
			Some(&file)
		);
	}
}

#[test]
fn file_above_the_ceiling_is_not_found() {
	let project = Project::new();
	let _above = written(&project.root);
	let ceiling = project.nested.parent();
	assert_eq!(project_file(&project.nested, NAME, ceiling), None);
}

#[test]
fn ceiling_outside_the_start_does_not_stop_the_search() {
	let project = Project::new();
	let file = written(&project.root);
	let sibling = project.root.join("doc");
	assert_eq!(
		project_file(&project.nested, NAME, Some(&sibling)),
		Some(file)
	);
}

#[test]
fn directory_with_the_name_does_not_match() {
	let project = Project::new();
	let file = written(&project.root);
	fs::create_dir_all(project.nested.join(NAME)).unwrap();
	assert_eq!(project_file(&project.nested, NAME, None), Some(file));
}

#[test]
fn link_to_a_file_matches_without_being_resolved() {
	let project = Project::new();
	let target = project.root.join("shared.toml");
	fs::write(&target, "").unwrap();
	let link = project.root.join(NAME);
	symlink(&target, &link).unwrap();
	assert_eq!(project_file(&project.nested, NAME, None), Some(link));
}

#[test]
fn missing_file_is_none_up_to_the_root() {
	let project = Project::new();
	assert_eq!(project_file(&project.nested, NAME, None), None);
	assert_eq!(
		project_file(&project.nested, NAME, Some(Path::new("/"))),
		None
	);
}
