#!/bin/sh
# Runs a program that reaches only the given local ports. The word "gate"
# stands for a program that serves and reaches every port, "*" for one that
# only reaches every port.
set -f
reach=$1
shift

if [ "$(uname)" = Darwin ]; then
  profile="(version 1)(allow default)(deny network*)"
  if [ "$reach" = gate ]; then
    profile="$profile(allow network* (local ip \"localhost:*\"))"
    reach="*"
  fi
  for port in $reach; do
    profile="$profile(allow network-outbound (remote ip \"localhost:$port\"))"
  done
  exec sandbox-exec -p "$profile" "$@"
fi

case "$reach" in
  gate | "*") exec "$@" ;;
esac

doors=$(mktemp -d)
relays=
for port in $reach; do
  socat "UNIX-LISTEN:$doors/$port,fork" "TCP:127.0.0.1:$port" &
  relays="$relays $!"
done
bwrap --die-with-parent --dev-bind / / --unshare-net -- sh -c '
  doors=$1
  reach=$2
  shift 2
  relays=
  for port in $reach; do
    socat "TCP-LISTEN:$port,bind=127.0.0.1,reuseaddr,fork" \
      "UNIX-CONNECT:$doors/$port" < /dev/null > /dev/null 2>&1 &
    relays="$relays $!"
    socat -u /dev/null "TCP:127.0.0.1:$port,retry=200,interval=0.05"
  done
  "$@"
  ending=$?
  [ -z "$relays" ] || kill $relays
  exit "$ending"
' isolate "$doors" "$reach" "$@"
ending=$?
[ -z "$relays" ] || kill $relays
rm -rf "$doors"
exit "$ending"
