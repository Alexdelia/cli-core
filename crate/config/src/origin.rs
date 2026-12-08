use toml::Table;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
	Default,
	File,
}

impl Origin {
	pub(crate) const fn marker(self) -> &'static str {
		match self {
			Self::Default => "default",
			Self::File => "file",
		}
	}

	pub(crate) fn of(key: &str, table: &Table) -> Self {
		if is_present(key, table) {
			Self::File
		} else {
			Self::Default
		}
	}
}

fn is_present(key: &str, table: &Table) -> bool {
	key.split_once('.').map_or_else(
		|| table.contains_key(key),
		|(section, rest)| {
			table
				.get(section)
				.and_then(toml::Value::as_table)
				.is_some_and(|inner| is_present(rest, inner))
		},
	)
}
