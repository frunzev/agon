umask 077
case $1 in
  /*) note=$1 ;;
  *) note=$HOME/$1 ;;
esac
mkdir -p "$(dirname "$note")" || exit 1
rm -rf "$note.unfinished"
cat >"$note.unfinished" || exit 1
if [ "$(wc -c <"$note.unfinished")" -ne "$2" ]; then
  echo "the note did not arrive completely" >&2
  exit 1
fi
sync
mv -f "$note.unfinished" "$note"
