#!/bin/sh
# Cargo builds test programs into one of these two folders.
case "${1%/*}" in
  */deps | */build/*/out) ;;
  *) exec "$@" ;;
esac

fixtures=$(dirname "$0")
temporary_folder=${TMPDIR:-/tmp}
empty_home=$(mktemp -d "${temporary_folder%/}/home-of-the-tests.XXXXXX") \
  || exit 1
trap 'rm -rf "$empty_home"' EXIT

unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN CLAUDE_CODE_OAUTH_TOKEN
unset CODEX_API_KEY CODEX_ACCESS_TOKEN OPENAI_API_KEY
unset GEMINI_API_KEY GOOGLE_API_KEY
unset CLAUDE_CONFIG_DIR CODEX_HOME GEMINI_CLI_HOME
unset GIT_CONFIG_GLOBAL XDG_CONFIG_HOME ZDOTDIR
unset $(git rev-parse --local-env-vars)

case "${1##*/}" in
  node-*) usual_thread_count=24 ;;
  requirements-*) usual_thread_count=10 ;;
  runner-*) usual_thread_count=8 ;;
  *) usual_thread_count=16 ;;
esac
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-$usual_thread_count}"

PATH="$fixtures/stand_in_bin:$fixtures/sandbox_bin:$PATH" \
  HOME="$empty_home" "$@"
