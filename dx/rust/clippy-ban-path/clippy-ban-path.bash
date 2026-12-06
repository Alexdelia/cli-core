log=$(mktemp)
trap 'rm -f "${log}"' EXIT

status=0
"$@" >"${log}" 2>&1 || status=$?
cat "${log}"

unreachable_path=$(awk '
	function flush() {
		if (header != "" && (in_config || header ~ /does not refer to an? [a-z]+ |expected an? [a-z ]+, found /)) print block "\n"
		header = ""
		block = ""
		in_config = 0
	}
	{ gsub(/\033\[[0-9;]*m/, "") }
	/^(warning|error)(\[[^]]*\])?: / { flush(); header = $0; block = $0; next }
	/^$/ { flush(); next }
	header != "" {
		block = block "\n" $0
		if ($0 ~ /--> .*clippy\.toml:[0-9]+:[0-9]+$/) in_config = 1
	}
	END { flush() }
' "${log}")

if [[ -n ${unreachable_path} ]]; then
	echo "clippy.toml bans a path clippy cannot reach, so the ban is inactive:" >&2
	echo "${unreachable_path}" >&2
	exit 1
fi
exit "${status}"
