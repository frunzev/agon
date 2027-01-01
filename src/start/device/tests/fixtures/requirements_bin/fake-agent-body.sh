agent_process="${AGENT_PROCESS:-$$}"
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
start="$work/starts/$agent_process"
printf '%s\n' "$agent_program" > "$start.program"
printf '%s\n' "$prompt" > "$start.prompt"
printf '%s\n' "$@" > "$start.arguments"
tell_account > "$start.account" 2> /dev/null
for repository in */; do
  [ -d "$repository" ] || continue
  git -C "$repository" status --porcelain --untracked-files=all
done > "$start.status"
pwd > "$start.unfinished"
mv "$start.unfinished" "$start.folder"

change_files() {
  changed_path=$(sed -n 1p "$work/$1")
  changed_text=$(sed -n 2p "$work/$1")
  for repository in */; do
    mkdir -p "$(dirname "$repository$changed_path")"
    printf '%b\n' "$changed_text" > "$repository$changed_path"
  done
}

link_files() {
  while read -r link_path link_target; do
    for repository in */; do
      mkdir -p "$(dirname "$repository$link_path")"
      ln -s "$link_target" "$repository$link_path"
    done
  done < "$work/$1"
}

run_script() {
  for repository in */; do
    (cd "$repository" && sh "$work/$1") > "$work/$1.output" 2>&1
  done
}

commit_files() {
  for repository in */; do
    git -C "$repository" add --all
    git -C "$repository" -c user.name=Agent -c user.email=agent@example.com \
      -c commit.gpgsign=false commit --quiet --message "$changed_text"
  done
}

finish_request() {
  rm -f "$work/$1"
  : > "$work/changed"
}

merge_newer_commits() {
  newer_branch=$(printf '%s\n' "$prompt" \
    | sed -n 's/^.*Merge \(origin\/[^ ]*\) there.*$/\1/p' | head -n 1)
  [ -n "$newer_branch" ] || return 0
  for repository in */; do
    git -C "$repository" -c user.name=Agent -c user.email=agent@example.com \
      -c commit.gpgsign=false merge --quiet --no-edit "$newer_branch"
  done
}

look_around() {
  env
  cat /proc/self/cgroup /etc/hosts /etc/resolv.conf /etc/passwd
  find /home /etc /tmp -path "$AGENT_RECORDS" -prune -o -print
  find /home /etc /tmp -path "$AGENT_RECORDS" -prune -o \
    -type f -exec cat {} +
  for repository in */; do
    git -C "$repository" config --list
    git -C "$repository" rev-parse --absolute-git-dir --git-common-dir
    git -C "$repository" worktree list
    git -C "$repository" reflog --all
    GIT_NO_LAZY_FETCH=1 git -C "$repository" cat-file \
      --batch-all-objects --batch
  done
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

if [ -n "$IN_CONTAINER" ]; then
  look_around > "$start.seen" 2>&1
fi
if [ -f "$work/probe-request" ]; then
  probe_sandbox
fi
if [ "$agent_program" = codex ]; then
  change_login
fi
merge_newer_commits
announce_session
while [ ! -f "$work/release" ]; do
  if [ -f "$work/log-request" ]; then
    printf '%s\n' "$(cat "$work/log-request")"
    rm -f "$work/log-request"
  fi
  if [ -f "$work/say-request" ]; then
    say "$(cat "$work/say-request")"
    rm -f "$work/say-request"
  fi
  if [ -f "$work/link-request" ]; then
    link_files link-request
    rm -f "$work/link-request"
  fi
  if [ -f "$work/script-request" ]; then
    run_script script-request
    rm -f "$work/script-request"
  fi
  if [ -f "$work/change-request" ]; then
    change_files change-request
    finish_request change-request
  fi
  if [ -f "$work/commit-request" ]; then
    change_files commit-request
    commit_files
    finish_request commit-request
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
