find_mounted() {
  awk -F '\t' -v target="$1" '$1 == target { print $3 }' "$container/mounts"
}

show_outside() {
  printf '%s\n' "$1" | sed -e "s|/agon/home|$home|g" \
    -e "s|/agon/login|$login|g"
}

home=$(find_mounted /agon/home)
login=$(find_mounted /agon/login)
workspace=$(find_mounted /workspace)
for variable in CLAUDE_CONFIG_DIR CODEX_HOME; do
  eval "value=\${$variable-}"
  case "$value" in
    /agon/home/*) export "$variable=$home${value#/agon/home}" ;;
  esac
done
if [ "$1 $2" = "sh -c" ]; then
  script=$(show_outside "$3")
  shift 3
  set -- sh -c "$script" "$@"
elif [ "$1 $2" = "node -e" ]; then
  script=$(show_outside "$3")
  shift 3
  set -- node -e "$script" "$@"
fi
export IN_CONTAINER=yes
[ -z "$workspace" ] || cd "$workspace" || exit 1

if [ "$(uname)" != Darwin ]; then
  exec "$@"
fi
profile="(version 1)(allow default)(deny network*)"
if [ "$reach" = gate ]; then
  profile="$profile(allow network* (local ip \"localhost:*\"))"
  reach="*"
fi
for port in $reach; do
  profile="$profile(allow network-outbound (remote ip \"localhost:$port\"))"
done
exec sandbox-exec -p "$profile" "$@"
