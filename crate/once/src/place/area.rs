#[derive(Clone, Copy, Debug)]
pub(crate) enum Area {
	Flight,
	Ledger,
	Record,
	Value,
}

impl Area {
	pub(crate) const fn dir_name(self) -> &'static str {
		match self {
			Self::Flight => "flight",
			Self::Ledger => "ledger",
			Self::Record => "record",
			Self::Value => "value",
		}
	}
}
