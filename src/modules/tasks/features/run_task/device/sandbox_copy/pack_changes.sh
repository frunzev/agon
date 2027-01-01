set -e
folder=$1
known_head=$2
known_tree=$3
known_snapshot=$4
cd "$HOME/workspace/$folder"
git_folder=$(git rev-parse --absolute-git-dir)
work_folder=$(mktemp -d)
trap 'rm -rf "$work_folder"' EXIT
named=$work_folder/named
cat >"$named"
export GIT_INDEX_FILE="$work_folder/index"
cp "$git_folder/index" "$GIT_INDEX_FILE"
{
  printf '.\0'
  git ls-files --others --exclude-standard -z |
    sed -z -n 's/^\(.*\)\/$/:(exclude,literal)\1/p'
} | git -c advice.addEmbeddedRepo=false add --all \
  --pathspec-from-file=- --pathspec-file-nul
while IFS= read -r path; do
  if [ -f "$path" ]; then
    git add --force -- ":(literal)$path"
  fi
done <"$named"
tree=$(git write-tree --missing-ok)
head=$(git rev-parse --verify --quiet HEAD)
if [ "$tree" = "$known_tree" ] && [ "$head" = "$known_head" ]; then
  echo "$head $tree $known_snapshot"
  exit 0
fi
snapshot=$(echo agon | git commit-tree "$tree" -p "$head")
echo "$head $tree $snapshot"
printf '%s\n%s\n^%s\n^%s\n' "$snapshot" "$head" "$known_head" \
  "$known_snapshot" |
  git pack-objects --revs --stdout --quiet --missing=allow-any
