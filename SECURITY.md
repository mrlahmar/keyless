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

Keyless never records, stores or sends keystrokes. It makes no network connections and
has no telemetry. It doesn't collect any personal data.

It writes only:

- its settings file: `%APPDATA%\Keyless\config\settings.toml` on Windows,
  `~/.config/keyless/settings.toml` on Linux;
- with "Start at sign-in" on, a `Run` registry entry on Windows or
  `~/.config/autostart/keyless.desktop` on Linux;
- on Linux, while it runs, a lock file in `$XDG_RUNTIME_DIR` so only one copy runs.

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it. The only
network action is opening a link in your browser when you click one (Source code,
Report a problem).

Release binaries are built by GitHub Actions from the tagged source and published with
build provenance and SHA-256 checksums.

## Reporting a vulnerability

Please report security issues privately through
[GitHub security advisories](https://github.com/mrlahmar/keyless/security/advisories/new),
not in public issues. You should get a reply within a week. Supported versions: the
latest release.
