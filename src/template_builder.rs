use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use super::consts;
use super::generated;
use super::model::Args;
use super::model::FileBuildData;

fn escape_double_quoted(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn build_template_files(args: &Args) -> Vec<FileBuildData<'static>> {
    build_template_files_in_dir(args, Path::new(&args.build_dir()))
}

pub fn build_template_files_in_dir(args: &Args, base_dir: &Path) -> Vec<FileBuildData<'static>> {
    let dest_file = |rel: &str| File::create(base_dir.join(rel)).unwrap();
    let package_name = args.package_name();
    let escaped_name = escape_double_quoted(&args.name);
    let escaped_url = escape_double_quoted(&args.url);
    let escaped_description = escape_double_quoted(&args.description);
    let escaped_version = escape_double_quoted(&args.version);
    let escaped_identifier = escape_double_quoted(&args.identifier);

    vec![
        // template/src/app_config.rs
        FileBuildData {
            file: dest_file("src/app_config.rs"),
            data_b64: generated::FILE_APP_CONFIG_RS,
            search_replace_texts: None,
        },
        // template/src/app_menu.rs
        FileBuildData {
            file: dest_file("src/app_menu.rs"),
            data_b64: generated::FILE_APP_MENU_RS,
            search_replace_texts: None,
        },
        // template/src/app_data.rs
        FileBuildData {
            file: dest_file("src/app_data.rs"),
            data_b64: generated::FILE_APP_DATA_RS,
            search_replace_texts: {
                let mut map = HashMap::new();
                if let Some(user_agent) = &args.user_agent {
                    map.insert(
                        String::from("pub const USER_AGENT: Option<&str> = None;"),
                        format!(
                            "pub const USER_AGENT: Option<&str> = Some(\"{}\");",
                            escape_double_quoted(user_agent)
                        ),
                    );
                }
                map.insert(
                    String::from("pub const APP_NAME: &str = \"app_name\";"),
                    format!("pub const APP_NAME: &str = \"{}\";", escaped_name),
                );
                map.insert(
                    String::from("pub const URL: &str = \"https://google.com\";"),
                    format!("pub const URL: &str = \"{}\";", escaped_url),
                );
                Some(map)
            },
        },
        // template/src/builder.rs
        FileBuildData {
            file: dest_file("src/builder.rs"),
            data_b64: generated::FILE_BUILDER_RS,
            search_replace_texts: None,
        },
        // template/src/generated.rs
        FileBuildData {
            file: dest_file("src/generated.rs"),
            data_b64: generated::FILE_GENERATED_RS,
            search_replace_texts: None,
        },
        // template/src/main.rs
        FileBuildData {
            file: dest_file("src/main.rs"),
            data_b64: generated::FILE_MAIN_RS,
            search_replace_texts: None,
        },
        // template/src/util.rs
        FileBuildData {
            file: dest_file("src/util.rs"),
            data_b64: generated::FILE_UTIL_RS,
            search_replace_texts: None,
        },
        // template/capabilities/default.json
        FileBuildData {
            file: dest_file("capabilities/default.json"),
            data_b64: generated::FILE_CAPABILITIES_DEFAULT_JSON,
            search_replace_texts: None,
        },
        // template/build.rs
        FileBuildData {
            file: dest_file("build.rs"),
            data_b64: generated::FILE_BUILD_RS,
            search_replace_texts: None,
        },
        // template/Cargo.toml
        FileBuildData {
            file: dest_file("Cargo.toml"),
            data_b64: generated::FILE_CARGO_TOML,
            search_replace_texts: {
                let mut map = HashMap::new();
                map.insert(
                    String::from("name = \"app_name_lowercased\""),
                    format!("name = \"{}\"", package_name),
                );
                map.insert(
                    String::from("description = \"test_description\""),
                    format!("description = \"{}\"", escaped_description),
                );
                map.insert(
                    String::from("version = \"0.1.0\""),
                    format!("version = \"{}\"", escaped_version),
                );
                Some(map)
            },
        },
        // template/Cargo.lock
        FileBuildData {
            file: dest_file("Cargo.lock"),
            data_b64: generated::FILE_CARGO_LOCK,
            search_replace_texts: {
                let mut map = HashMap::new();
                map.insert(
                    String::from("name = \"app_name_lowercased\""),
                    format!("name = \"{}\"", package_name),
                );
                Some(map)
            },
        },
        // template/tauri.conf.json
        FileBuildData {
            file: dest_file("tauri.conf.json"),
            data_b64: generated::FILE_TAURI_CONF_JSON,
            search_replace_texts: {
                let mut map = HashMap::new();
                map.insert(
                    String::from("\"productName\": \"app_name\""),
                    format!("\"productName\": \"{}\"", escaped_name),
                );
                map.insert(
                    String::from("\"identifier\": \"com.example.test\""),
                    format!("\"identifier\": \"{}\"", escaped_identifier),
                );
                map.insert(
                    String::from("\"version\": \"0.1.0\""),
                    format!("\"version\": \"{}\"", escaped_version),
                );
                if args.icon.is_some() {
                    map.insert(
                        String::from("\"icon\": []"),
                        format!("\"icon\": [{}]", consts::TAURI_ICON_ELEMENTS),
                    );
                }
                Some(map)
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn embedded_templates_match_disk_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let pairs = [
            ("template/src/app_config.rs", generated::FILE_APP_CONFIG_RS),
            ("template/src/app_data.rs", generated::FILE_APP_DATA_RS),
            ("template/src/app_menu.rs", generated::FILE_APP_MENU_RS),
            ("template/src/builder.rs", generated::FILE_BUILDER_RS),
            ("template/src/generated.rs", generated::FILE_GENERATED_RS),
            ("template/src/main.rs", generated::FILE_MAIN_RS),
            ("template/src/util.rs", generated::FILE_UTIL_RS),
            (
                "template/capabilities/default.json",
                generated::FILE_CAPABILITIES_DEFAULT_JSON,
            ),
            ("template/build.rs", generated::FILE_BUILD_RS),
            ("template/Cargo.toml", generated::FILE_CARGO_TOML),
            ("template/Cargo.lock", generated::FILE_CARGO_LOCK),
            ("template/tauri.conf.json", generated::FILE_TAURI_CONF_JSON),
        ];

        for (rel, b64) in pairs {
            let expected = fs::read(root.join(rel)).unwrap();
            let actual = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap();
            assert_eq!(
                actual, expected,
                "src/generated.rs is out of sync with {rel}; run `make build_template`"
            );
        }
    }

    #[test]
    fn build_template_files_applies_all_replacements() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp = std::env::temp_dir().join(format!("web2app_test_{nanos}"));
        fs::create_dir_all(tmp.join("src")).unwrap();
        fs::create_dir_all(tmp.join("capabilities")).unwrap();

        let args = Args {
            name: "My Notion".to_string(),
            url: "https://www.notion.so/".to_string(),
            description: "Notion wrapper".to_string(),
            version: "1.2.3".to_string(),
            author: "Tester".to_string(),
            identifier: "www.notion.so.web2app".to_string(),
            icon: Some("icon.png".to_string()),
            is_release_build: true,
            user_agent: Some("CustomUA/1.0".to_string()),
        };

        let mut files = build_template_files_in_dir(&args, &tmp);
        for file in files.iter_mut() {
            file.decode_and_write();
        }

        let app_data = fs::read_to_string(tmp.join("src/app_data.rs")).unwrap();
        assert!(app_data.contains("pub const APP_NAME: &str = \"My Notion\";"));
        assert!(app_data.contains("pub const URL: &str = \"https://www.notion.so/\";"));
        assert!(app_data.contains("pub const USER_AGENT: Option<&str> = Some(\"CustomUA/1.0\");"));

        let cargo_toml = fs::read_to_string(tmp.join("Cargo.toml")).unwrap();
        assert!(cargo_toml.contains("name = \"my_notion\""));
        assert!(cargo_toml.contains("description = \"Notion wrapper\""));
        assert!(cargo_toml.contains("version = \"1.2.3\""));

        let cargo_lock = fs::read_to_string(tmp.join("Cargo.lock")).unwrap();
        assert!(cargo_lock.contains("name = \"my_notion\""));

        let tauri_conf = fs::read_to_string(tmp.join("tauri.conf.json")).unwrap();
        assert!(tauri_conf.contains("\"productName\": \"My Notion\""));
        assert!(tauri_conf.contains("\"identifier\": \"www.notion.so.web2app\""));
        assert!(tauri_conf.contains("\"version\": \"1.2.3\""));
        assert!(tauri_conf.contains("\"icons/128x128@2x.png\""));

        let capabilities = fs::read_to_string(tmp.join("capabilities/default.json")).unwrap();
        assert!(capabilities.contains("\"notification:default\""));
        assert!(capabilities.contains("\"allow-open-browser\""));
        assert!(capabilities.contains("\"allow-open-new-window\""));

        fs::remove_dir_all(&tmp).unwrap();
    }
}
