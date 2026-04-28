# Chrome Cleanup (Windows Desktop App)

Chrome Cleanup is a Tauri desktop app with a professional UI to clear Chrome browsing data in one click.

## Features

- Detect and list Chrome profiles (`Default`, `Profile 1`, etc.)
- Select a profile from a dropdown
- One-click cleanup for:
  - Browsing history
  - Cookies
  - Cache
- Cleanup summary with attempted/deleted/failed counts
- Warning guidance when Chrome file locks prevent deletion

## Tech Stack

- Frontend: React + TypeScript + Vite
- Desktop runtime: Tauri v2
- Backend cleanup engine: Rust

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
git tag v0.1.0
git push origin v0.1.0
```

## Notes

- For best results, close all Chrome windows before cleaning.
- If some files fail to delete, run cleanup again after fully exiting Chrome.
