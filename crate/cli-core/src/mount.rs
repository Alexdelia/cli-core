use std::fmt::{self, Debug, Formatter};
#[cfg(not(any(feature = "config", feature = "doctor", feature = "shell")))]
use std::marker::PhantomData;

#[cfg(feature = "config")]
use config::{ConfigView, EmptyView};
#[cfg(feature = "doctor")]
use doctor::Probe;

pub struct Mount<'mount> {
	#[cfg(feature = "config")]
	pub config: &'mount dyn ConfigView,
	#[cfg(not(any(feature = "config", feature = "doctor", feature = "shell")))]
	pub marker: PhantomData<&'mount ()>,
	#[cfg(feature = "doctor")]
	pub probe_list: &'mount [&'mount dyn Probe],
	#[cfg(feature = "shell")]
	pub shell_extra: &'mount [&'static str],
}

impl Mount<'_> {
	pub const DEFAULT: Self = Self {
		#[cfg(feature = "config")]
		config: &EmptyView,
		#[cfg(not(any(feature = "config", feature = "doctor", feature = "shell")))]
		marker: PhantomData,
		#[cfg(feature = "doctor")]
		probe_list: &[],
		#[cfg(feature = "shell")]
		shell_extra: &[],
	};
}

impl Debug for Mount<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Mount").finish_non_exhaustive()
	}
}
