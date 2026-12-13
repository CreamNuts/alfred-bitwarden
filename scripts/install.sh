#!/bin/bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ALFRED_WORKFLOWS_DIR="$HOME/Library/Application Support/Alfred/Alfred.alfredpreferences/workflows"
WF_DEST="$ALFRED_WORKFLOWS_DIR/user.workflow.alfred-bitwarden"

echo "==> Building bwui (release)..."
cd "$REPO_DIR"
cargo build --release --locked

echo "==> Installing workflow to $WF_DEST..."
mkdir -p "$WF_DEST/Vault.alfredui"
# Keep the user's configuration (prefs.plist) if Alfred already created it.
cp -f "$REPO_DIR/workflow/info.plist" "$WF_DEST/info.plist"
cp -f "$REPO_DIR/workflow/icon.png" "$WF_DEST/icon.png"
cp -f "$REPO_DIR/workflow/Vault.alfredui/ui.json" "$WF_DEST/Vault.alfredui/ui.json"
cp -f "$REPO_DIR/workflow/Vault.alfredui/bwui-run.sh" "$WF_DEST/Vault.alfredui/bwui-run.sh"
# Replace the executable atomically so a running auto-lock watcher survives.
cp -f "$REPO_DIR/target/release/bwui" "$WF_DEST/Vault.alfredui/.bwui.$$"
mv -f "$WF_DEST/Vault.alfredui/.bwui.$$" "$WF_DEST/Vault.alfredui/bwui"
chmod 755 "$WF_DEST/Vault.alfredui/bwui-run.sh" "$WF_DEST/Vault.alfredui/bwui"

echo "==> Done. Type 'bw' in Alfred (or press ⌘⇧B)."
