# KRAZE Terminal

Lightweight Rust terminal dashboard with separate Android/Termux and desktop binaries sharing one core.

## Termux install

After the first GitHub Release contains `kraze-termux-aarch64.deb`:

```sh
pkg install curl jq
curl -fsSL https://raw.githubusercontent.com/KKRAZE/kraze-terminal/main/scripts/install-termux.sh -o install-kraze.sh
sh install-kraze.sh
```

Then run `kraze`. The launcher checks GitHub for updates at most once every 12 hours. Run `kraze-update` to review and install an update.

## Publishing a release

Push a version tag such as `v0.1.0`. GitHub Actions builds the Android ARM64 binary, packages it as `kraze-termux-aarch64.deb`, and attaches it to the GitHub Release.

## Build from source

```sh
cargo build --release -p kraze-mobile
cargo build --release -p kraze-desktop
```

## Commands

- `kraze` - dashboard
- `kraze ksys` - system information
- `kraze knet` - network information
- `kraze kstorage` - storage information
- `kraze kbat` - battery information
- `kraze khelp` - help
- `kraze kversion` - version
- `kraze-update` - check and install a newer GitHub release

This is a terminal executable, not a graphical APK. The release workflow currently targets Android ARM64 / Termux. A manually copied binary is not registered with dpkg; install the first .deb once to enable package-managed upgrades.
