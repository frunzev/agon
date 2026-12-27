#!/bin/sh
fixtures=$(dirname "$0")
networks="$ENGINE_STATE/networks"
containers="$ENGINE_STATE/containers"
mkdir -p "$networks" "$containers"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

find_option() {
  wanted_option=$1
  shift
  while [ $# -gt 1 ]; do
    if [ "$1" = "$wanted_option" ]; then
      printf '%s' "$2"
      return
    fi
    shift
  done
}

list_labelled() {
  filter=$(find_option --filter "$@")
  for labelled in "$1"/*; do
    if grep -qxF -- "${filter#label=}" "$labelled/labels" 2> /dev/null; then
      basename "$labelled"
    fi
  done
}

create_network() {
  for network in "$@"; do :; done
  mkdir "$networks/$network" || exit 1
  mkdir "$networks/$network/members"
  while [ $# -gt 0 ]; do
    case "$1" in
      --internal) : > "$networks/$network/internal" ;;
      --label) printf '%s\n' "$2" >> "$networks/$network/labels" ;;
    esac
    shift
  done
}

connect_outside() {
  case "$1" in
    bridge | podman) : > "$containers/$2/linked" || exit 1 ;;
    *) fail "network $1 is not simulated" ;;
  esac
}

remove_network() {
  [ -d "$networks/$1" ] || fail "network $1 not found"
  [ -z "$(ls "$networks/$1/members")" ] || fail "$1 has active endpoints"
  rm -r "$networks/$1"
}

remove_container() {
  rm -rf "$containers/$1" "$networks"/*/members/"$1"
}

stop_containers() {
  for container in "$@"; do
    kill -KILL -- "-$(cat "$containers/$container/pid")"
    remove_container "$container"
  done
}

describe_reach() {
  if [ "$1" = none ]; then
    return
  fi
  if [ ! -e "$networks/$1/internal" ]; then
    echo '(allow network-outbound (remote ip "localhost:*"))'
    return
  fi
  for member in "$networks/$1/members"/*; do
    address=$(cat "$containers/$(basename "$member")/address" 2> /dev/null)
    if [ -n "$address" ]; then
      port="${address##*:}"
      echo "(allow network-outbound (remote ip \"localhost:$port\"))"
    fi
  done
}

start_isolated() {
  profile="(version 1)(allow default)(deny network*)$1"
  shift
  perl -e '
    setpgrp;
    alarm 300;
    open my $pid_file, ">", shift;
    print $pid_file $$;
    close $pid_file;
    exec @ARGV;
  ' "$containers/$container/pid" sandbox-exec -p "$profile" "$@"
}

run_gate() {
  export NODE_OPTIONS="--require=$fixtures/outside_world.js"
  export OUTSIDE_LINK="$containers/$container/linked"
  export OUTSIDE_VISITS="$ENGINE_STATE/visits.txt"
  start_isolated '(allow network* (local ip "localhost:*"))
    (allow network-outbound (remote ip "localhost:*"))' node "$@" \
    | tee "$containers/$container/address"
}

run_agent() {
  cd "$task_folder" || exit 1
  start_isolated "$(describe_reach "$network")" "$@"
}

run_container() {
  container=$(find_option --name "$@")
  container="${container:-container-$$}"
  network=bridge
  runner=run_agent
  task_folder=
  mkdir "$containers/$container" || exit 1
  while :; do
    case "$1" in
      --interactive | --read-only | --rm)
        shift
        continue
        ;;
      --cap-drop | --dns | --name | --security-opt | --sysctl | --workdir) ;;
      --entrypoint) runner=run_gate ;;
      --env)
        case "$2" in
          *=*) export "$2" ;;
        esac
        ;;
      --label) printf '%s\n' "$2" >> "$containers/$container/labels" ;;
      --mount)
        source=${2#type=bind,source=}
        task_folder="${task_folder:-${source%%,*}}"
        ;;
      --network) network=$2 ;;
      *) break ;;
    esac
    shift 2
  done
  shift

  if [ "$network" != bridge ] && [ "$network" != none ]; then
    : > "$networks/$network/members/$container" || exit 1
  fi
  "$runner" "$@"
  ending=$?
  remove_container "$container"
  exit "$ending"
}

refused="$ENGINE_STATE/refused.txt"
if [ -f "$refused" ] && printf '%s\n' "$@" | grep -qxF -f "$refused"; then
  fail "the engine refuses $1"
fi

case "$1 $2" in
  "info "* | "image "*) ;;
  "network connect") connect_outside "$3" "$4" ;;
  "network create") create_network "$@" ;;
  "network ls") list_labelled "$networks" "$@" ;;
  "network rm") remove_network "$3" ;;
  "ps "*) list_labelled "$containers" "$@" ;;
  "rm --force")
    shift 2
    stop_containers "$@"
    ;;
  "run "*)
    shift
    run_container "$@"
    ;;
  *) fail "the simulated engine does not know $1 $2" ;;
esac
