#!/data/data/com.termux/files/usr/bin/sh
set -eu
REPO="KKRAZE/kraze-terminal"
API="https://api.github.com/repos/$REPO/releases/latest"
command -v curl >/dev/null 2>&1 || { echo "Install curl first: pkg install curl"; exit 1; }
command -v jq >/dev/null 2>&1 || { echo "Install jq first: pkg install jq"; exit 1; }
pkg install -y dpkg
release="$(curl -fsSL "$API")"
url="$(printf '%s' "$release" | jq -r '.assets[]? | select(.name == "kraze-termux-aarch64.deb") | .browser_download_url' | head -n 1)"
[ -n "$url" ] || { echo "No Termux .deb found in the latest GitHub release."; exit 1; }
tmp="$(mktemp "${TMPDIR:-/data/data/com.termux/files/usr/tmp}/kraze-install.XXXXXX.deb")"
trap 'rm -f "$tmp"' EXIT HUP INT TERM
curl -fL "$url" -o "$tmp"
apt install -y "$tmp"
echo "KRAZE Terminal installed. Run: kraze"
