#!/bin/bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
DIST_DIR="$REPO_DIR/dist"
STAGE_DIR="$DIST_DIR/stage"
OUT_NAME="${OUT_NAME:-Bitwarden.alfredworkflow}"
UNIVERSAL=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --universal) UNIVERSAL=true; shift ;;
    *) echo "Usage: $0 [--universal]" >&2; exit 1 ;;
  esac
done

cd "$REPO_DIR"
# Keep local checkout and Cargo paths out of public binaries, even with spaces.
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+${CARGO_ENCODED_RUSTFLAGS}$'\x1f'}--remap-path-prefix=$HOME=/build"
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR/Vault.alfredui"

if [[ "$UNIVERSAL" == "true" ]]; then
  echo "==> Building universal macOS binary (aarch64 + x86_64)..."
  cargo build --release --locked --target aarch64-apple-darwin
  cargo build --release --locked --target x86_64-apple-darwin
  BIN_SRC="$DIST_DIR/bwui-universal"
  lipo -create \
    "$REPO_DIR/target/aarch64-apple-darwin/release/bwui" \
    "$REPO_DIR/target/x86_64-apple-darwin/release/bwui" \
    -output "$BIN_SRC"
else
  echo "==> Building native release binary..."
  cargo build --release --locked
  BIN_SRC="$REPO_DIR/target/release/bwui"
fi

echo "==> Staging workflow bundle..."
cp -f "$REPO_DIR/workflow/info.plist" "$STAGE_DIR/info.plist"
cp -f "$REPO_DIR/workflow/icon.png" "$STAGE_DIR/icon.png"
cp -f "$REPO_DIR/workflow/Vault.alfredui/ui.json" "$STAGE_DIR/Vault.alfredui/ui.json"
cp -f "$REPO_DIR/workflow/Vault.alfredui/bwui-run.sh" "$STAGE_DIR/Vault.alfredui/bwui-run.sh"
cp -f "$BIN_SRC" "$STAGE_DIR/Vault.alfredui/bwui"
chmod 755 "$STAGE_DIR/Vault.alfredui/bwui-run.sh" "$STAGE_DIR/Vault.alfredui/bwui"

# An ad hoc signature gives both Mach-O slices an integrity check. This
# does not sign with a Developer ID or notarize the download.
codesign --force --sign - --identifier com.creamnuts.alfred.bitwarden.bwui "$STAGE_DIR/Vault.alfredui/bwui"
codesign --verify --strict --all-architectures "$STAGE_DIR/Vault.alfredui/bwui"
rm -f "$DIST_DIR/$OUT_NAME"
(cd "$STAGE_DIR" && zip -X -q -r "$DIST_DIR/$OUT_NAME" .)
(cd "$DIST_DIR" && shasum -a 256 "$OUT_NAME" > "${OUT_NAME}.sha256")
rm -rf "$STAGE_DIR"

echo "==> Packaged: $DIST_DIR/$OUT_NAME"
cat "$DIST_DIR/${OUT_NAME}.sha256"
