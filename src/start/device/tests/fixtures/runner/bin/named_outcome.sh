name_outcome() {
  case "$1" in
    "Your last message does not end"*)
      cat "$AGENT_RECORDS/reminded-outcome.txt" 2> /dev/null
      ;;
    *)
      printf '%s\n' "$1" \
        | sed -n 's/.*please-outcome-\([a-z]*\).*/\1/p' | head -n 1
      ;;
  esac
}
