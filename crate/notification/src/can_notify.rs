use app::Environment;
use doctor::is_on_path;

use crate::notify_program::NOTIFY_SEND;

#[must_use]
pub fn can_notify(env: &Environment) -> bool {
	is_on_path(&env.path, NOTIFY_SEND)
}
