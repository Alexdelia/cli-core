use ui::EnvOverride;

pub(crate) fn pager_override_list() -> Vec<EnvOverride> {
	[
		"PAGER",
		"GIT_PAGER",
		"PSQL_PAGER",
		"MANPAGER",
		"GH_PAGER",
		"SYSTEMD_PAGER",
	]
	.into_iter()
	.map(|name| EnvOverride {
		name: name.to_owned(),
		value: Some("cat".to_owned()),
	})
	.collect()
}
