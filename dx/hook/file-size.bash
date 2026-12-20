limit=300
status=0
generated_or_legal_file='(^|/)(Cargo\.lock|flake\.lock|LICENSE)$'
for path in "$@"; do
	if [[ ${path} =~ ${generated_or_legal_file} ]]; then
		continue
	fi
	line_count=$(wc -l <"${path}")
	last_character=$(tail -c 1 -- "${path}")
	if [[ -n ${last_character} ]]; then
		line_count=$((line_count + 1))
	fi
	if ((line_count > limit)); then
		echo "${path}:$((limit + 1)):${line_count} lines, limit ${limit}"
		status=1
	fi
done
exit "${status}"
