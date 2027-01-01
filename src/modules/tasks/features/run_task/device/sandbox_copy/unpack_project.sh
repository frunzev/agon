set -e
folder=$1
branch=$2
head=$3
given=$4
default_branch=$5
default_head=$6
shallow_length=$7
hidden_length=$8
name=$9
email=${10}
pushed_head=${11}
project=$HOME/workspace/$folder
mkdir -p "$project"
cd "$project"
git init --quiet --initial-branch "$branch" .
head -c "$shallow_length" >.git/agon-shallow
head -c "$hidden_length" >.git/agon-hidden
if [ -s .git/agon-shallow ]; then
  mv .git/agon-shallow .git/shallow
fi
git config extensions.partialClone origin
git config remote.origin.promisor true
git config remote.origin.partialCloneFilter blob:none
git config user.name "$name"
git config user.email "$email"
git config gc.auto 0
git index-pack --stdin --promisor >/dev/null
git update-ref "refs/heads/$branch" "$head"
if [ -n "$default_head" ]; then
  git update-ref "refs/remotes/origin/$default_branch" "$default_head"
fi
if [ -n "$pushed_head" ]; then
  git update-ref "refs/remotes/origin/$branch" "$pushed_head"
fi
hide_files() {
  if [ -s .git/agon-hidden ]; then
    git update-index -z --skip-worktree --stdin <.git/agon-hidden
  fi
}
git read-tree "$given"
hide_files
git checkout-index --all --quiet
git read-tree "$head"
hide_files
git update-index -q --refresh >/dev/null || true
