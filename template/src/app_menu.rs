use super::app_config::AppConfig;
use super::app_data;
use super::util;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, WebviewWindow, Wry};

const SCALE_FACTOR: f64 = 1.1;

const JS_ENABLE_DARK_READER: &str = r#"
    (function() {
        if (typeof DarkReader === 'undefined') {
            console.log('DarkReader is not loaded');
            return;
        }
        DarkReader.setFetchMethod(window.fetch);
        DarkReader.enable();
    })();
"#;

const JS_DISABLE_DARK_READER: &str = r#"
    (function() {
        if (typeof DarkReader === 'undefined') {
            console.log('DarkReader is not loaded');
            return;
        }
        DarkReader.disable();
    })();
"#;

pub struct AppMenuItems {
    pub dark_reader: MenuItem<Wry>,
}

// build_menu creates a Tauri v2 Menu and registers dynamic menu items in app state
pub fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let app_config = AppConfig::load();

    let file_submenu = get_file_submenu(app)?;
    let edit_submenu = get_edit_submenu(app)?;
    let window_submenu = get_window_submenu(app)?;
    let (tools_submenu, dark_reader_item) = get_tools_submenu(app, &app_config)?;

    app.manage(AppMenuItems {
        dark_reader: dark_reader_item,
    });

    Menu::with_items(
        app,
        &[&file_submenu, &edit_submenu, &window_submenu, &tools_submenu],
    )
}

fn active_window(app: &AppHandle) -> Option<WebviewWindow> {
    let windows = app.webview_windows();
    windows
        .values()
        .find(|window| window.is_focused().unwrap_or(false))
        .cloned()
        .or_else(|| app.get_webview_window(app_data::MAIN_WINDOW))
        .or_else(|| windows.values().next().cloned())
}

pub fn handle_menu_click(app: &AppHandle, menu_id: &str) {
    let Some(window) = active_window(app) else {
        return;
    };

    let mut app_config = AppConfig::load();

    match menu_id {
        "zoom_in" => {
            if app_config.zoom_factor < 2.0 {
                app_config.zoom_factor *= SCALE_FACTOR;
                util::zoom_webview(&window, app_config.zoom_factor);
                app_config.save();
            }
        }
        "zoom_out" => {
            if app_config.zoom_factor > 0.1 {
                app_config.zoom_factor /= SCALE_FACTOR;
                util::zoom_webview(&window, app_config.zoom_factor);
                app_config.save();
            }
        }
        "reload" => {
            let _ = window.eval("location.reload();");
        }
        "dark_reader" => {
            app_config.dark_reader_enabled = !app_config.dark_reader_enabled;

            if app_config.dark_reader_enabled {
                let _ = window.eval(JS_ENABLE_DARK_READER);
            } else {
                let _ = window.eval(JS_DISABLE_DARK_READER);
            }

            app_config.save();

            if let Some(menu_items) = app.try_state::<AppMenuItems>() {
                if let Err(err) = menu_items
                    .dark_reader
                    .set_text(app_config.dark_reader_text())
                {
                    eprintln!("failed to set dark reader menu text: {}", err);
                }
            }
        }
        "back" => {
            let _ = window.eval("window.history.back();");
        }
        "forward" => {
            let _ = window.eval("window.history.forward();");
        }
        _ => {
            println!("unhandled menu click: {}", menu_id);
        }
    }
}

// File
fn get_file_submenu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let quit = PredefinedMenuItem::quit(app, None)?;
    Submenu::with_items(app, "File", true, &[&quit])
}

// Edit
fn get_edit_submenu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let copy = PredefinedMenuItem::copy(app, None)?;
    let cut = PredefinedMenuItem::cut(app, None)?;
    let paste = PredefinedMenuItem::paste(app, None)?;
    let select_all = PredefinedMenuItem::select_all(app, None)?;
    let undo = PredefinedMenuItem::undo(app, None)?;
    let redo = PredefinedMenuItem::redo(app, None)?;

    Submenu::with_items(
        app,
        "Edit",
        true,
        &[&copy, &cut, &paste, &select_all, &undo, &redo],
    )
}

// Window
fn get_window_submenu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let minimize = PredefinedMenuItem::minimize(app, None)?;
    let zoom_in = MenuItem::with_id(app, "zoom_in", "Zoom In", true, Some("CmdOrCtrl+="))?;
    let zoom_out = MenuItem::with_id(app, "zoom_out", "Zoom Out", true, Some("CmdOrCtrl+-"))?;
    let back = MenuItem::with_id(app, "back", "Back", true, Some("CmdOrCtrl+["))?;
    let forward = MenuItem::with_id(app, "forward", "Forward", true, Some("CmdOrCtrl+]"))?;
    let reload = MenuItem::with_id(app, "reload", "Reload", true, Some("CmdOrCtrl+R"))?;

    Submenu::with_items(
        app,
        "Window",
        true,
        &[&minimize, &zoom_in, &zoom_out, &back, &forward, &reload],
    )
}

// Tools
fn get_tools_submenu(
    app: &AppHandle,
    app_config: &AppConfig,
) -> tauri::Result<(Submenu<Wry>, MenuItem<Wry>)> {
    let dark_reader = MenuItem::with_id(
        app,
        "dark_reader",
        app_config.dark_reader_text(),
        true,
        Some("CmdOrCtrl+Shift+I"),
    )?;

    let submenu = Submenu::with_items(app, "Tools", true, &[&dark_reader])?;
    Ok((submenu, dark_reader))
}
