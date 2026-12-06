root=$1
root_config=${root}/clippy.toml
ban_pattern='\{ path = "([^"]+)"'
own_query='.package.metadata."clippy-subset".own'
shopt -s globstar nullglob dotglob
config_list=("${root}"/**/clippy.toml "${root}"/**/.clippy.toml)
status=0

if [[ ! -f ${root_config} ]]; then
	echo "${root_config}:1:missing, every crate falls back to clippy defaults"
	exit 1
fi
mapfile -t root_line_list <"${root_config}"

declare -A root_ban_set=()
for line in "${root_line_list[@]}"; do
	if [[ ${line} =~ ${ban_pattern} ]]; then
		root_ban_set["${BASH_REMATCH[1]}"]=1
	fi
done

fail() {
	echo "$1"
	status=1
}

check_config() {
	local config=$1 name=${1#"${root}/"} manifest own_type own_text own line own_list expected_list collapsed_list actual_list
	local -A own_set=()
	manifest=${config%/*}/Cargo.toml
	if [[ ! -f ${manifest} ]]; then
		fail "${name}:1:no Cargo.toml beside it to declare ${own_query}"
		return
	fi
	own_type=$(yq --input-format toml --output-format yaml "${own_query} | type" "${manifest}")
	if [[ ${own_type} != '!!seq' ]]; then
		fail "${name}:1:${manifest#"${root}/"} lacks ${own_query}"
		return
	fi
	own_text=$(yq --input-format toml --output-format yaml "${own_query}[]" "${manifest}")
	own_list=()
	if [[ -n ${own_text} ]]; then
		mapfile -t own_list <<<"${own_text}"
	fi
	for own in "${own_list[@]}"; do
		own_set["${own}"]=1
		if [[ -z ${root_ban_set["${own}"]+set} ]]; then
			fail "${name}:1:owns ${own}, not banned in root clippy.toml"
		fi
	done
	expected_list=()
	for line in "${root_line_list[@]}"; do
		if [[ ${line} =~ ${ban_pattern} && -n ${own_set["${BASH_REMATCH[1]}"]+set} ]]; then
			continue
		fi
		expected_list+=("${line}")
	done
	collapsed_list=()
	for line in "${expected_list[@]}"; do
		if [[ ${line} == ']' && ${#collapsed_list[@]} -gt 0 && ${collapsed_list[-1]} == *' = [' ]]; then
			collapsed_list[-1]="${collapsed_list[-1]}]"
		else
			collapsed_list+=("${line}")
		fi
	done
	expected_list=("${collapsed_list[@]}")
	mapfile -t actual_list <"${config}"
	if [[ ${expected_list[*]@Q} != "${actual_list[*]@Q}" ]]; then
		fail "${name}:1:differs from root clippy.toml minus its owned bans"
		diff <(printf '%s\n' "${expected_list[@]}") <(printf '%s\n' "${actual_list[@]}") || true
	fi
}

for config in "${config_list[@]}"; do
	if [[ ${config} != "${root_config}" ]]; then
		check_config "${config}"
	fi
done
exit "${status}"
