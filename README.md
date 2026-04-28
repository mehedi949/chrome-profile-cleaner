# Chrome Profile Cleaner (Windows Desktop App)

Chrome Profile Cleaner is a Tauri desktop app with a professional dashboard UI for deep Chrome data cleanup.

## Features

- Multi-profile workflow:
  - Detect Chrome profiles (`Default`, `Profile 1`, etc.)
  - Select one, multiple, or all profiles
  - Bulk clean selected profiles in one run
- Real dashboard metrics:
  - Per-profile history URL count
  - Per-profile download count
  - Per-profile cookie count
  - Per-profile cache size
  - Global totals across all profiles
- Expanded cleanup targets:
  - Browsing history
  - Download history
  - Cookies
  - Cache and code cache
  - Site storage (IndexedDB, LocalStorage, WebStorage)
  - Session/tab files
- Stronger cleanup controls:
  - Optional "Close Chrome first" mode
  - Per-profile cleanup results
  - Warning list for locked files/failures

## Tech Stack

- Frontend: React + TypeScript + Vite
- Desktop runtime: Tauri v2
- Backend cleanup engine: Rust + rusqlite

## Run in Development

1. Install Rust from [rust-lang.org](https://www.rust-lang.org/tools/install)
2. Install dependencies:

```bash
npm install
```

3. Start desktop app:

```bash
npm run tauri dev
```

## Build Windows Installer

```bash
npm run tauri build
```

Generated installer artifacts are placed under `src-tauri/target/release/bundle/`.

## Build Portable Single EXE

```bash
npm run build:portable
```

This command:

- builds frontend assets
- builds Tauri app with `--no-bundle` (no installer)
- copies a portable executable to `portable/Chrome-Cleanup-Portable.exe`
- creates `portable/Chrome-Cleanup-Portable.zip` for easy sharing

Portable builds still require Microsoft WebView2 Runtime on the target Windows machine.

## GitHub Cloud Build (No Local Rust Needed)

This repository includes a GitHub Actions workflow at `.github/workflows/release-portable.yml`.

- `workflow_dispatch`: run manually from the Actions tab
- `push tag v*`: builds and attaches EXE + ZIP to GitHub Release

Tag example:

```bash
git tag v0.2.0
git push origin v0.2.0
```

## Latest Release

- Current tagged release line: `v0.2.x`
- Download EXE/ZIP from GitHub Releases:
  - [Releases](https://github.com/mehedi949/chrome-profile-cleaner/releases)

## Notes

- For best results, enable **Close Chrome first** before running cleanup.
- If some files still fail to delete, run cleanup again after ensuring all Chrome/background processes are closed.
