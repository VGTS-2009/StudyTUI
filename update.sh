#!/bin/sh
# usage: sh update.sh [update|revert|clean]
set -e
cd "$(dirname "$0")"
DATA="$HOME/.studytui"; BK="$HOME/.studytui-backups"
BIN="${CARGO_HOME:-$HOME/.cargo}/bin/studytui"
mkdir -p "$DATA"; pwd > "$DATA/source.txt"
case "${1:-update}" in
update)
  B="$BK/$(date +%Y%m%d-%H%M%S)"; mkdir -p "$B"
  cp -R "$DATA" "$B/data"
  if [ -f "$BIN" ]; then cp "$BIN" "$B/studytui"; fi
  echo "Backup saved in $B"
  git pull --ff-only
  sh studytui/install.sh
  mkdir -p "$DATA/plugins"
  for d in core extra study planning utils; do cp -R "studytui-plugins/$d" "$DATA/plugins/"; done ;;
revert)
  B=$(ls -d "$BK"/2* 2>/dev/null | tail -n 1)
  [ -n "$B" ] || { echo "No backup found"; exit 1; }
  rm -rf "$BK/before-revert"; mv "$DATA" "$BK/before-revert"
  cp -R "$B/data" "$DATA"
  if [ -f "$B/studytui" ]; then rm -f "$BIN"; cp "$B/studytui" "$BIN"; fi
  echo "Restored $B" ;;
clean) rm -rf "$BK"; echo "Backups deleted" ;;
*) echo "usage: sh update.sh [update|revert|clean]"; exit 1 ;;
esac
