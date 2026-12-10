___APP_FUNCTION___complete() {
	local line=${COMP_LINE} word value gap index last cword=0
	local joined_list=()
	for index in "${!COMP_WORDS[@]}"; do
		word=${COMP_WORDS[index]}
		if [[ -n ${word} ]]; then
			gap=${line%%"${word}"*}
			line=${line#*"${word}"}
		else
			gap=${line}
		fi
		value=${word}
		if ((index == COMP_CWORD)) && [[ -n ${word//:/} ]]; then
			value=$2
		fi
		last=$((${#joined_list[@]} - 1))
		if ((last > 0)) && [[ -z ${gap} ]] && [[ ${word} == :* || ${joined_list[last]} == *: ]]; then
			joined_list[last]+=${value}
		else
			joined_list+=("${value}")
		fi
		if ((index == COMP_CWORD)); then
			cword=$((${#joined_list[@]} - 1))
		fi
	done
	local current=${joined_list[cword]}
	local COMP_WORDS=("${joined_list[@]}") COMP_CWORD=${cword}
	_clap_complete___APP_FUNCTION__ "$1" "${current}" "${joined_list[cword - 1]}"
	local kept=${current%"${current##*:}"}
	COMPREPLY=("${COMPREPLY[@]#"${kept}"}")
}
if [[ "${BASH_VERSINFO[0]}" -eq 4 && "${BASH_VERSINFO[1]}" -ge 4 || "${BASH_VERSINFO[0]}" -gt 4 ]]; then
	complete -o nospace -o bashdefault -o nosort -F ___APP_FUNCTION___complete __APP_NAME__
else
	complete -o nospace -o bashdefault -F ___APP_FUNCTION___complete __APP_NAME__
fi
