#!/bin/sh
printf 'Enter the authorization code: '
read -r code
[ -n "$code" ] || exit 1
mkdir -p "$HOME/.gemini"
printf '%s\n' "$code" > "$HOME/.gemini/oauth_creds.json"
while :; do
  sleep 0.1
done
