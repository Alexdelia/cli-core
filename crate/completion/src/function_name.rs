use app::AppId;

#[must_use]
pub fn function_name(app: AppId, suffix: &str) -> String {
	format!("_{}_{suffix}", function_stem(app))
}

pub(crate) fn function_stem(app: AppId) -> String {
	app.name.replace('-', "_")
}
