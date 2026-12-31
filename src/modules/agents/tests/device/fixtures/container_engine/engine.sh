#!/bin/sh
fixtures=$(dirname "$0")
networks="$ENGINE_STATE/networks"
containers="$ENGINE_STATE/containers"
volumes="$ENGINE_STATE/volumes"
runs="$ENGINE_STATE/runs"
tab=$(printf '\t')
mkdir -p "$networks" "$containers" "$volumes" "$runs"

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

create_volume() {
  for volume in "$@"; do :; done
  mkdir -p "$volumes/$volume/data" || exit 1
  find_option --label "$@" > "$volumes/$volume/labels"
  printf '\n' >> "$volumes/$volume/labels"
}

list_volumes() {
  filter=$(find_option --filter "$@")
  case "$filter" in
    label=*) list_labelled "$volumes" "$@" ;;
    name=*)
      for volume in "$volumes"/*"${filter#name=}"*; do
        [ ! -d "$volume" ] || basename "$volume"
      done
      ;;
    *) fail "volumes cannot be filtered by $filter" ;;
  esac
}

remove_volume() {
  for volume in "$@"; do :; done
  for mounted in "$containers"/*/mounts; do
    [ -f "$mounted" ] || continue
    if cut -f 3 "$mounted" | grep -qxF -- "$volumes/$volume/data"; then
      fail "volume $volume is in use"
    fi
  done
  rm -rf "${volumes:?}/$volume"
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
    kill -s KILL -- "-$(cat "$containers/$container/pid")"
    remove_container "$container"
  done
}

describe_reach() {
  if [ "$1" = none ]; then
    return
  fi
  if [ ! -e "$networks/$1/internal" ]; then
    printf '*'
    return
  fi
  for member in "$networks/$1/members"/*; do
    address=$(cat "$containers/$(basename "$member")/address" 2> /dev/null)
    if [ -n "$address" ]; then
      printf '%s ' "${address##*:}"
    fi
  done
}

start_isolated() {
  perl -MPOSIX -e '
    setpgrp;
    if (-t STDIN) {
      local $SIG{TTOU} = "IGNORE";
      POSIX::tcsetpgrp(0, getpgrp);
    }
    $SIG{ALRM} = sub { kill "KILL", -$$ };
    alarm($ENV{CONTAINER_SECONDS} // 300);
    open my $pid_file, ">", shift;
    print $pid_file $$;
    close $pid_file;
    system @ARGV;
    exit($? & 127 ? 128 + ($? & 127) : $? >> 8);
  ' "$containers/$container/pid" sh "$fixtures/isolate.sh" "$@"
}

run_gate() {
  export NODE_OPTIONS="--require=$fixtures/outside_world.js"
  export OUTSIDE_LINK="$containers/$container/linked"
  export OUTSIDE_VISITS="$ENGINE_STATE/visits.txt"
  start_isolated gate "$containers/$container" node "$@" \
    | tee "$containers/$container/address"
}

run_inside() {
  cp "$containers/$container/mounts" "$runs/$container.mounts"
  printf '%s\n' "$run_options" > "$runs/$container.options"
  if [ -z "$entrypoint" ]; then
    start_isolated "$(describe_reach "$network")" "$containers/$container" \
      "$@"
    return
  fi
  start_isolated "$(describe_reach "$network")" "$containers/$container" \
    "$entrypoint" "$@"
}

record_mount() {
  kind=
  source=
  target=
  access=changeable
  remaining="$1,"
  while [ -n "$remaining" ]; do
    field=${remaining%%,*}
    remaining=${remaining#*,}
    case "$field" in
      type=*) kind=${field#type=} ;;
      source=*) source=${field#source=} ;;
      target=*) target=${field#target=} ;;
      readonly) access=readonly ;;
      *) fail "the mount option $field is not simulated" ;;
    esac
  done
  if [ "$kind" = bind ] && [ ! -e "$source" ]; then
    fail "bind source path does not exist: $source"
  fi
  if [ "$kind" = volume ]; then
    source="$volumes/$source/data"
    mkdir -p "$source"
  fi
  printf '%s\n' "$target$tab$kind$tab${source:--}$tab$access" \
    >> "$containers/$container/mounts"
}

record_variable() {
  case "$1" in
    *=*) export "$1" ;;
  esac
  printf '%s\n' "${1%%=*}" >> "$containers/$container/variables"
}

run_container() {
  run_options=$(printf '%s\n' "$@")
  container=$(find_option --name "$@")
  container="${container:-container-$$}"
  network=bridge
  entrypoint=
  mkdir "$containers/$container" || exit 1
  : > "$containers/$container/mounts"
  : > "$containers/$container/variables"
  while :; do
    case "$1" in
      --interactive | --rm | --tty)
        shift
        continue
        ;;
      --read-only)
        : > "$containers/$container/read-only"
        shift
        continue
        ;;
      --cap-drop | --dns | --dns-search | --log-driver | --name) ;;
      --pids-limit | --pull | --security-opt | --sysctl) ;;
      --entrypoint) entrypoint=$2 ;;
      --env) record_variable "$2" ;;
      --label) printf '%s\n' "$2" >> "$containers/$container/labels" ;;
      --mount) record_mount "$2" ;;
      --network) network=$2 ;;
      --workdir) printf '%s' "$2" > "$containers/$container/folder" ;;
      -*) fail "the option $1 is not simulated" ;;
      *) break ;;
    esac
    shift 2
  done
  shift

  if [ "$network" != bridge ] && [ "$network" != none ]; then
    : > "$networks/$network/members/$container" || exit 1
  fi
  if [ -n "$entrypoint" ] && [ "$network" != none ]; then
    run_gate "$@"
  else
    run_inside "$@"
  fi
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
  "volume create") create_volume "$@" ;;
  "volume ls") list_volumes "$@" ;;
  "volume rm") remove_volume "$@" ;;
  "run "*)
    shift
    run_container "$@"
    ;;
  *) fail "the simulated engine does not know $1 $2" ;;
esac
