# Google Messages for Desktop

> A security-focused Rust rebuild of [Google-Messages-For-Desktop](https://github.com/kelvicthrust/Google-Messages-For-Desktop). The original wrapped the page in a 2023 Electron build that no longer gets security updates; this one uses the browser engine Windows keeps updated.

![Google Messages for Desktop](docs/screenshot.jpg)

A "native-like" Windows desktop app for [Google Messages for web](https://messages.google.com/web), built with [Rust](https://www.rust-lang.org) and [Tauri 2](https://tauri.app) on Windows' own [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) engine.

**The Windows installer can be downloaded from the [latest release](https://github.com/JWesCampbell/google-messages-rust/releases/latest).** Once installed, it keeps itself up to date.

## Purpose

The purpose of this project is a dedicated, locked-down desktop app for Google Messages that uses Windows' own notifications, stays signed in, and updates itself safely.

This app and project are not an official product of Google, and are not affiliated with Google in any way. "Google Messages" is a Google trademark.

## Features

- **Stays signed in** between launches, builds and updates. Turn on **Remember this computer** when you pair.
- **Start menu shortcut**, no desktop shortcut, and only one copy runs at a time.
- **Tray icon**: left-click opens the window; right-click for **Open**, **Sign out and wipe data** and **Quit**.
- **Clean window**: no menu bar or duplicate title, just Windows' own minimize, maximize and close buttons.
- **Auto-updates on launch** with signed releases (see [Updates](#updates)).

## Security

- **Only Google's pages load in the window:** `messages.google.com` plus Google sign-in hosts (`ALLOWED_HOSTS` in `src-tauri/src/main.rs`). Other web links open in your default browser; any other link type (`file:`, custom schemes) is blocked.
- **The page can't reach your PC:** it has no Tauri permissions at all (`capabilities: []`), so it cannot call into the app, files or shell. No script is injected into Google's page.
- **Dev tools are off.**
- **Stored data** lives in `%LOCALAPPDATA%\com.jwescampbell.messagesdesktop\`. Chromium encrypts the cookies with your Windows login. Anyone signed in as you on this PC can open the app; use **Sign out and wipe data** on a shared PC.
- **Logs** (`%LOCALAPPDATA%\com.jwescampbell.messagesdesktop\logs\`) record hosts of blocked or external links, update checks and errors, never message content or full URLs.

## Updates

1. **Browser engine:** WebView2 updates itself through Windows. The app warns at startup if it is badly out of date.
2. **The app:** on every launch it checks the latest release, verifies its signature against the public key in `tauri.conf.json`, installs it and restarts. Unsigned or wrongly signed updates are refused.
3. **Dependencies:** a [daily workflow](.github/workflows/release.yml) updates Tauri and the Rust crates, uses the newest stable Rust, fails on any vulnerability `cargo audit` reports, runs the tests, and publishes a signed release when anything changed. Dependabot opens PRs for major versions (for example Tauri 3) and for the pinned GitHub Actions.

## Rebuilding the app

Requires Windows 10/11, [Rust](https://rustup.rs) (stable), Visual Studio 2022 Build Tools with "Desktop development with C++", and the Tauri CLI:

```powershell
cargo install tauri-cli --locked
```

### Quick Commands

Run these from `src-tauri`:

- `cargo test; cargo audit` | Run the tests and the vulnerability audit
- `cargo tauri build --debug --no-bundle` | Build a test copy at `target\debug\messages-desktop.exe` (no auto-update in debug builds)
- `cargo tauri build` | Build the signed installer (needs the signing key, below)
- `cargo tauri build --config tauri.local.conf.json` | Build with your local-only logo (below)

To build the signed installer, load the key first:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw "$HOME\.tauri\messages-desktop.key"; $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""
```

## Windows

### Notifications

Notifications use Windows' own notification system and work once the app is installed with its Start menu shortcut. Allow them for Google Messages in **Settings → System → Notifications** if they don't appear.

### Local-only logo

Releases use the plain icon in `app-icon.svg`. To build your own copy with another logo (for example Google's, which must not be committed):

1. Put a square PNG, at least 512×512, at `local-branding/logo.png`. The whole `local-branding/` folder is git-ignored.
2. Generate the icons: `cargo tauri icon local-branding/logo.png -o local-branding/icons`
3. Build from `src-tauri` with `cargo tauri build --config tauri.local.conf.json` and run the installer.

The next auto-update brings back the plain icon; rebuild locally to keep the logo. If Windows still shows an old or blank icon afterwards, restart File Explorer or sign out and back in.

### Release signing key

- The private key lives **outside the repo** at `~/.tauri/messages-desktop.key`, and in the GitHub secret `TAURI_SIGNING_PRIVATE_KEY` (no password, so `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` is empty). Back it up somewhere safe: without it no installed copy can ever be updated again.
- If the key leaks, generate a new one (`cargo tauri signer generate`), put the new public key in `tauri.conf.json`, update the secret, and reinstall the app by hand on each PC.
