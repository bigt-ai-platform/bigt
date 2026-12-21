#!/usr/bin/env bash
# Populate the platform npm packages from bigt release tarballs.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <release-assets-directory>" >&2
  exit 2
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
assets="$(cd "$1" && pwd)"

prepare() {
  local package="$1" archive="$2" archived_binary="$3" installed_binary="$4"
  local package_dir="$repo_root/sdk/npm/$package"
  rm -rf "$package_dir/bin"
  mkdir -p "$package_dir/bin"
  tar -xzf "$assets/$archive" -C "$package_dir/bin"
  mv "$package_dir/bin/$archived_binary" "$package_dir/bin/$installed_binary"
  chmod +x "$package_dir/bin/$installed_binary"
}

prepare linux-x64 bigt-linux-x86_64.tar.gz bigt-linux-x86_64 bigt
prepare linux-arm64 bigt-linux-aarch64.tar.gz bigt-linux-aarch64 bigt
prepare darwin-x64 bigt-macos-x86_64.tar.gz bigt-macos-x86_64 bigt
prepare darwin-arm64 bigt-macos-aarch64.tar.gz bigt-macos-aarch64 bigt
prepare win32-x64 bigt-windows-x86_64.tar.gz bigt-windows-x86_64.exe bigt.exe
prepare win32-arm64 bigt-windows-aarch64.tar.gz bigt-windows-aarch64.exe bigt.exe
