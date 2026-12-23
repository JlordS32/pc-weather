#!/usr/bin/env bash
set -euo pipefail
target=$1
echo "PC Weather is built with these open source packages."
tree=$(cargo tree --locked --target "$target" --edges normal --prefix none --format '{p}' | sed 's/ (.*//' | sort -u)
cargo metadata --locked --format-version 1 --filter-platform "$target" |
  jq -r '.packages[] | select(.source) | "\(.name) v\(.version)\t\(.license // "see below")\t\(.manifest_path)"' |
  tr -d '\r' | sort | while IFS=$'\t' read -r package licence manifest; do
    grep -qxF "$package" <<<"$tree" || continue
    folder=$(dirname "${manifest//\\//}")
    printf '\n----------------------------------------\n%s, %s\n\n' "$package" "$licence"
    find "$folder" -maxdepth 1 -type f \( -iname 'licen[cs]e*' -o -iname 'copying*' \) -print0 | sort -z | xargs -0 -r cat
  done
printf '\n----------------------------------------\nNunito font, SIL Open Font License\n\n'
cat assets/font/OFL.txt
