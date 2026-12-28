# Changelog

All notable changes to Clickpart will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/lang/fr/).

## [Unreleased]

### Changed
- Messages from the installer itself (file formats, steps, results, errors) and the installation history follow the session's language, French or English

### Fixed
- The Arch `PKGBUILD` packages the current application (`clickpart-bin`, from the published AppImage) instead of the abandoned Python version, and the README no longer mentions AUR packages that do not exist

## [0.8.0] - 2026-12-28

### Added
- **Settings** has a button to add the running AppImage to the menu and to "Open with"
- Local `.snap` packages are installed with `snap install --dangerous` on Debian, Ubuntu and wherever snapd is installed
- GNOME Shell extensions (`.shell-extension.zip`) are installed with `gnome-extensions install` instead of being extracted as a plain archive
- Real install progress bar: the percentage printed by pacman, flatpak, curl or tar is read from their output; the bar stays indeterminate until a percentage shows up
- AppImage menu entries keep the application's own name, categories and MIME types (so "Open with" works), and its icon is found even when `.DirIcon` is a symlink

### Fixed
- Installing an AppImage that is already in `~/.local/bin` no longer empties it
- AppImages built with linuxdeploy, whose `.desktop` file and icon are symlinks, keep their name, icon and MIME types once installed
- The menu entry declares MIME types that exist, so "Open with" offers Clickpart for Flatpak, AppImage, `.deb`, `.rpm`, `.exe`, `.msi` and archives; shell scripts and bare executables, which it cannot install, are no longer claimed
- The interface answers again: a table declared twice stopped the whole script from loading (never released)
- The interface follows the session's language (French or English); its translations were never applied. Messages from the installer itself are still in French
- The built-in update no longer fails with "missing required key apiUrl"

## [0.6.9] - 2026-11-19

### Fixed
- Mise à jour automatique : la source par défaut pointe désormais sur l'API GitHub (`releases/latest`) et les anciennes URL de page HTML sont converties automatiquement
- Mise à jour d'une AppImage : le fichier `.AppImage` lancé est remplacé via `$APPIMAGE`, au lieu du binaire dans le montage squashfs en lecture seule

## [0.6.8] - 2026-11-19

### Added
- Onglet « Applications » : détection des applications installées dans `~/.local` (via leurs entrées `.desktop`) et désinstallation propre (binaire, dossier `~/.local/opt`, icône et entrée de menu), avec confirmation
- Création automatique d'une entrée de menu pour les archives qui n'en fournissent pas (binaire principal détecté à la racine, icône si disponible)

### Fixed
- Les archives sans fichier `.desktop` ne se contentent plus d'afficher « lancez le programme manuellement »

## [0.6.4] - 2026-11-11

### Fixed
- AppImage : propagation de `--exclude-library` à l'appel interne du plugin GTK, qui réembarquait WebKitGTK malgré l'exclusion (crash `WebKitNetworkProcess`, issue #2)
- AppImage : le build échoue désormais si WebKitGTK se retrouve dans l'AppDir
- Ajout de la commande Tauri `startup_file`, appelée par le frontend mais absente du gestionnaire

### Added
- Tests unitaires sur `detect_inner` et `sanitize` (5 tests)

## [0.1.0] - 2026-10-28

### Added
- Initial prototype: Python + GTK4 + libadwaita
- Format detection by extension, MIME type, and content inspection
- Backends for `.pkg.tar.zst`, `.flatpakref`, `.AppImage`
- Confirmation dialog with command preview
- Progress dialog with real-time output
- Configuration via TOML (`~/.config/clickpart/config.toml`)
- History logging (`~/.local/state/cickpak/history.log`)
- Desktop integration (`.desktop`, MIME associations)
- Polkit policy file (`org.clickpart.policy`)
- AUR package (`packaging/arch/PKGBUILD`)
- English (`README.md`) and French (`README.fr.md`) documentation
- `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md`
- GPL-3.0 license

### Security
- Confirmation required by default
- No shell interpolation (commands as argument lists)
- Polkit elevation instead of `sudo`
- Full audit trail
- Prominent warnings for `.run`, `.sh`, `.exe`

[0.5.0] - 2026-10-28

### Added
- Unit tests for `detect.py`: `detect_file()` interface; `.flatpakref` and `.pkg.tar.zst` coverage (`tests/test_detect.py`)
- Real `.AppImage` validation (`obsolete-appimagetool-AppImage`); backend install verified, `.desktop` `Exec=` absolute
- Local PKGBUILD (`packaging/arch/PKGBUILD`) updated to `pkgver=0.5.0`; manual install verified (`/tmp/clickpart-install`)
- `docs/status-v0.4.md` updated with v0.5 results

### Changed
- `CHANGELOG.md` and `TODO.md` updated for v0.4 / v0.5
- `src/detect.py`: `detect_file()` wrapper; fixed `import os` placement

### Security
- Polkit policy hardened (v0.4)
- `.run` / `.sh` / `.exe` warnings prominent (v0.4)

### Fixed
- Import error in `detect.py`; interface pinning for tests

[0.4.0] - 2026-10-28

### Added
- Hardening: polkit elevation locked, `.run` / `.sh` / `.exe` prominent warnings
- History UI integration (`~/.local/state/clickpart/history.log`)
- Desktop integration finalized (`update-desktop-database` path documented)
- AUR package (`packaging/arch/PKGBUILD`)

### Fixed
- `.desktop` `Exec=` must be absolute (not relative)
- `pkexec` container failure documented (expected, not a regression)

[0.5.0]: https://github.com/clickpart/clickpart/releases/tag/v0.5.0
[0.4.0]: https://github.com/clickpart/clickpart/releases/tag/v0.4.0
[0.1.0]: https://github.com/clickpart/clickpart/releases/tag/v0.1.0

## [0.6.0] - 2026-10-31

### Fixed
- GitHub Actions workflow: added missing system dependencies (`libglib2.0-dev`, etc.) to allow AppImage build on `ubuntu-latest`.
- GitHub Actions workflow: corrected build step to use `npm run appimage`.
- Updated `metainfo.xml` for correct release tracking.