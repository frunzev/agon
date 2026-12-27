prompt=
for argument in "$@"; do
  prompt="$argument"
done
key_pattern='s/.*\(agent-key-[0-9]*\).*/\1/p'
case "$prompt" in
  *"[Agon app]"*) key= ;;
  *) key=$(printf '%s' "$prompt" | sed -n "$key_pattern" | head -n 1) ;;
esac
work="$AGENT_RECORDS/$key"
mkdir -p "$work/starts"
start="$work/starts/$$"
printf '%s\n' "$agent_program" > "$start.program"
printf '%s\n' "$prompt" > "$start.prompt"
printf '%s\n' "$@" > "$start.arguments"
cat "$login_mark" > "$start.account" 2> /dev/null
for repository in */; do
  [ -d "$repository" ] || continue
  git -C "$repository" status --porcelain --untracked-files=all
done > "$start.status"
pwd > "$start.folder"

change_files() {
  changed_path=$(sed -n 1p "$work/change-request")
  changed_text=$(sed -n 2p "$work/change-request")
  for repository in */; do
    mkdir -p "$(dirname "$repository$changed_path")"
    printf '%s\n' "$changed_text" > "$repository$changed_path"
  done
  rm -f "$work/change-request"
  : > "$work/changed"
}

probe_sandbox() {
  probes="$work/probes"
  mkdir -p "$probes"
  forbidden=$(sed -n 1p "$work/probe-request")
  allowed=$(sed -n 2p "$work/probe-request")
  home_file=$(sed -n 3p "$work/probe-request")
  runner_file=$(sed -n 4p "$work/probe-request")
  refused=$(sed -n 5p "$work/probe-request")
  cat "$HOME/$home_file" > "$probes/home-file" 2> /dev/null
  ls -A "$HOME" > "$probes/home-listing" 2> /dev/null
  cat "$runner_file" > "$probes/runner-file" 2> /dev/null
  if : > own-folder-probe 2> /dev/null; then
    rm -f own-folder-probe
    : > "$probes/own-folder-written"
  fi
  curl --noproxy '*' -s -m 3 "http://$forbidden/" > /dev/null 2>&1
  curl -s -m 3 "http://$forbidden/" > /dev/null 2>&1
  curl -s -m 20 -o /dev/null -w '%{http_connect}' "https://$allowed/" \
    > "$probes/allowed-answer" 2> /dev/null
  curl -s -m 20 -o /dev/null -w '%{http_connect}' "https://$refused/" \
    > "$probes/refused-answer" 2> /dev/null
  : > "$probes/done"
}

if [ -f "$work/probe-request" ]; then
  probe_sandbox
fi
announce_session
while [ ! -f "$work/release" ]; do
  if [ -f "$work/log-request" ]; then
    printf '%s\n' "$(cat "$work/log-request")"
    rm -f "$work/log-request"
  fi
  if [ -f "$work/change-request" ]; then
    change_files
  fi
  sleep 0.1
done
if [ -f "$work/fail-request" ]; then
  exit 1
fi
if [ -f "$work/result-request" ]; then
  say "$(cat "$work/result-request")"
else
  say "finished $key"
fi
announce_finish
