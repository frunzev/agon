#!/bin/sh
set -f
reach=$1
container=$2
shift 2

if [ "$reach" = gate ] && [ "$(uname)" != Darwin ]; then
  exec "$@"
fi
if [ "$(uname)" = Darwin ] || [ -n "$ENGINE_WITHOUT_MOUNTS" ]; then
  . "$(dirname "$0")/isolate_without_mounts.sh"
fi

doors=$(mktemp -d)
relays=
for port in $reach; do
  [ "$port" != "*" ] || continue
  socat "UNIX-LISTEN:$doors/$port,fork" "TCP:127.0.0.1:$port" &
  relays="$relays $!"
done

is_stand_in() {
  [ -f "$1" ] && [ "$(head -n 1 "$1" | tr -d '\0')" = "#!/bin/sh" ]
}

list_backwards() {
  LC_ALL=C sort -r "$container/mounts"
}

set -- -- sh -c '
  reach=$1
  shift
  relays=
  for port in $reach; do
    [ "$port" != "*" ] || continue
    socat "TCP-LISTEN:$port,bind=127.0.0.1,reuseaddr,fork" \
      "UNIX-CONNECT:/doors/$port" < /dev/null > /dev/null 2>&1 &
    relays="$relays $!"
    socat -u /dev/null "TCP:127.0.0.1:$port,retry=200,interval=0.05"
  done
  "$@"
  ending=$?
  [ -z "$relays" ] || kill $relays
  exit "$ending"
' isolate "$reach" "$@"

if [ -f "$container/folder" ]; then
  set -- --chdir "$(cat "$container/folder")" "$@"
fi
if [ -f "$container/read-only" ]; then
  set -- --remount-ro / "$@"
fi
while read -r name; do
  [ "$name" != PATH ] || continue
  eval "value=\${$name-}"
  set -- --setenv "$name" "$value" "$@"
done < "$container/variables"

mounts=$(mktemp)
list_backwards > "$mounts"
while IFS="$(printf '\t')" read -r target kind source access; do
  case "$kind $access" in
    "tmpfs "*) set -- --tmpfs "$target" "$@" ;;
    *" readonly") set -- --ro-bind "$source" "$target" "$@" ;;
    *) set -- --bind "$source" "$target" "$@" ;;
  esac
done < "$mounts"
rm -f "$mounts"

programs=
set -- --ro-bind "$(readlink -f "$(command -v node)")" /image/node/node "$@"
usual_separators=$IFS
IFS=:
for folder in $PATH; do
  for agent in claude codex gemini; do
    if is_stand_in "$folder/$agent"; then
      image_folder="/image/$agent-${#programs}"
      stand_in_folder=$(dirname "$(readlink -f "$folder/$agent")")
      set -- --ro-bind "$stand_in_folder" "$image_folder" "$@"
      programs="$programs$image_folder:"
    fi
  done
done
IFS=$usual_separators
programs="${programs}/image/node"
if [ -n "$AGENT_RECORDS" ]; then
  set -- --bind "$AGENT_RECORDS" "$AGENT_RECORDS" \
    --setenv AGENT_RECORDS "$AGENT_RECORDS" "$@"
fi
if [ "$reach" != "*" ]; then
  set -- --unshare-net "$@"
elif [ -n "$LD_PRELOAD" ]; then
  set -- --ro-bind "$LD_PRELOAD" "$LD_PRELOAD" \
    --setenv LD_PRELOAD "$LD_PRELOAD" "$@"
fi
printf 'agent:x:%s:%s::/home/agent:/bin/sh\n' "$(id -u)" "$(id -g)" \
  > "$container/passwd"

/usr/bin/bwrap --die-with-parent --unshare-pid --unshare-ipc --unshare-uts \
  --hostname sandbox --clearenv --setenv HOME /home/agent \
  --setenv PATH "$programs:/usr/bin:/bin" --setenv AGENT_PROCESS "$$" \
  --setenv IN_CONTAINER yes \
  --proc /proc --dev /dev --ro-bind /sys /sys --tmpfs /tmp \
  --ro-bind /usr /usr --ro-bind /bin /bin --ro-bind /lib /lib \
  --ro-bind-try /lib64 /lib64 --ro-bind /sbin /sbin \
  --ro-bind-try /etc/alternatives /etc/alternatives \
  --ro-bind-try /etc/ld.so.cache /etc/ld.so.cache \
  --ro-bind-try /etc/ssl /etc/ssl \
  --ro-bind "$container/passwd" /etc/passwd --bind "$doors" /doors \
  --dir /home/agent --dir /workspace --dir /agon/home --dir /agon/login \
  --dir /agon/repositories "$@"
ending=$?
[ -z "$relays" ] || kill $relays
rm -rf "$doors"
exit "$ending"
