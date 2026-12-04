# Google Messages (desktop)

A small, locked-down Windows app for [Google Messages for web](https://messages.google.com/web), written in Rust with [Tauri 2](https://tauri.app). It is a security-focused rebuild of [Google-Messages-For-Desktop](https://github.com/kelvicthrust/Google-Messages-For-Desktop), which wrapped the same page in an old Electron build via nativefier.

Unofficial: not made by or affiliated with Google. "Google Messages" is a Google trademark.

## What it does

- Shows Google Messages in the Windows built-in WebView2 browser engine, which Windows keeps updated.
- Remembers your sign-in and phone pairing between launches (turn on **Remember this computer** when you scan the QR code).
- Notifications use Windows' own notification system.

## Security model

- **Only Google's pages load in the window:** `messages.google.com` plus Google sign-in hosts (see `ALLOWED_HOSTS` in `src-tauri/src/main.rs`). Every other web link opens in your default browser; any other link type (`file:`, custom schemes) is blocked.
- **No access from the page to your PC:** the page has no Tauri permissions at all (`capabilities: []`), so it cannot call into the app, files or shell.
- **Dev tools are off**, and only one copy runs at a time.
- **Right-click the tray icon → Sign out and wipe data** deletes cookies, cached messages and the pairing. The window has no menu bar, and Windows draws only the minimize, maximize and close buttons in its title bar.
- **Stored data** lives in `%LOCALAPPDATA%\com.jwescampbell.messagesdesktop\`. Chromium encrypts the cookies with your Windows login. Anyone signed in as you on this PC can open the app.
- **Logs** (`%LOCALAPPDATA%\com.jwescampbell.messagesdesktop\logs\`) record hosts of blocked or external links, update checks and errors, never message content or full URLs.

## Updates

1. **Browser engine:** WebView2 updates itself through Windows. The app warns at startup if it is badly out of date.
2. **The app:** on every launch it checks GitHub Releases for a newer version, verifies its signature against the public key in `tauri.conf.json`, installs it and restarts. Unsigned or wrongly signed updates are refused.
3. **Dependencies:** `.github/workflows/release.yml` runs daily. It runs `cargo update` and the newest stable Rust, fails on any vulnerability `cargo audit` reports, runs the tests, and publishes a signed release when anything changed. Dependabot opens PRs for major-version bumps (for example Tauri 3) and for the pinned GitHub Actions.

## Build and run

Requirements: Windows 10/11, [Rust](https://rustup.rs) (stable), Visual Studio 2022 Build Tools with "Desktop development with C++", and the Tauri CLI:

```powershell
cargo install tauri-cli --locked
```

Run in development (no auto-update in debug builds):

```powershell
cd src-tauri; cargo tauri dev
```

Test and audit:

```powershell
cd src-tauri; cargo test; cargo audit
```

Build an installer locally (needs the signing key, see below):

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw "$HOME\.tauri\messages-desktop.key"; $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""; cd src-tauri; cargo tauri build
```

## Local-only logo

The public repo and GitHub releases use the plain icon in `app-icon.svg`. To build your own copy with a different logo (for example the Google Messages logo, which is a Google trademark and must not be committed):

1. Put a square PNG, at least 512×512, at `local-branding/logo.png`. The whole `local-branding/` folder is git-ignored.
2. Generate the icons:

   ```powershell
   cargo tauri icon local-branding/logo.png -o local-branding/icons
   ```

3. Build or run with the local config, from `src-tauri`:

   ```powershell
   cargo tauri build --config tauri.local.conf.json
   ```

The next auto-update installs the GitHub release, which brings back the plain icon. Rebuild locally after updates if you want to keep the logo.

## Release signing key

- The private key lives **outside the repo** at `~/.tauri/messages-desktop.key`, and in the GitHub secret `TAURI_SIGNING_PRIVATE_KEY`. Back it up somewhere safe: without it no installed copy can ever be updated again.
- If the key leaks, generate a new one (`cargo tauri signer generate`), put the new public key in `tauri.conf.json`, update the secret, and reinstall the app by hand on each PC.

## Environment variables

| Name | Where | Purpose |
| --- | --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | GitHub secret / local build only | Signs release installers |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Same | Empty: the key has no password |
