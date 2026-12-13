use super::app_config::AppConfig;
use super::app_data;
use super::app_menu;
use super::generated;
use super::util;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

// handlers, js -> rust

// open new window handler
#[tauri::command]
fn open_new_window(app_handle: AppHandle, url: String) -> Result<(), String> {
    println!("[rust handler] open new window: {}", url);
    let label = format!("win_{}", util::alphanumeric(url.as_str(), '_'));
    create_a_window(&app_handle, &label, url.as_str())
}

// open_browser handler
#[tauri::command]
fn open_browser(app_handle: AppHandle, url: String) -> Result<(), String> {
    println!("[rust handler] open browser: {}", url);
    util::open_browser(&app_handle, url.as_str())
}

pub fn build_tauri_app() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .menu(app_menu::build_menu)
        .on_menu_event(|app, event| {
            app_menu::handle_menu_click(app, event.id().as_ref());
        })
        .setup(|app| {
            create_a_window(app.handle(), app_data::MAIN_WINDOW, app_data::URL)
                .map_err(std::io::Error::other)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![open_new_window, open_browser])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn create_a_window(app: &AppHandle, label: &str, url: &str) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window(label) {
        let _ = existing.set_focus();
        return Ok(());
    }

    let app_config = AppConfig::load();
    let parsed_url = util::parse_http_url(url)?;
    let window_url = WebviewUrl::External(parsed_url);

    let mut builder = WebviewWindowBuilder::new(app, label, window_url)
        .title(app_data::APP_NAME)
        .initialization_script(generated::INIT_SCRIPT);

    if let Some(user_agent) = app_data::USER_AGENT {
        builder = builder.user_agent(user_agent);
    }

    let window = builder
        .build()
        .map_err(|err| format!("error while creating window: {err}"))?;

    // zoom
    util::zoom_webview(&window, app_config.zoom_factor);

    Ok(())
}

#[cfg(test)]
mod tests {
    use tauri::ipc::Origin;
    use tauri::Url;

    #[test]
    fn remote_origins_can_invoke_allowed_commands_and_notifications() {
        let mut context: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let authority = context.runtime_authority_mut();

        let origins = [
            "https://www.notion.so/workspace/page",
            "https://google.com/",
            "http://localhost:3000/dashboard",
            "https://example.com:8443/app",
        ];

        let allowed_commands = [
            "open_browser",
            "open_new_window",
            "plugin:notification|notify",
            "plugin:notification|request_permission",
            "plugin:notification|is_permission_granted",
        ];

        for raw_url in origins {
            let origin = Origin::Remote {
                url: Url::parse(raw_url).unwrap(),
            };
            for window in ["main", "win_https___example_com"] {
                for cmd in allowed_commands {
                    assert!(
                        authority.resolve_access(cmd, window, window, &origin).is_some(),
                        "expected `{cmd}` to be allowed for `{raw_url}` on window `{window}`"
                    );
                }

                assert!(
                    authority
                        .resolve_access("plugin:opener|open_path", window, window, &origin)
                        .is_none(),
                    "expected `plugin:opener|open_path` to be denied for `{raw_url}`"
                );
            }
        }
    }
}
