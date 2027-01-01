work_folder=$(mktemp -d) || exit 1
trap 'rm -rf "$work_folder"' EXIT
questions=$work_folder/questions
answers=$work_folder/answers
mkfifo "$questions" "$answers" || exit 1
CODEX_HOME=$HOME/.codex codex app-server \
  <"$questions" >"$answers" 2>/dev/null &
exec 3>"$questions" 4<"$answers"
ask() {
  printf '%s\n' "$1" >&3
}
wait_for_answer() {
  while IFS= read -r answer <&4; do
    case $answer in
      *"\"id\":$1"[,}]*) return ;;
    esac
  done
}
client='{"name":"agon","title":"Agon","version":"1.0.0"}'
ask "{\"method\":\"initialize\",\"id\":0,\"params\":{\"clientInfo\":$client}}"
wait_for_answer 0
ask '{"method":"initialized","params":{}}'
ask '{"method":"account/read","id":1,"params":{"refreshToken":true}}'
wait_for_answer 1
exec 3>&- 4<&-
wait
sync
