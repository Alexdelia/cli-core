use crate::prose_part::ProsePart;
use crate::test_support::demo_leaf::{DemoLeaf, DemoSecret, DemoState};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::{Fragment, Markup, Piece, Plain, Prose, Serializer as _, StyledLine, Tone, prose};

#[test]
fn prose_interleaves() {
	let socket = DemoLeaf::new("/var/run/demo.sock");
	assert_eq!(
		prose!("cannot connect to {}, install demo", socket).into_part_list(),
		[
			ProsePart::Text("cannot connect to ".to_owned()),
			ProsePart::Fragment(Fragment::from(DemoLeaf::new("/var/run/demo.sock"))),
			ProsePart::Text(", install demo".to_owned()),
		]
	);
}

#[test]
fn prose_adjacent_placeholder_and_escape() {
	assert_eq!(
		prose!("{}{} {{x}}", DemoLeaf::new("a"), DemoState::Ok).into_part_list(),
		[
			ProsePart::Fragment(Fragment::from(DemoLeaf::new("a"))),
			ProsePart::Fragment(Fragment::from(DemoState::Ok)),
			ProsePart::Text(" {x}".to_owned()),
		]
	);
}

#[test]
fn prose_without_placeholder_is_one_text() {
	assert_eq!(
		prose!("plain").into_part_list(),
		[ProsePart::Text("plain".to_owned())]
	);
}

#[test]
fn prose_takes_a_fragment_argument() {
	let fragment = Fragment::from(DemoState::Ready);
	assert_eq!(
		prose!("{}", fragment.clone()).into_part_list(),
		[ProsePart::Fragment(fragment)]
	);
}

#[test]
fn prose_piece_renders_resource() {
	let line = StyledLine {
		piece_list: vec![Piece::Prose(prose!(
			"cannot connect to {}",
			DemoLeaf::new("/x.sock")
		))],
		tone: Tone::Normal,
	};
	assert_eq!(
		Plain::new(&DEMO_BASE).line(&line),
		"cannot connect to /x.sock"
	);
	assert_eq!(
		Markup::new(&DEMO_BASE).line(&line),
		"cannot connect to {demo}/x.sock{/}"
	);
}

#[test]
fn prose_serde_roundtrip() {
	let original = prose!("see {}", DemoState::Ok);
	let encoded = serde_json::to_string(&original).unwrap();
	assert_eq!(
		encoded,
		r#"[{"text":"see "},{"fragment":{"flag":"none","path":"demo_state","span_list":[{"mark":{"style":"demo_state.ok"}}],"value":"ok"}}]"#
	);
	assert_eq!(serde_json::from_str::<Prose>(&encoded).unwrap(), original);
}

#[test]
fn prose_with_secret_serializes_hidden() {
	let encoded = serde_json::to_string(&prose!("pw {}", DemoSecret::new("s3cret"))).unwrap();
	assert!(!encoded.contains("s3cret"), "{encoded}");
	assert!(encoded.contains("<hidden>"), "{encoded}");
}
