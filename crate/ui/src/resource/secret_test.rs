use crate::resource::secret::{Secret, secret};
use crate::resource::word;
use crate::test_support::shown::{line_of, plain};
use crate::{
	Fragment, FragmentFlag, Piece, Plain, Serializer as _, StyledLine, THEME, Tone, prose,
};

fn info_with_secret() -> Vec<Fragment> {
	vec![secret("pw-fake")]
}

#[test]
fn secret_serializes_as_placeholder() {
	let encoded = serde_json::to_string(&info_with_secret()).unwrap();
	assert!(encoded.contains("<hidden>"), "{encoded}");
	assert!(!encoded.contains("pw-fake"), "{encoded}");
}

#[test]
fn secret_read_back_from_json_holds_placeholder() {
	let encoded = serde_json::to_string(&info_with_secret()).unwrap();
	let decoded: Vec<Fragment> = serde_json::from_str(&encoded).unwrap();
	assert_eq!(decoded, vec![secret("<hidden>")]);
}

#[test]
fn secret_debug_hides_value() {
	let shown = format!("{:?}", secret("pw-fake"));
	assert!(!shown.contains("pw-fake"), "{shown}");
	let leaf = format!("{:?}", Secret::new("pw-fake"));
	assert_eq!(leaf, "Secret(<hidden>)");
}

#[test]
fn secret_leaf_serializes_as_placeholder() {
	assert_eq!(
		serde_json::to_string(&Secret::new("pw-fake")).unwrap(),
		r#""<hidden>""#
	);
}

#[test]
fn secret_shows_control_character() {
	assert_eq!(plain(secret("a\tb")), "a\\tb");
}

#[test]
fn secret_renders_value_on_console() {
	assert_eq!(plain(secret("pw-fake")), "pw-fake");
	assert_eq!(secret("pw-fake").flag(), FragmentFlag::Secret);
}

#[test]
fn redacted_line_holds_placeholder() {
	let redacted = line_of(vec![secret("pw-fake")]).redacted();
	assert_eq!(Plain::new(&THEME).line(&redacted), "<hidden>");
}

#[test]
fn redacted_line_keeps_other_resource() {
	let line = line_of(vec![word::more()]);
	assert_eq!(line.redacted(), line);
}

#[test]
fn redacted_line_hides_secret_inside_prose() {
	let line = StyledLine {
		piece_list: vec![Piece::Prose(prose!("password {}", secret("pw-fake")))],
		tone: Tone::Normal,
	};
	assert_eq!(
		Plain::new(&THEME).line(&line.redacted()),
		"password <hidden>"
	);
}
