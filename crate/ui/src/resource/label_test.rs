use crate::{Label, LabelError, label};

#[test]
fn label_rejects_prose() {
	for rejected in ["two words", "", "Git", "-git", "git!"] {
		assert_eq!(
			Label::parse(rejected),
			Err(LabelError {
				rejected: rejected.to_owned()
			})
		);
	}
	for accepted in ["test-preflight", "a.b:c_d", "0"] {
		assert_eq!(Label::parse(accepted).unwrap().as_str(), accepted);
	}
}

#[test]
fn macro_label_equals_parsed() {
	assert_eq!(label!("git"), Label::parse("git").unwrap());
	assert_eq!(Label::from_static("git"), label!("git"));
}

#[test]
#[should_panic(expected = "label must match")]
fn from_static_panics_on_prose_at_runtime() {
	drop(Label::from_static("two words"));
}

#[test]
fn label_serde_is_validated_string() {
	assert_eq!(serde_json::to_string(&label!("git")).unwrap(), r#""git""#);
	assert_eq!(
		serde_json::from_str::<Label>(r#""git""#).unwrap(),
		label!("git")
	);
	let error = serde_json::from_str::<Label>(r#""Git""#).unwrap_err();
	assert_eq!(error.to_string(), r#"invalid label "Git""#);
}
