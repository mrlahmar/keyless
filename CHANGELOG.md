# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.1] - 2026-12-02

### Fixed

- Linux: on Debian and distros built on it, such as Kali and Parrot, Keyless could fail
  with "no access to /dev/uinput" right after installing the `.deb`. The package now
  loads the `uinput` kernel module when installed and at every boot.

## [0.3.0] - 2026-11-29

### Added

- Check for updates, on the About page. Keyless asks GitHub for the latest version only
  when you click it, and asks before the first check. It shows what changed in every
  newer version. Installed copies on Windows update with one click: Keyless downloads
  the installer, checks it against the release's checksums, installs it and opens again.
  The portable version opens the download page. On Linux, the `.deb` keeps getting
  updates from the system, and the AppImage opens the download page.

### Changed

- Privacy: "no network" now reads "no network unless you check for updates".

## [0.2.1] - 2026-11-28

### Changed

- License: the released app is now GPL-3.0, because it uses Slint under the GPL-3.0.
  Keyless's own code stays MIT. The About page and the installer say so.
- Linux: App Center, GNOME Software and KDE Discover show screenshots.

## [0.2.0] - 2026-11-28

### Added

- Linux support, on X11 and Wayland: a `.deb` and an AppImage. The keyboard resumes on
  screen lock, sleep and when another user takes the screen. See docs/LINUX.md for setup
  and for what differs from Windows.
- Linux: an apt repository for Debian, Ubuntu and others. Updates come with the system
  updates, and software centers show the full Keyless page. The `.deb` adds the
  repository on install and removes it on uninstall.
- Debug builds run as "Keyless Dev", with a tinted icon and their own settings,
  single-instance lock and start-at-sign-in entry, so they run next to an installed Keyless.
  Their default shortcut is Ctrl + Alt + J.
- Mouse tab: optionally pause the mouse too, either clicks and scrolling or the pointer
  as well. Only the shortcut resumes then, so it always resumes, and the paused tag shows
  it instead of the Resume button. Keyless asks first before the paused tag is hidden
  while the mouse pauses. Screen lock, sign-out, sleep and quitting free the mouse.

### Changed

- Settings: the language and appearance choices that follow the system say "Same as
  system" instead of naming Windows.

## [0.1.0] - 2026-11-18

### Added

- Pause and resume the physical keyboard from the tray panel, the main window, a
  global shortcut (default Ctrl + Alt + K) or the tray menu. The mouse is never affected.
- Paused tag on screen that never takes focus. Only its Resume button resumes. Choose
  top, bottom, left or right, or drag it anywhere; Keyless remembers the spot.
- Set the shortcut by typing it or by clicking keys on a drawn keyboard. The drawn
  keyboard follows the keyboard layout set in Windows (AZERTY, QWERTZ, Dvorak and
  others) and updates when you switch layouts.
- Option to stop the shortcut from resuming, so resting hands can't resume by accident.
- Auto-resume after 5, 15, 30 or 60 minutes, with a countdown.
- Start at sign-in, in the tray.
- Automatic resume on screen lock, sign-out and sleep.
- Light, dark or system appearance; full keyboard and screen-reader support.
- Ten languages: English, Chinese (Simplified), Hindi, Spanish, Arabic (right to left),
  French, Bengali, Portuguese, Russian and Indonesian. Follows Windows or pick one.
- Per-user installer and portable build.
- A BETA tag and "(beta)" in the window title while the version is 0.x.

[Unreleased]: https://github.com/mrlahmar/keyless/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/mrlahmar/keyless/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/mrlahmar/keyless/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/mrlahmar/keyless/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/mrlahmar/keyless/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/mrlahmar/keyless/releases/tag/v0.1.0
