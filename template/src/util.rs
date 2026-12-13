use tauri::{AppHandle, Url, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

pub fn zoom_webview(window: &WebviewWindow, factor: f64) {
    if let Err(err) = window.set_zoom(factor) {
        eprintln!("error while setting webview zoom: {}", err);
    }
}

// alphanumeric filters a string to only contain ASCII alphanumeric characters
// and replaces all other characters with the given character
pub fn alphanumeric(s: &str, replace: char) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { replace })
        .collect()
}

pub fn parse_http_url(raw: &str) -> Result<Url, String> {
    let parsed = Url::parse(raw).map_err(|e| format!("invalid url: {e}"))?;
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        scheme => Err(format!("unsupported url scheme: {scheme}")),
    }
}

pub fn open_browser(app: &AppHandle, url: &str) -> Result<(), String> {
    let parsed = Url::parse(url).map_err(|e| format!("invalid url: {e}"))?;
    match parsed.scheme() {
        "http" | "https" | "mailto" | "tel" => {}
        scheme => return Err(format!("unsupported url scheme: {scheme}")),
    }

    app.opener()
        .open_url(parsed.as_str(), None::<&str>)
        .map_err(|e| format!("failed to open browser: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_http_url_allows_http_and_https_only() {
        assert!(parse_http_url("https://www.notion.so/page").is_ok());
        assert!(parse_http_url("http://localhost:3000/app").is_ok());
        assert!(parse_http_url("file:///etc/passwd").is_err());
        assert!(parse_http_url("javascript:alert(1)").is_err());
        assert!(parse_http_url("not a url").is_err());
    }

    #[test]
    fn alphanumeric_replaces_non_ascii_chars() {
        assert_eq!(
            alphanumeric("https://example.com/a-b?c=1", '_'),
            "https___example_com_a_b_c_1"
        );
        assert_eq!(alphanumeric("héllo", '_'), "h_llo");
    }
}
