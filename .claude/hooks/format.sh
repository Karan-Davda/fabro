#!/usr/bin/env bash
path=$(jq -r '.tool_input.file_path // empty')
if [ -z "$path" ] || [ ! -f "$path" ]; then exit 0; fi
cd "$CLAUDE_PROJECT_DIR" || exit 0
case "$path" in
  *.rs) rustfmt --edition 2024 "$path" 2>/dev/null ;;
  *.py) uvx ruff format "$path" 2>/dev/null ;;
  *.ts|*.tsx)
    p=apps/dashboard/node_modules/.bin/prettier
    [ -x "$p" ] && "$p" --write "$path" 2>/dev/null ;;
esac
exit 0