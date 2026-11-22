# Clickpart — TODO & Roadmap

## Immediate Tasks (Ponytail Mode)

- [ ] **I18n**: Support English/French in the UI (currently hardcoded French).
- [ ] **AppImage Icons**: Improve icon extraction (fallback to `AppRun --appimage-extract icon.png`).
- [ ] **Streaming Progress**: Use regex to extract percentage from `pacman` or `flatpak` output for the progress bar.
- [ ] **Snap Support**: Implement local `.snap` installation for Debian/Ubuntu systems.
- [ ] **Shell Extensions**: Implement `.shell-extension.zip` installation for GNOME.

## Tech Debt

- [ ] **Refactor CSS/JS**: Move styles and scripts to separate files (keep it simple but clean).
- [ ] **Update Robustness**: Verify binary checksums before replacing the AppImage.
- [ ] **Mime Associations**: Ensure the AppImage build includes correct `mimeinfo.cache` or desktop integration script.

## Done

- [x] Tauri 2 Migration (v0.6)
- [x] History logging and UI
- [x] Archive extraction with heuristic executable detection
- [x] Application management (Uninstall)
- [x] Automatic update check and self-update
- [x] Basic Arch/Debian/Fedora detection
