root=$1
root_manifest=${root}/Cargo.toml
status=0
manifest_list=()

read_toml() {
	yq --input-format toml --output-format yaml "$1" "$2"
}

read_list() {
	local text
	text=$(read_toml "$1" "${root_manifest}")
	if [[ -n ${text} ]]; then
		printf '%s\n' "${text}"
	fi
}

fail() {
	echo "$1"
	status=1
}

check_manifest() {
	local manifest=$1 inherit_lint
	inherit_lint=$(read_toml '.lints.workspace' "${manifest}")
	if [[ ${inherit_lint} != true ]]; then
		fail "${manifest#"${root}/"}:1:lacks [lints] workspace = true, escapes the workspace lint table"
	fi
}

registry_requirement_query='[(.dependencies, .["dev-dependencies"], .["build-dependencies"], .workspace.dependencies, ((.target // {}) | .[] | (.dependencies, .["dev-dependencies"], .["build-dependencies"]))) | select(. != null) | to_entries | .[] | select((.value | type) == "!!str" or ((.value | type) == "!!map" and (.value | has("version")) and (.value | has("path") | not))) | [.key, ((.value | select(type == "!!str")) // .value.version)]] | .[]'
major_only_pattern='^([1-9][0-9]*|0\.[1-9][0-9]*|0\.0\.[1-9][0-9]*)$'

check_requirement() {
	local manifest=$1 name requirement text
	text=$(yq --input-format toml --output-format tsv "${registry_requirement_query}" "${manifest}")
	while IFS=$'\t' read -r name requirement; do
		if [[ -n ${name} && ! ${requirement} =~ ${major_only_pattern} ]]; then
			fail "${manifest#"${root}/"}:1:${name} requires \"${requirement}\", write the latest major only (\"1\", \"0.25\")"
		fi
	done <<<"${text}"
}

collect_member_manifest() {
	local pattern directory pattern_text exclude_text match_text
	local -a pattern_list=() exclude_list=() directory_list=()
	local -A exclude_set=()
	pattern_text=$(read_list '.workspace.members[]')
	exclude_text=$(read_list '.workspace.exclude // [] | .[]')
	mapfile -t pattern_list < <(printf '%s' "${pattern_text}")
	mapfile -t exclude_list < <(printf '%s' "${exclude_text}")
	for directory in "${exclude_list[@]}"; do
		exclude_set["${directory}"]=1
	done
	for pattern in "${pattern_list[@]}"; do
		match_text=$(find "${root}" -path "${root}/${pattern}" -prune -type d)
		mapfile -t directory_list < <(printf '%s' "${match_text}")
		for directory in "${directory_list[@]}"; do
			if [[ -z ${exclude_set["${directory#"${root}/"}"]+set} && -f ${directory}/Cargo.toml ]]; then
				manifest_list+=("${directory}/Cargo.toml")
			fi
		done
	done
}

if [[ ! -f ${root_manifest} ]]; then
	echo "Cargo.toml:1:missing"
	exit 1
fi
workspace_type=$(read_toml '.workspace | type' "${root_manifest}")
package_type=$(read_toml '.package | type' "${root_manifest}")
if [[ ${workspace_type} != '!!map' ]]; then
	echo "Cargo.toml:1:no [workspace], lint.toml has no table to inherit"
	exit 1
fi
if [[ ${package_type} == '!!map' ]]; then
	manifest_list+=("${root_manifest}")
fi
collect_member_manifest
for manifest in "${manifest_list[@]}"; do
	check_manifest "${manifest}"
done
check_requirement "${root_manifest}"
for manifest in "${manifest_list[@]}"; do
	if [[ ${manifest} != "${root_manifest}" ]]; then
		check_requirement "${manifest}"
	fi
done
exit "${status}"
