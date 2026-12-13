#!/bin/bash
set -euo pipefail

# Alfred provides the secure field or generator value as an action variable.
# Remove it from the exported environment before running any external process.
value="${bwui_secret-}"
unset bwui_secret
binary="${0%/*}/bwui"
if [[ ! -x "$binary" ]]; then
  printf '%s\n' '{"variables":{"bwui_secret":""},"update":{"ids":{"busyLbl":{"text":"Reinstall Bitwarden / 워크플로우를 다시 설치하세요"}}}}'
  exit 0
fi
case "${1-}" in
  unlock|gen-copy) printf '%s' "$value" | "$binary" "$@" ;;
  *) exec "$binary" "$@" ;;
esac
