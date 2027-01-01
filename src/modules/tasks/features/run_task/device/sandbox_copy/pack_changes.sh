set -e
folder=$1
known_head=$2
known_tree=$3
known_snapshot=$4
cd "$HOME/workspace/$folder"
git_folder=$(git rev-parse --absolute-git-dir)
work_folder=$(mktemp -d)
trap 'rm -rf "$work_folder"' EXIT
cat >"$work_folder/named"
export GIT_INDEX_FILE="$work_folder/index"
export GIT_NO_LAZY_FETCH=1
cp -p "$git_folder/index" "$GIT_INDEX_FILE"
stage_files() {
  git ls-files --others --exclude-standard -z |
    sed -z -n 's/^\(.*\)\/$/\1/p' >"$work_folder/nested"
  {
    printf '.\0'
    sed -z 's/^/:(exclude,literal)/' "$work_folder/nested"
  } | git add --all "$@" --pathspec-from-file=- --pathspec-file-nul
}
unlock_files() {
  find . -name .git -prune -o \
    ! -type l \( ! -readable -o -type d ! -executable \) \
    -exec "$@" chmod u+rwX {} \;
}
warnings=$work_folder/warnings
if ! stage_files 2>"$warnings" || [ -s "$warnings" ]; then
  unlock_files env || true
  unlock_files sudo -n || true
  stage_files --ignore-errors || true
fi
sed -z "s/^/160000 $known_head\t/" "$work_folder/nested" |
  git update-index -z --index-info
while IFS= read -r path; do
  if [ -f "$path" ]; then
    git add --force -- ":(literal)$path"
  fi
done <"$work_folder/named"
tree=$(git write-tree --missing-ok)
head=$(git rev-parse --verify --quiet HEAD || echo "$known_head")
if [ "$tree" = "$known_tree" ] && [ "$head" = "$known_head" ]; then
  echo "$head $tree $known_snapshot"
  exit 0
fi
snapshot=$(echo agon | git commit-tree "$tree" -p "$head")
echo "$head $tree $snapshot"
git rev-list --objects --missing=allow-any "$snapshot" "$head" \
  "^$known_head" "^$known_snapshot" >"$work_folder/reached"
git diff-tree -r --raw --no-renames "$known_tree" "$tree" \
  >"$work_folder/changed"
{
  cut -d ' ' -f 1 "$work_folder/reached"
  cut -d ' ' -f 4 "$work_folder/changed"
} | sort -u >"$work_folder/wanted"
git cat-file --batch-check='%(objectname)' <"$work_folder/wanted" \
  >"$work_folder/found"
sed '/ missing$/d' "$work_folder/found" |
  git pack-objects --stdout --quiet
