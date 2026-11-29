# Keyless

[![Release](https://img.shields.io/github/v/release/mrlahmar/keyless?include_prereleases&style=flat-square&labelColor=121212&color=ff4f12&label=release)](https://github.com/mrlahmar/keyless/releases) [![Downloads](https://img.shields.io/github/downloads/mrlahmar/keyless/total?style=flat-square&labelColor=121212&color=ff4f12&label=downloads)](https://github.com/mrlahmar/keyless/releases) [![License](https://img.shields.io/github/license/mrlahmar/keyless?style=flat-square&labelColor=121212&color=3d4046&label=license)](LICENSE)

Pause your keyboard so you can touch it without typing anything: rest your hands, lean
across it, put something on it, or clean it. Your mouse keeps working.

<p>
  <a href="https://mrlahmar.github.io/keyless/get/windows/"><img src="https://mrlahmar.github.io/keyless/buttons/windows.svg" alt="Download for Windows" height="56"></a>
  <a href="https://mrlahmar.github.io/keyless/get/linux/"><img src="https://mrlahmar.github.io/keyless/buttons/linux.svg" alt="Download for Linux (.deb)" height="56"></a>
</p>

Other systems, the portable build and every way to install: [mrlahmar.github.io/keyless/download](https://mrlahmar.github.io/keyless/download/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/demo-dark.gif">
  <img src="docs/demo-light.gif" alt="Keyless window and tray panel: pausing and resuming the keyboard" width="800">
</picture>

## Why

I have a physical disability. To reach something on the far side of my desk, I often
have to rest my hand or arm on the keyboard, and it types whatever is under it. Keyless
lets me lean on the keyboard and keep using the mouse.

▶ [Watch why I built it and how it works](https://youtu.be/CE2YX23Y_-0) (YouTube)

It also helps when:

- You want to wipe the keyboard without unplugging it or locking the PC.
- A small child keeps hitting keys while a cartoon plays or while they call family.
- A cat walks across the keyboard or decides to sleep on it.

## Install

The buttons above always download the newest version. The details:

### Windows

From the [download page](https://mrlahmar.github.io/keyless/download/) or [Releases](https://github.com/mrlahmar/keyless/releases):

- `Keyless-Setup-x.y.z-x64.exe`: installer, no administrator rights needed
- `Keyless-x.y.z-x64-portable.zip`: a single `keyless.exe`, nothing to install

Windows 10 (1809) or later, x64. Uninstall from Settings → Apps; for the portable build,
delete the file.

Keyless isn't code-signed yet, so Windows may show "Windows protected your PC" the first
time. Click **More info**, then **Run anyway**.

### Linux

On Debian, Ubuntu, Linux Mint and others, add the Keyless repository once, then install.
Updates come with your other system updates.

```sh
sudo wget -qO /usr/share/keyrings/keyless.asc https://mrlahmar.github.io/keyless/apt/keyless.asc &&
  printf 'Types: deb\nURIs: https://mrlahmar.github.io/keyless/apt\nSuites: stable\nComponents: main\nSigned-By: /usr/share/keyrings/keyless.asc\n' | sudo tee /etc/apt/sources.list.d/keyless.sources >/dev/null
sudo apt update && sudo apt install keyless
```

Or install the `.deb` from [Releases](https://github.com/mrlahmar/keyless/releases); it
adds the repository for you. On other distros, use the AppImage. x86_64, X11 or Wayland.
See [docs/LINUX.md](docs/LINUX.md) for the AppImage setup, test versions and what
differs from Windows.

macOS is planned.

### Languages

In English, 中文, हिन्दी, Español, العربية, Français, বাংলা, Português, Русский and Bahasa
Indonesia. Keyless follows the system language; change it in Settings.

## Use

- Click the tray icon and flip the switch to **PAUSE**. Or press **Ctrl + Alt + K** anywhere.
- While paused, click **Resume** on the paused tag or flip the switch back, or press the
  shortcut. Drag the tag anywhere; Keyless remembers the spot.
- Options: change the shortcut by typing it or by clicking keys with the mouse, stop the
  shortcut from resuming (so resting hands can't resume by accident), auto-resume after
  a few minutes, where the paused tag appears, start at sign-in, light or dark.

Keyless resumes on its own when you lock the screen, sign out or the PC sleeps, and it
always starts with the keyboard on.

## Privacy

Keyless reads key events only to decide whether to block them. It never records, stores
or sends keystrokes. It goes online only when you click "Check for updates" on the About
page, and then only to ask GitHub for the latest version. See [SECURITY.md](SECURITY.md).

## Limits

Keyless is a comfort tool, not a security lock. Ctrl + Alt + Delete and Windows security
screens always work. Input from on-screen keyboards, voice typing and other software
is not blocked. Apps running as administrator may still receive keys unless Keyless also
runs as administrator.

## Build

Requires Rust (stable). On Windows:

```sh
cargo run              # debug build
cargo test --workspace
cargo build --release  # target/release/keyless.exe
```

To build the installer locally, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run
`scripts/package.ps1`. See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

Keyless's own code is [MIT licensed](LICENSE). Keyless is built with
[Slint](https://slint.dev), which it uses under the GPL-3.0, so the app as released
(installer, zip, `.deb`, AppImage) is distributed under the
[GPL-3.0](packaging/licenses/GPL-3.0.txt). Third-party licenses ship with the app and are
listed on its About page.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org). Releases are built and signed by GitHub
Actions from the tagged source.

- Committers and reviewers: [mrlahmar](https://github.com/mrlahmar)
- Approvers: [mrlahmar](https://github.com/mrlahmar)

Privacy: this program will not transfer any information to other networked systems
unless specifically requested by the user or the person installing or operating it.
