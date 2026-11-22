# Contributing to Clickpart

Thank you for contributing! Clickpart is now a **Rust/Tauri** project.

## How to Contribute

### Reporting Bugs

1. Check [GitHub Issues](https://github.com/Estemobs/Clickpart/issues).
2. Provide your distro, Clickpart version, and logs (`~/.local/state/clickpart/history.json`).

### Development Setup

1. Install system dependencies (GTK3, WebKit2GTK, libsoup, etc.).
2. `npm install`
3. `npm run dev` to start the development server.

### Adding a Backend

Backend logic resides in `src-tauri/src/main.rs`.

1. Add the format detection in `detect_inner`.
2. Implement the install function (use `run_stream` for interactive commands).
3. Register the command in the `install` match block.

## Code Style

- **Rust**: Use `cargo fmt`.
- **Frontend**: Keep it lightweight. Pure JS/CSS is preferred over heavy frameworks to keep the binary small.

## Pull Request Process

1. Fork and create a branch.
2. Keep changes atomic and simple.
3. Ensure `cargo test` passes.
