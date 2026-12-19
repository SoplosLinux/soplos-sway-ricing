#!/usr/bin/env bash
# Builds the .deb of Soplos Sway Ricing, copies it to the shared Descargas
# folder and removes the target directory of the build.
#
# Usage: ./package.sh

set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEST_DIR="$HOME/Descargas/SoplosApps"
TARGET_DIR="$PROJECT_DIR/src-tauri/target"
DEB_DIR="$TARGET_DIR/release/bundle/deb"

cd "$PROJECT_DIR"
npm run tauri build

DEB="$(find "$DEB_DIR" -maxdepth 1 -name '*.deb' -print -quit)"
[[ -n "$DEB" ]] || { echo "ERROR: no .deb found in $DEB_DIR" >&2; exit 1; }

mkdir -p "$DEST_DIR"
cp "$DEB" "$DEST_DIR/"
echo "Copied: $DEST_DIR/$(basename "$DEB")"

rm -rf "$TARGET_DIR"
echo "Cleaned up: $TARGET_DIR"
