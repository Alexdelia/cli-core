use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

use app::AppId;

use crate::render::{show_text, template_text};
use crate::{ConfigEnv, ConfigError, ConfigView, Schema, load};

pub struct SchemaView<S: Schema> {
	env: S::Env,
	schema: PhantomData<fn() -> S>,
}

impl<S: Schema> SchemaView<S> {
	#[must_use]
	pub const fn new(env: S::Env) -> Self {
		Self {
			env,
			schema: PhantomData,
		}
	}
}

impl<S: Schema> ConfigView for SchemaView<S> {
	fn show(&self, app: AppId, env: &ConfigEnv) -> Result<String, ConfigError> {
		load::<S>(app, env, &self.env)
			.map(|loaded| show_text(loaded.config.entry_list(), &loaded.origin))
	}

	fn template(&self) -> String {
		template_text(S::default_entry_list(&self.env))
	}
}

impl<S> Debug for SchemaView<S>
where
	S: Schema,
	S::Env: Debug,
{
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("SchemaView")
			.field("env", &self.env)
			.finish_non_exhaustive()
	}
}
