# Clickpart

**Universal graphical installer for Linux: install .flatpakref, .AppImage, .pkg.tar.zst and more effortlessly.**

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%203.0-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Rust](https://img.shields.io/badge/rust-1.77+-orange.svg)](https://www.rust-lang.org/)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-blue.svg)](https://tauri.app/)

[Français](README.fr.md)

Clickpart is a lightweight, fast, and native GUI installer for Linux, built with Tauri and Rust. It adds itself to "Open with" for package file types, so you can install them from your file manager — no terminal required.

![Install tab: an AppImage is detected and ready to install, with its size, path and what the installation will do](docs/images/install.png)

![Apps tab: list of the applications installed by Clickpart, each with an Uninstall button](docs/images/apps.png)

## Features

- **Native Performance**: Built with Rust/Tauri for a minimal footprint.
- **Smart Detection**: Automatically detects your distribution and prioritizes supported formats.
- **Multi-format Support**: Handles 10+ package formats.
- **Safe by Default**: Displays the exact command before execution and requires confirmation.
- **App Management**: Manage and uninstall applications installed in `~/.local` via Clickpart.
- **Polkit Integration**: Uses system policies for privilege elevation, no `sudo` in GUI.
- **Automatic Updates**: Self-updates via GitHub releases.

## Supported Formats

| Format | Command | Root Required | Since |
|--------|---------|---------------|-------|
| `.pkg.tar.zst` | `pacman -U` | Yes (polkit) | v0.1 |
| `.flatpakref` / `.flatpak` | `flatpak install` | Variable | v0.1 |
| `.AppImage` | Copy to `~/.local/bin` + Desktop entry | No | v0.1 |
| `.tar.gz` / `.zip` / etc. | Heuristic extraction to `~/.local/opt` | No | v0.6 |
| `PKGBUILD` | `makepkg -si` | Yes | v0.3 |
| `.jar` | `java -jar` | No | v0.5 |
| `.vsix` | `code --install-extension` | No | v0.4 |
| `.snap` | `snap install --dangerous` (needs snapd; signature not checked) | Yes | Unreleased |
| `.shell-extension.zip` | `gnome-extensions install` | No | Unreleased |
| `.exe` / `.msi` | Launch via Wine | No | v0.5 |

## Installation

### Arch Linux

Clickpart is not on the AUR yet. The `PKGBUILD` of this repository installs the latest release as a pacman package:

```bash
git clone https://github.com/Estemobs/Clickpart
cd Clickpart/packaging/arch
makepkg -si
```

### From AppImage
Download the latest `.AppImage` from the [Releases page](https://github.com/Estemobs/Clickpart/releases).

### From Source
1. Ensure Rust, Tauri CLI, and Node.js are installed.
2. `git clone https://github.com/Estemobs/Clickpart`
3. `cd Clickpart`
4. `npm install`
5. `npm run build`

## Why Not Flatpak?

Clickpart **cannot be distributed as a Flatpak** because the sandbox prevents it from calling system package managers (`pacman`, etc.) or writing to host directories like `/usr` or `~/.local`. Clickpart must run on the host.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE) for details.
