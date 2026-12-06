use crate::test_support::demo_leaf::{DemoLeaf, DemoSecret, DemoSpan, NAME, SECRET};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::{Fragment, FragmentFlag, Piece, Plain, Serializer as _, Span, StyledLine, Tone};

fn plain(fragment: Fragment) -> String {
	Plain::new(&DEMO_BASE).line(&StyledLine {
		piece_list: vec![Piece::Fragment(fragment)],
		tone: Tone::Normal,
	})
}

#[test]
fn fragment_of_a_leaf_holds_path_span_flag_and_value() {
	let leaf = DemoLeaf::new("x");
	let fragment = Fragment::of(&leaf);
	assert_eq!(fragment, Fragment::from(leaf));
	assert_eq!(fragment.path(), "demo");
	assert_eq!(fragment.flag(), FragmentFlag::None);
	assert_eq!(fragment.value(), &serde_json::json!({ "name": "x" }));
	assert_eq!(
		fragment.span_list().last(),
		Some(&Span::Text {
			style: NAME,
			text: "x".to_owned(),
		})
	);
}

#[test]
fn fragment_roundtrips_through_json() {
	let fragment = Fragment::from(DemoLeaf::new("x"));
	let encoded = serde_json::to_string(&fragment).unwrap();
	assert_eq!(
		encoded,
		r#"{"flag":"none","path":"demo","span_list":[{"prefix":{"style":"demo.icon"}},{"text":{"style":"demo.name","text":"x"}}],"value":{"name":"x"}}"#
	);
	assert_eq!(
		serde_json::from_str::<Fragment>(&encoded).unwrap(),
		fragment
	);
}

#[test]
fn diagnostic_flag_roundtrips_through_json() {
	let flag = FragmentFlag::Diagnostic { untouched: true };
	let encoded = serde_json::to_string(&flag).unwrap();
	assert_eq!(encoded, r#"{"diagnostic":{"untouched":true}}"#);
	assert_eq!(
		serde_json::from_str::<FragmentFlag>(&encoded).unwrap(),
		flag
	);
}

#[test]
fn secret_fragment_is_hidden_when_serialized_and_shown_in_memory() {
	let fragment = Fragment::from(DemoSecret::new("s3cret"));
	assert_eq!(fragment.flag(), FragmentFlag::Secret);
	assert_eq!(plain(fragment.clone()), "s3cret");
	assert_eq!(fragment.value(), &serde_json::json!("<hidden>"));
	let encoded = serde_json::to_string(&fragment).unwrap();
	assert!(!encoded.contains("s3cret"), "{encoded}");
	assert_eq!(
		encoded,
		r#"{"flag":"secret","path":"demo_secret","span_list":[{"text":{"style":"demo.secret","text":"<hidden>"}}],"value":"<hidden>"}"#
	);
	let decoded = serde_json::from_str::<Fragment>(&encoded).unwrap();
	assert_eq!(decoded, fragment.redacted());
	assert_eq!(plain(decoded), "<hidden>");
}

#[test]
fn redaction_keeps_mark_and_prefix_of_a_secret() {
	let span_list = vec![
		Span::Prefix { style: SECRET },
		Span::Mark { style: SECRET },
		Span::Text {
			style: SECRET,
			text: "s3cret".to_owned(),
		},
	];
	let fragment = Fragment::from(DemoSpan::new(FragmentFlag::Secret, span_list, "s3cret"));
	assert_eq!(fragment.value(), &serde_json::json!("<hidden>"));
	let redacted = fragment.redacted();
	assert_eq!(redacted.span_list()[..2], fragment.span_list()[..2]);
	assert_eq!(
		redacted.span_list()[2],
		Span::Text {
			style: SECRET,
			text: "<hidden>".to_owned(),
		}
	);
	assert_eq!(redacted.value(), &serde_json::json!("<hidden>"));
}

#[test]
fn redaction_keeps_a_fragment_without_secret() {
	let fragment = Fragment::from(DemoLeaf::new("x"));
	assert_eq!(fragment.redacted(), fragment);
	let diagnostic = Fragment::from(DemoSpan::new(
		FragmentFlag::Diagnostic { untouched: false },
		fragment.span_list().to_vec(),
		"x",
	));
	assert_eq!(diagnostic.redacted(), diagnostic);
}

#[test]
fn secret_fragment_debug_hides_value() {
	let fragment = Fragment::from(DemoSecret::new("s3cret"));
	let shown = format!("{fragment:?}");
	assert!(!shown.contains("s3cret"), "{shown}");
	assert!(shown.contains("<hidden>"), "{shown}");
	let line = format!("{:?}", Piece::Fragment(fragment));
	assert!(!line.contains("s3cret"), "{line}");
	let plain = format!("{:?}", Fragment::from(DemoLeaf::new("x")));
	assert!(plain.contains(r#"text: "x""#), "{plain}");
}
