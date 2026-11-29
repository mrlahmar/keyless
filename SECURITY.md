# Security

## What Keyless does with your keystrokes

To pause the keyboard, Keyless sees every key event and decides in memory whether to let
it through. It keeps only which keys are currently held down, so that every key press
gets its matching release.

- **Windows:** a low-level keyboard hook. Code: `crates/keyless-platform/src/windows/blocker.rs`.
- **Linux:** Keyless reads the keyboards in `/dev/input` and passes allowed keys on
  through a virtual keyboard. Code: `crates/keyless-platform/src/linux/blocker.rs`.

Both use `crates/keyless-core/src/keyboard.rs` to decide.

## Privacy

Keyless never records, stores or sends keystrokes. It has no telemetry and doesn't
collect any personal data.

It writes only:

- its settings file: `%APPDATA%\Keyless\config\settings.toml` on Windows,
  `~/.config/keyless/settings.toml` on Linux;
- with "Start at sign-in" on, a `Run` registry entry on Windows or
  `~/.config/autostart/keyless.desktop` on Linux;
- on Linux, while it runs, a lock file in `$XDG_RUNTIME_DIR` so only one copy runs.

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it. It goes
online only when you ask:

- **Check for updates** (About page, Windows): asks GitHub for the list of Keyless
  releases. The first time, Keyless says what this sends and asks before checking. It
  never checks on its own. GitHub sees your IP address, as with any website.
- **Update** (installed with the installer): downloads the new installer from the
  release on GitHub, checks it against the release's `SHA256SUMS.txt`, and runs it only
  if it matches. Nothing is installed otherwise.
- **Links** (Source code, Report a problem): open in your browser.

On Linux, Keyless doesn't go online: the `.deb` gets updates from the apt repository, and
the AppImage's button opens the download page.

Release binaries are built by GitHub Actions from the tagged source and published with
build provenance and SHA-256 checksums.

## Reporting a vulnerability

Please report security issues privately through
[GitHub security advisories](https://github.com/mrlahmar/keyless/security/advisories/new),
not in public issues. You should get a reply within a week. Supported versions: the
latest release.
