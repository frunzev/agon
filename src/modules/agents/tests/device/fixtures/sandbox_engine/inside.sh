#!/bin/sh
set -f
machine=$1
folder=$2
shift 2

is_stand_in() {
  [ -f "$1" ] && [ "$(head -n 1 "$1" | tr -d '\0')" = "#!/bin/sh" ]
}

if [ ! -x /usr/bin/bwrap ]; then
  export HOME="$machine/home" IN_CONTAINER=yes TZ=UTC
  cd "$HOME${folder#/home/agent}" || exit 1
  exec "$@"
fi

programs=
count=0
set -- -- "$@"
usual_separators=$IFS
IFS=:
for place in $PATH; do
  for agent in claude codex gemini; do
    if is_stand_in "$place/$agent"; then
      count=$((count + 1))
      stand_in_folder=$(dirname "$(readlink -f "$place/$agent")")
      set -- --ro-bind "$stand_in_folder" "/image/$count" "$@"
      programs="$programs/image/$count:"
    fi
  done
done
IFS=$usual_separators
if [ -n "$AGENT_RECORDS" ]; then
  set -- --bind "$AGENT_RECORDS" "$AGENT_RECORDS" \
    --setenv AGENT_RECORDS "$AGENT_RECORDS" "$@"
fi
printf 'agent:x:%s:%s::/home/agent:/bin/sh\n' "$(id -u)" "$(id -g)" \
  >"$machine/passwd"

exec /usr/bin/bwrap --die-with-parent --unshare-pid --unshare-ipc \
  --unshare-uts --unshare-net --hostname sandbox --clearenv \
  --setenv HOME /home/agent --setenv PATH "$programs/usr/bin:/bin" \
  --setenv AGENT_PROCESS "$$" --setenv IN_CONTAINER yes --setenv TZ UTC --setenv TERM xterm-256color \
  --proc /proc --dev /dev --tmpfs /tmp \
  --ro-bind /usr /usr --ro-bind /bin /bin --ro-bind /lib /lib \
  --ro-bind-try /lib64 /lib64 --ro-bind /sbin /sbin \
  --ro-bind-try /etc/alternatives /etc/alternatives \
  --ro-bind-try /etc/ld.so.cache /etc/ld.so.cache \
  --ro-bind "$machine/passwd" /etc/passwd \
  --bind "$machine/home" /home/agent --chdir "$folder" "$@"
