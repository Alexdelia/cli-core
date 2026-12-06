use crate::test_support::captured::captured;

#[test]
fn json_goes_to_stdout_as_one_line() {
	let mut captured = captured(None);
	let mut machine = captured.stdio.machine();
	machine
		.json(&serde_json::json!({"a": [1_u8, 2_u8]}))
		.unwrap();
	assert_eq!(captured.out.text().unwrap(), "{\"a\":[1,2]}\n");
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn machine_output_reaches_both_stream() {
	let mut captured = captured(None);
	let mut machine = captured.stdio.machine();
	machine.out("eval \"$(x)\"\n").unwrap();
	machine.err("error: unexpected argument\n").unwrap();
	assert_eq!(captured.out.text().unwrap(), "eval \"$(x)\"\n");
	assert_eq!(captured.err.text().unwrap(), "error: unexpected argument\n");
}
