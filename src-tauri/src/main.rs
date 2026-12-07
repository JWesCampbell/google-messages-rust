#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::NewWindowResponse,
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

const HOME: &str = "https://messages.google.com/web/";

/// Hosts allowed to load inside the app window: Messages itself plus Google sign-in.
/// Deliberately not "*.google.com": sites.google.com and similar serve user content.
const ALLOWED_HOSTS: &[&str] = &[
    "messages.google.com",
    "accounts.google.com",
    "myaccount.google.com",
    "gds.google.com",
    "www.google.com",
    "accounts.youtube.com", // Google sign-in sets cookies through here
];

/// shortcut: fixed floor, bump it every few months; Windows updates WebView2 itself.
const MIN_WEBVIEW2_MAJOR: u32 = 150;

fn is_allowed_in_app(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str().is_some_and(|h| ALLOWED_HOSTS.contains(&h))
}

/// Any other http(s) link goes to the default browser; every other scheme is dropped.
fn open_outside(app: &AppHandle, url: &Url) {
    let host = url.host_str().unwrap_or("-");
    if matches!(url.scheme(), "http" | "https") {
        // Log the host only: full URLs can carry message content.
        log::info!("opening external link to {host} in default browser");
        if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
            log::error!("could not open browser: {e}");
        }
    } else {
        log::warn!("blocked link with scheme {}", url.scheme());
    }
}

fn build_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let nav_app = app.clone();
    let popup_app = app.clone();
    WebviewWindowBuilder::new(app, "main", WebviewUrl::External(HOME.parse().unwrap()))
        .title("Google Messages")
        .inner_size(1100.0, 780.0)
        .min_inner_size(480.0, 500.0)
        .devtools(false)
        .on_navigation(move |url| {
            if is_allowed_in_app(url) || url.as_str() == "about:blank" {
                true
            } else {
                open_outside(&nav_app, url);
                false
            }
        })
        // shortcut: all pop-ups open in the browser, so "pair with Google account" sign-in
        // pop-ups won't work; QR pairing does. Upgrade to NewWindowResponse::Create if needed.
        .on_new_window(move |url, _features| {
            open_outside(&popup_app, &url);
            NewWindowResponse::Deny
        })
        .build()
}

/// Keep the native min/max/close buttons but stop Windows drawing the title text and icon,
/// which duplicate Google's own header. The title still shows in the taskbar and Alt+Tab.
#[cfg(windows)]
fn hide_title_text_and_icon(win: &WebviewWindow) {
    use windows::Win32::UI::Controls::{
        SetWindowThemeAttribute, WTA_NONCLIENT, WTA_OPTIONS, WTNCA_NODRAWCAPTION, WTNCA_NODRAWICON,
    };
    let flags = WTNCA_NODRAWCAPTION | WTNCA_NODRAWICON;
    let opts = WTA_OPTIONS { dwFlags: flags, dwMask: flags };
    let result = win.hwnd().map_err(|e| e.to_string()).and_then(|hwnd| unsafe {
        SetWindowThemeAttribute(
            hwnd,
            WTA_NONCLIENT,
            &opts as *const _ as *const _,
            std::mem::size_of::<WTA_OPTIONS>() as u32,
        )
        .map_err(|e| e.to_string())
    });
    if let Err(e) = result {
        log::warn!("could not hide title text: {e}");
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn sign_out_and_wipe(app: &AppHandle) {
    let app = app.clone();
    app.dialog()
        .message("This signs you out and deletes everything the app has stored on this PC (cookies, cached messages, the phone pairing). Continue?")
        .title("Sign out and wipe data")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom("Wipe".into(), "Cancel".into()))
        .show(move |confirmed| {
            if !confirmed {
                return;
            }
            let Some(win) = app.get_webview_window("main") else { return };
            match win.clear_all_browsing_data() {
                Ok(()) => {
                    log::info!("browsing data wiped");
                    let _ = win.navigate(HOME.parse().unwrap());
                }
                Err(e) => {
                    log::error!("wipe failed: {e}");
                    app.dialog()
                        .message("Could not wipe the app data. Close the app and delete its folder under %LOCALAPPDATA% instead.")
                        .kind(MessageDialogKind::Error)
                        .show(|_| {});
                }
            }
        });
}

fn check_webview2(app: &AppHandle) {
    match tauri::webview_version() {
        Ok(v) => {
            let major = v.split('.').next().and_then(|m| m.parse::<u32>().ok()).unwrap_or(0);
            log::info!("WebView2 runtime {v}");
            if major < MIN_WEBVIEW2_MAJOR {
                app.dialog()
                    .message(format!("Your WebView2 browser engine ({v}) is out of date, which is a security risk. Run Windows Update, or reinstall the WebView2 Runtime from Microsoft."))
                    .title("Browser engine out of date")
                    .kind(MessageDialogKind::Warning)
                    .show(|_| {});
            }
        }
        Err(e) => log::error!("could not read WebView2 version: {e}"),
    }
}

async fn update(app: AppHandle) -> tauri_plugin_updater::Result<()> {
    let started = std::time::Instant::now();
    let found = app.updater()?.check().await?;
    log::info!("update check took {:?}", started.elapsed());
    if let Some(update) = found {
        // Loop guard: if we already launched the installer for this version and are still
        // on the old one, the install failed. Don't retry until a newer release appears.
        let marker = app.path().app_data_dir().ok().map(|d| d.join("last-update-attempt"));
        if let Some(marker) = &marker {
            if std::fs::read_to_string(marker).is_ok_and(|v| v.trim() == update.version) {
                log::error!(
                    "update to {} already attempted but still on {}; the installer failed, not retrying this version",
                    update.version,
                    update.current_version
                );
                return Ok(());
            }
            let _ = std::fs::create_dir_all(marker.parent().unwrap());
            if let Err(e) = std::fs::write(marker, &update.version) {
                log::warn!("could not record update attempt: {e}");
            }
        }
        log::info!("installing update {} -> {}", update.current_version, update.version);
        // The signature is checked against the pubkey in tauri.conf.json before install.
        update.download_and_install(|_, _| {}, || {}).await?;
        app.restart();
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        // Must be first: a second launch just focuses the running window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .level_for("tauri_plugin_updater", log::LevelFilter::Debug)
                .build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle();
            // App actions live on the tray icon's right-click menu, so the window has no menu bar.
            let menu = Menu::with_items(
                handle,
                &[
                    &MenuItem::with_id(handle, "show", "Open Google Messages", true, None::<&str>)?,
                    &MenuItem::with_id(handle, "wipe", "Sign out and wipe data…", true, None::<&str>)?,
                    &PredefinedMenuItem::separator(handle)?,
                    &MenuItem::with_id(handle, "quit", "Quit", true, None::<&str>)?,
                ],
            )?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Google Messages")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "show" => show_main(app),
                    "wipe" => {
                        show_main(app);
                        sign_out_and_wipe(app);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            let win = build_window(handle)?;
            #[cfg(windows)]
            hide_title_text_and_icon(&win);
            // The X button hides to the tray so messages and notifications keep arriving;
            // Quit on the tray menu is the only way to exit.
            let hide_win = win.clone();
            win.on_window_event(move |e| {
                if let WindowEvent::CloseRequested { api, .. } = e {
                    api.prevent_close();
                    let _ = hide_win.hide();
                }
            });
            check_webview2(handle);

            if !cfg!(debug_assertions) {
                let h = handle.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = update(h).await {
                        log::error!("update failed: {e}");
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_google_sign_in_and_messages_load_in_app() {
        let ok = |s: &str| is_allowed_in_app(&s.parse().unwrap());
        assert!(ok("https://messages.google.com/web/conversations"));
        assert!(ok("https://accounts.google.com/signin"));
        assert!(!ok("http://messages.google.com/web/")); // no plain http
        assert!(!ok("https://sites.google.com/view/phish")); // user-hosted content
        assert!(!ok("https://messages.google.com.evil.example/"));
        assert!(!ok("https://evil.example/?u=messages.google.com"));
        assert!(!ok("file:///C:/Windows/win.ini"));
    }
}
