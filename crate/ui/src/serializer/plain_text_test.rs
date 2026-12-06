use std::path::Path;

use super::plain_text;
use crate::prose;
use crate::resource::path;

#[test]
fn plain_text_renders_each_resource_without_style() {
	assert_eq!(
		plain_text(&prose!("cannot read {}", path::file(Path::new("/x")))),
		"cannot read /x"
	);
}
