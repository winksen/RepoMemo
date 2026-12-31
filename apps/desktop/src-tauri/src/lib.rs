mod config;
mod connection;
mod deeplink;
mod files;
mod local_backups;
mod local_models;
mod local_server;
mod move_workspace;
mod notice;
mod start_log;
mod tray;
mod trust;
mod updates;

use tauri::Manager;
use tauri_plugin_deep_link::DeepLinkExt;

use crate::connection::Connection;

/// The desktop shell is a client of a server (V0.2.49): it holds the chosen server's address, the session in
/// the operating system's credential store and the window that may call that server and no other. Everything
/// else is the web client's. The local workspace and the commands that served it were removed in V0.3.6.
pub fn run() {
    start_log::begin();
    let mut builder = tauri::Builder::default();
    // One copy of the app per person (V0.4.51): a second start brings the first to the front and ends. The uninstaller's
    // `--forget-session` start (V0.4.50) must run even while the app is open, so it is not held up by the first copy.
    if !connection::asked_to_forget(std::env::args()) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _arguments, _directory| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }));
    }
    builder
        // The window comes back with the size and place it was left in (V0.4.51).
        .plugin(tauri_plugin_window_state::Builder::default().build())
        // The save dialog of `files::save_file` (V0.4.52); the page cannot open one itself.
        .plugin(tauri_plugin_dialog::init())
        // The window may call no server until one is chosen; `connection` adds the chosen one (V0.2.49).
        .plugin(tauri_plugin_http::init())
        // System notifications and the badge of `notice` (V0.4.53).
        .plugin(tauri_plugin_notification::init())
        // `repomemo://` links from the system (V0.4.54); `deeplink` decides which ones the app shows.
        .plugin(tauri_plugin_deep_link::init())
        // Signed updates (V0.4.56); the feed and key are given at run time by `updates`.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Connection::default())
        .manage(deeplink::Links::default())
        .manage(updates::Found::default())
        .manage(local_server::LocalServer::default())
        .manage(move_workspace::Moving::default())
        .on_window_event(tray::on_window_event)
        .setup(|app| {
            // The administrator's file is read once, first: it decides the server and the name.
            let file = config::load(app.handle());
            // The uninstaller (V0.4.50) starts the program to forget the saved session; it opens no window.
            if connection::asked_to_forget(std::env::args()) {
                connection::forget_saved(app.handle(), &file);
                std::process::exit(0);
            }
            start_log::step(app.handle(), "configuration read");
            connection::start(app.handle(), &app.state::<Connection>(), &file)?;
            start_log::step(app.handle(), "server chosen");
            let name = file.config.name.clone();
            app.manage(file);

            // The window is made here, not by the configuration, so it can refuse to leave the bundled client.
            let window = app
                .config()
                .app
                .windows
                .first()
                .cloned()
                .ok_or("the configuration has no window")?;
            let mut builder =
                tauri::WebviewWindowBuilder::from_config(app, &window)?.on_navigation(connection::is_app_url);
            if let Some(name) = name {
                builder = builder.title(name);
            }
            builder.build()?;
            start_log::step(app.handle(), "window made");
            // Only the personal edition stays in the tray (V0.11.257).
            if local_server::available() {
                // On Linux the tray's library is looked for by name, and its absence is a panic: the app then opens
                // without a tray, and closing its window ends it.
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tray::install(app.handle()))) {
                    Ok(installed) => installed?,
                    Err(_) => start_log::step(app.handle(), "no tray on this system"),
                }
            }

            // A link opened while the app runs, and the one that started it (the page takes that one when it is ready).
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                let links: Vec<String> = event.urls().iter().map(|url| url.to_string()).collect();
                deeplink::handle(&handle, &links);
            });
            if let Ok(Some(urls)) = app.deep_link().get_current() {
                let links: Vec<String> = urls.iter().map(|url| url.to_string()).collect();
                deeplink::handle(app.handle(), &links);
            }
            // An installed app has the scheme registered by its installer; a development run registers it for itself.
            #[cfg(all(debug_assertions, any(windows, target_os = "linux")))]
            let _ = app.deep_link().register_all();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            config::desktop_settings,
            connection::current_server,
            connection::server_locked,
            connection::server_route,
            connection::connection_mode,
            connection::remember_local,
            connection::prepare_server,
            connection::remember_server,
            connection::forget_server,
            connection::save_session,
            connection::load_session,
            connection::clear_session,
            connection::open_external,
            files::save_file,
            notice::notify,
            notice::set_badge,
            deeplink::take_pending_link,
            updates::update_mode,
            updates::check_update,
            updates::install_update,
            local_server::local_server_status,
            local_server::start_local_server,
            local_server::local_sign_in,
            local_server::open_local_logs,
            local_models::probe_local_models,
            local_backups::local_backups,
            local_backups::choose_backup_folder,
            local_backups::export_backup_key,
            local_backups::backup_key_told,
            local_backups::restore_local_backup,
            move_workspace::move_sign_in,
            move_workspace::move_check,
            move_workspace::move_import,
            move_workspace::move_end
        ])
        .build(tauri::generate_context!())
        .expect("error while running RepoMemo")
        .run(|app, event| {
            // The server the app started ends with it (V0.11.251).
            if let tauri::RunEvent::Exit = event {
                local_server::stop(app);
            }
        });
}
