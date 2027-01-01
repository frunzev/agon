#!/bin/sh
fixtures=$(dirname "$0")
settings="$ENGINE_STATE/settings"
templates="$ENGINE_STATE/templates.txt"
machines="$ENGINE_STATE/machines"
creations="$ENGINE_STATE/creations"
mkdir -p "$settings" "$machines" "$creations"

fail() {
  printf 'error: %s\n' "$1" >&2
  exit 1
}

require_open_account() {
  [ -f "$ENGINE_STATE/works-without-account" ] ||
    fail "not signed in to Docker"
}

require_machine() {
  [ -d "$machines/$1" ] || fail "sandbox '$1' not found"
}

start_daemon() {
  : >"$ENGINE_STATE/running"
  if [ "$(cat "$settings/feature.optional-login" 2>/dev/null)" = true ]; then
    : >"$ENGINE_STATE/works-without-account"
  fi
}

change_setting() {
  case "$1" in
    feature.optional-login | telemetry.disabled) ;;
    *)
      [ -f "$ENGINE_STATE/works-without-account" ] ||
        fail "administrator settings are unavailable"
      ;;
  esac
  printf '%s' "$2" >"$settings/$1"
}

print_settings() {
  separator='['
  for setting in "$settings"/*; do
    [ -f "$setting" ] || continue
    insisted="$ENGINE_STATE/insisted/$(basename "$setting")"
    [ -f "$insisted" ] || insisted=$setting
    value=$(cat "$insisted")
    case "$value" in
      true | false) ;;
      *) value="\"$value\"" ;;
    esac
    printf '%s{"key":"%s","value":%s}' "$separator" \
      "$(basename "$setting")" "$value"
    separator=,
  done
  printf ']\n'
}

print_rules() {
  [ -f "$ENGINE_STATE/network-closed" ] ||
    fail "global network policy has not been initialized"
  printf '{"rules":['
  for kind in filesystem:read filesystem:write; do
    printf '{"scope":"global","resource_type":"%s",' "$kind"
    printf '"decision":"allow","resources":["**"]},'
  done
  printf '{"scope":"global","resource_type":"network",'
  printf '"decision":"deny","resources":["**"]}'
  if [ -f "$ENGINE_STATE/network-left-open" ]; then
    printf ',{"scope":"global","resource_type":"network",'
    printf '"decision":"allow","resources":["**"]}'
  fi
  if [ $# -gt 1 ]; then
    require_machine "$1"
    while IFS= read -r site; do
      printf ',{"scope":"sandbox:%s","resource_type":"network",' "$1"
      printf '"decision":"allow","resources":["%s"]}' "$site"
    done <"$creations/$1.sites"
  fi
  printf ']}\n'
}

create_machine() {
  printf '%s\n' "$@" >"$ENGINE_STATE/creation.$$"
  machine=
  template=
  while [ $# -gt 0 ]; do
    case "$1" in
      --name) machine=$2 ;;
      --template) template=$2 ;;
      --cpus | --memory | --pull | --skills | --static-mcp) ;;
      --env | --deny-network) ;;
      --no-progress)
        shift
        continue
        ;;
      *) fail "the option $1 is not simulated" ;;
    esac
    shift 2
  done
  if [ -n "$template" ] && ! grep -qxF -- "$template" "$templates"; then
    fail "template $template not found"
  fi
  mkdir "$machines/$machine" || fail "sandbox '$machine' already exists"
  mkdir -p "$machines/$machine/home/workspace" "$machines/$machine/pids"
  mv "$ENGINE_STATE/creation.$$" "$creations/$machine.options"
  : >"$creations/$machine.sites"
}

open_sites() {
  require_machine "$1"
  printf '%s' "$2" | tr ',' '\n' >>"$creations/$1.sites"
  printf '\n' >>"$creations/$1.sites"
}

stop_machine() {
  require_machine "$1"
  for running in "$machines/$1/pids"/*; do
    [ -f "$running" ] || continue
    kill -s KILL "$(basename "$running")" 2>/dev/null
    rm -f "$running"
  done
  : >"$machines/$1/stopped"
}

remove_machines() {
  for machine in "$@"; do
    [ -d "$machines/$machine" ] || fail "sandbox '$machine' not found"
    stop_machine "$machine"
    rm -rf "${machines:?}/$machine"
  done
}

save_template() {
  require_machine "$1"
  [ -f "$machines/$1/stopped" ] || fail "sandbox '$1' still runs"
  printf '%s\n' "$2" >>"$templates"
}

list_templates() {
  [ -f "$templates" ] || return 0
  while IFS= read -r template; do
    printf 'docker.io/library/%s\n' "$template"
  done <"$templates"
}

run_inside() {
  has_terminal=
  folder=/home/agent/workspace
  while :; do
    case "$1" in
      --interactive | --no-progress) ;;
      --tty) has_terminal=yes ;;
      --workdir)
        folder=$2
        shift
        ;;
      *) break ;;
    esac
    shift
  done
  machine=$1
  shift
  if [ ! -d "$machines/$machine" ]; then
    printf "error: sandbox '%s' not found\n" "$machine" >&2
    exit 125
  fi
  rm -f "$machines/$machine/stopped"
  case "$machine" in
    builder.*)
      printf '%s\n' "$3" >"$ENGINE_STATE/installed.txt"
      exit "$(cat "$ENGINE_STATE/install-ending" 2>/dev/null || echo 0)"
      ;;
  esac
  if [ -n "$has_terminal" ]; then
    exec sh "$fixtures/inside.sh" "$machines/$machine" "$folder" "$@"
  fi
  ending_note="$ENGINE_STATE/ending.$$"
  exec 3<&0
  (
    sh "$fixtures/inside.sh" "$machines/$machine" "$folder" "$@"
    echo $? >"$ending_note"
  ) <&3 3<&- &
  inside=$!
  exec 3<&-
  : >"$machines/$machine/pids/$inside"
  wait "$inside"
  rm -f "$machines/$machine/pids/$inside"
  ending=$(cat "$ending_note" 2>/dev/null || echo 137)
  rm -f "$ending_note"
  exit "$ending"
}

[ "$1" = --no-input ] || fail "this stand-in never asks"
shift
printf '%s\n' "$*" | head -n 1 >>"$ENGINE_STATE/calls.txt"
held="$ENGINE_STATE/held.txt"
while [ -f "$held" ]; do
  case "$*" in
    "$(cat "$held")"*) sleep 0.1 ;;
    *) break ;;
  esac
done
refused="$ENGINE_STATE/refused.txt"
if [ -f "$refused" ] && printf '%s\n' "$@" | grep -qxF -f "$refused"; then
  fail "the engine refuses $1"
fi

case "$1 $2" in
  "daemon status")
    printf '{"status":"running","socket":"%s"}\n' \
      "$XDG_STATE_HOME/sandboxd.sock"
    ;;
  "daemon start") start_daemon ;;
  "daemon stop") rm -f "$ENGINE_STATE/running" ;;
  "settings set") change_setting "$3" "$4" ;;
  "settings ls") print_settings ;;
  "policy init")
    require_open_account
    : >"$ENGINE_STATE/network-closed"
    ;;
  "policy ls")
    shift 2
    print_rules "$@"
    ;;
  "policy allow") open_sites "$5" "$6" ;;
  "create shell")
    require_open_account
    shift 2
    create_machine "$@"
    ;;
  "ls --quiet")
    require_open_account
    ls "$machines"
    ;;
  "rm --force")
    shift 2
    remove_machines "$@"
    ;;
  "stop "*) stop_machine "$2" ;;
  "template save") save_template "$3" "$4" ;;
  "template ls")
    require_open_account
    list_templates
    ;;
  "exec "*)
    shift
    run_inside "$@"
    ;;
  *) fail "the simulated engine does not know $1 $2" ;;
esac
