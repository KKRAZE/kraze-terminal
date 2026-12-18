# KRAZE Terminal

KRAZE Terminal is a lightweight Rust terminal dashboard for Termux/Android and desktop.

## Source bundle

The complete Rust workspace and Termux packaging files are in [kraze-terminal-source.zip](./kraze-terminal-source.zip).

## Termux install

After the first GitHub Release has a `kraze-termux-aarch64.deb` asset:

```sh
pkg install curl jq
curl -fsSL https://raw.githubusercontent.com/KKRAZE/kraze-terminal/main/scripts/install-termux.sh -o install-kraze.sh
sh install-kraze.sh
```

Run `kraze`. It checks for updates at most once every 12 hours. Run `kraze-update` to check and install a release.

## Publish a release

Push a version tag such as `v0.1.0`. GitHub Actions builds the Android ARM64 Termux package and attaches it to the GitHub Release.

This project is a terminal executable, not an Android APK. The first .deb install is required for package-managed upgrades; an older manually copied binary is not registered with dpkg.
