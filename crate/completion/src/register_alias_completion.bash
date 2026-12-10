__APP_FUNCTION___register_alias_completion() {
	((${#BASH_ALIASES[@]})) || return 0
	complete -F _complete_alias "${!BASH_ALIASES[@]}"
}
