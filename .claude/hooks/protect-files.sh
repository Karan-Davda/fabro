#!/usr/bin/env bash
# Exit 2 blocks the edit. Anything else allows it.
path=$(jq -r '.tool_input.file_path // empty')
[ -z "$path" ] && exit 0
case "$path" in
  *.env.example) exit 0 ;;
  vendor/*|*/vendor/*|data/*|*/data/*|voices/*|*/voices/*|*.env|*.env.*|*/.git/*)
    echo "Blocked: $path is protected. Karan edits this by hand." >&2
    exit 2 ;;
esac
exit 0