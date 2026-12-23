use std::path::{Path, PathBuf};

#[must_use]
pub fn project_file(start: &Path, name: &str, ceiling: Option<&Path>) -> Option<PathBuf> {
	let above_ceiling = ceiling
		.filter(|top| start.starts_with(top))
		.and_then(Path::parent);
	start
		.ancestors()
		.take_while(|dir| Some(*dir) != above_ceiling)
		.map(|dir| dir.join(name))
		.find(|file| file.is_file())
}
