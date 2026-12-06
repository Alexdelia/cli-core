use crate::resource::{Ready, ready};
use crate::test_support::shown::{ansi, plain};
use crate::{Fragment, GlyphMode, Label, Leaf as _, label};

fn ready_of(port_list: &[(Label, u16)]) -> Fragment {
	ready(label!("multi-simu"), port_list)
}

#[test]
fn ready_names_the_process_then_each_role_port() {
	assert_eq!(
		plain(ready_of(&[
			(label!("simulator"), 30002),
			(label!("smtp"), 30003)
		])),
		"ready multi-simu simulator:30002 smtp:30003"
	);
	assert_eq!(plain(ready_of(&[])), "ready multi-simu");
}

#[test]
fn ready_role_is_a_name_and_port_dim_blue() {
	assert_eq!(
		ansi(GlyphMode::Ascii, ready_of(&[(label!("smtp"), 30003)])),
		"ready \u{1b}[35m\u{1b}[1mmulti-simu\u{1b}[0m \u{1b}[35msmtp\u{1b}[0m\u{1b}[2m:\u{1b}[0m\u{1b}[34m\u{1b}[2m30003\u{1b}[0m"
	);
}

#[test]
fn ready_fragment_is_found_by_its_path() {
	assert_eq!(ready_of(&[]).path(), Ready::PATH);
}
