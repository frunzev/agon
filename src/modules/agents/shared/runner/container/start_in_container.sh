login=/agon/login
(
  umask 077
  mkdir -p "$CLAUDE_CONFIG_DIR" "$CODEX_HOME"
  if [ -f "$login/account" ] && [ ! -e "$CODEX_HOME/auth.json" ]; then
    cp "$login/account" "$CODEX_HOME/auth.json"
  fi
) || exit 1
if [ -f "$login/token" ]; then
  CLAUDE_CODE_OAUTH_TOKEN=$(cat "$login/token")
  export CLAUDE_CODE_OAUTH_TOKEN
fi
if [ -f "$login/api-key" ]; then
  ANTHROPIC_API_KEY=$(cat "$login/api-key")
  export ANTHROPIC_API_KEY
fi
exec "$@"
