input=$1
shift
notes=$HOME/.agon
mkdir -p "$notes"
if [ -s "$notes/agent" ]; then
  kill -s KILL -- "-$(cat "$notes/agent")" 2>/dev/null
fi
if [ -f "$notes/environment" ]; then
  . "$notes/environment"
fi
exec 3<&0
if [ "$input" = open ]; then
  rm -f "$notes/input"
  mkfifo -m 600 "$notes/input" || exit 1
  setsid "$@" <"$notes/input" 3<&- &
  agent=$!
  (
    cat <&3 >"$notes/input"
    sleep 20
    kill -s KILL -- "-$agent"
  ) 2>/dev/null &
else
  setsid "$@" </dev/null 3<&- &
  agent=$!
  (
    while read -r _ <&3; do :; done
    kill -s KILL -- "-$agent"
  ) 2>/dev/null &
fi
watcher=$!
echo "$agent" >"$notes/agent"
exec 3<&-
wait "$agent"
ending=$?
rm -f "$notes/agent"
kill "$watcher" 2>/dev/null
exit "$ending"
