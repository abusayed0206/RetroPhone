#!/bin/sh
# Downloads the 100 original J2ME games from agneay/j2me-100-games (MIT licence)
# into test-games/. See docs/GAME-LIBRARY.md.
set -eu
cd "$(dirname "$0")/.."

zip_url=https://github.com/agneay/j2me-100-games/releases/download/v1.0.0/j2me-100-games-v1.0.0.zip
zip_sha=eb7f75eff585e9df97c373f0608f8b2ad3c9703a8a41a10eaeffc0ab140591c9
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL "$zip_url" -o "$tmp/pack.zip"
echo "$zip_sha  $tmp/pack.zip" | sha256sum -c -
unzip -q "$tmp/pack.zip" -d "$tmp"

mkdir -p test-games
tab=$(printf '\t')
added=0
tail -n +2 scripts/j2me-100-games.tsv | while IFS="$tab" read -r num title category target sha desc; do
  if [ -f "test-games/$target" ]; then
    continue
  fi
  echo "$sha  $tmp/j2me-100-games/$target" | sha256sum -c - >/dev/null
  cp "$tmp/j2me-100-games/$target" "test-games/$target"
  echo "added test-games/$target"
done
