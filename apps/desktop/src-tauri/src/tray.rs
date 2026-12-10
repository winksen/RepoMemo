//! The tray of the personal edition (D19, V0.11.257): *Open*, *Capture…* and *Quit*. Closing the window leaves the app
//! there, so capturing stays one click away; the first time, a notice says so.

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Window, WindowEvent,
};

use crate::{connection::Connection, local_backups, local_server, notice};

const TRAY: &str = "main";

/// Brings the window to the front.
fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open RepoMemo", true, None::<&str>)?;
    let capture = MenuItem::with_id(app, "capture", "Capture…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &capture, &quit])?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("RepoMemo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            // The page opens its capture box. A locked or signed-out window has none, and shows that instead.
            "capture" => {
                show(app);
                let _ = app.emit("capture", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Closing the window hides it when there is a tray to bring it back from and the work is on this computer. A window
/// that talks to a team server closes as it always did.
fn keeps_running(window: &str, has_tray: bool, local: bool) -> bool {
    window == "main" && has_tray && local
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle();
    let local = app.state::<Connection>().is_local();
    if !keeps_running(window.label(), app.tray_by_id(TRAY).is_some(), local) {
        return;
    }
    api.prevent_close();
    let _ = window.hide();
    let first = local_server::home(app).is_ok_and(|home| local_backups::first_time_in_tray(&home));
    if first {
        let _ = notice::notify(
            app.clone(),
            "RepoMemo is still running".to_owned(),
            "It is in the tray, where you can capture a note or quit.".to_owned(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_window_with_the_work_on_this_computer_goes_to_the_tray() {
        assert!(keeps_running("main", true, true));
        assert!(!keeps_running("main", true, false));
        assert!(!keeps_running("main", false, true));
        assert!(!keeps_running("other", true, true));
    }
}
