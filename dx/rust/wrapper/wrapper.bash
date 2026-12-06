tool=${DX_WRAPPED_TOOL:?}
subcommand=${DX_WRAPPED_SUBCOMMAND:?}
flag=${DX_WRAPPED_FLAG:?}
config_path=${DX_WRAPPED_CONFIG:?}

if [[ -z ${DX_DIR:-} ]]; then
	echo "missing DX_DIR, exported by the dev shell" >&2
	exit 1
fi

config="${DX_DIR}/${config_path}"
if [[ ! -f ${config} ]]; then
	echo "missing ${config}" >&2
	exit 1
fi

if [[ ${1:-} == "${subcommand}" ]]; then
	shift
fi

exec "${tool}" "${subcommand}" "${flag}" "${config}" "$@"
