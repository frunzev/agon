set -e
version=v24.24.0
case $(uname -m) in
  aarch64)
    system=arm64
    checksum=b6f6681e3560e4d61ffbcd6686e25640624276f4b6b28015647bbeee0fb9a5a8
    ;;
  *)
    system=x64
    checksum=dde10a3a9dc4b3a942ecd0aef322dd9ed3ad869eebe7988cfba8101efd6ea937
    ;;
esac
package=/tmp/node.tar.gz
address=https://nodejs.org/dist/$version/node-$version-linux-$system.tar.gz
curl --silent --show-error --fail --location --retry 3 \
  --output "$package" "$address"
echo "$checksum  $package" | sha256sum --check --status
sudo tar -xzf "$package" -C /usr/local --strip-components=1 --no-same-owner
rm -f "$package"
npm install --global --no-audit --no-fund \
  @anthropic-ai/claude-code @openai/codex
npm cache clean --force
claude --version
codex --version
git --version
sync
