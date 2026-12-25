use super::ChildLine;

#[test]
fn child_line_utf8_is_string() {
	let line = ChildLine::new("hello {x}\r\n");
	let encoded = serde_json::to_string(&line).unwrap();
	assert_eq!(encoded, r#""hello {x}\r\n""#);
	assert_eq!(serde_json::from_str::<ChildLine>(&encoded).unwrap(), line);
}

#[test]
fn child_line_invalid_utf8_is_base64() {
	let line = ChildLine::new(vec![0xff, 0xfe, b'a']);
	let encoded = serde_json::to_string(&line).unwrap();
	assert_eq!(encoded, r#"{"base64":"//5h"}"#);
	assert_eq!(serde_json::from_str::<ChildLine>(&encoded).unwrap(), line);
	assert_eq!(line.as_bytes(), [0xff, 0xfe, b'a']);
}

#[test]
fn refilled_child_line_holds_the_last_bytes_only() {
	let mut line = ChildLine::new("a longer line");
	line.refill(b"short");
	assert_eq!(line, ChildLine::new("short"));
}

#[test]
fn child_line_rejects_non_string() {
	drop(serde_json::from_str::<ChildLine>("5").unwrap_err());
}

#[test]
fn child_line_rejects_bad_base64() {
	drop(serde_json::from_str::<ChildLine>(r#"{"base64":"!!"}"#).unwrap_err());
}
