# KRAZE Terminal

Lightweight Rust terminal dashboard with separate Android/Termux and desktop binaries sharing one core.

## Termux install

Install dependencies once:

```sh
pkg install curl jq
```

Then install or update KRAZE with one command:

```sh
curl -fsSL https://raw.githubusercontent.com/KKRAZE/kraze-terminal/main/scripts/install-termux.sh | sh
```

Run `kraze`. The launcher checks GitHub for updates at most once every 12 hours. Run `kraze-update` to review and install an update.

The interactive control center supports arrow-key navigation: Up/Down or Left/Right to switch panels immediately, Home/End to jump to the first/last panel, Esc to return to Overview, R to redraw, and Q to quit. Set `KRAZE_NO_TUI=1` to use the plain dashboard output instead.

## Uninstall

Run `kraze-uninstall` and confirm with `y`. Any previous manual binary backup named `kraze.manual-backup` is left untouched. The uninstall removes the KRAZE package only; it does not remove your Termux home files or the curl/jq dependencies.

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
- `kraze-uninstall` - safely remove the Termux package after confirmation

This is a terminal executable, not a graphical APK. The release workflow currently targets Android ARM64 / Termux. A manually copied binary is not registered with dpkg; install the first .deb once to enable package-managed upgrades.
