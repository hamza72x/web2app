use base64::Engine;
use clap::{Parser, Subcommand};
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Builds the app with the given arguments.")]
    Args(Args),

    #[command(about = "Builds the app with interactive input.")]
    Interactive,
}

#[derive(Parser)]
pub struct Args {
    #[arg(short, long, help = "The name of the app")]
    pub name: String,

    #[arg(short, long, help = "The URL of the app")]
    pub url: String,

    #[arg(short, long, help = "The description of the app", default_value_t = String::from("An example application."))]
    pub description: String,

    #[arg(short, long, help = "The version of the app", default_value_t = String::from("0.1.0"))]
    pub version: String,

    #[arg(short, long, help = "The author of the app", default_value_t = String::from("John Doe"))]
    pub author: String,

    #[arg(short = 't', long, help = "The identifier of the app", default_value_t = String::from("com.example.testapp"))]
    pub identifier: String,

    #[arg(short = 'i', long, help = "The icon of the app")]
    pub icon: Option<String>,

    #[arg(
        short = 'r',
        long,
        help = "The release build of the app",
        default_value_t = true
    )]
    pub is_release_build: bool,

    #[arg(short = 'g', long, help = "Custom user agent")]
    pub user_agent: Option<String>,
}

// methods
impl Args {
    pub fn update_default_identifier(&mut self) {
        // if identifier is not given, generate from args.url
        if self.identifier == "com.example.testapp" {
            self.identifier = get_identifier_from_url(&self.url);
        }
    }

    pub fn package_name(&self) -> String {
        let sanitized: String = self
            .name
            .to_lowercase()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();

        let trimmed = sanitized.trim_matches(['_', '-']);
        if trimmed.is_empty() {
            "web2app_app".to_string()
        } else if trimmed.starts_with(|c: char| c.is_ascii_digit()) {
            format!("app_{trimmed}")
        } else {
            trimmed.to_string()
        }
    }

    // build_dir is the path to the build directory
    // e.g: "$HOME/web2app_apps/app_name"
    pub fn build_dir(&self) -> String {
        let home_dir = home::home_dir().unwrap().display().to_string();

        let path = Path::new(&home_dir);
        let path = path.join("web2app_apps");
        let path = path.join(self.package_name());

        path.as_path().display().to_string()
    }

    // icon_path is the path to the icon file in the build directory
    // e.g: for the file "icon.png" the path would be "$HOME/web2app_apps/app_name/icons/app-icon.png"
    pub fn app_icon_path(&self) -> String {
        let build_dir = self.build_dir();
        let path = Path::new(&build_dir);
        let path = path.join("icons").join("app-icon.png");

        path.to_str().unwrap().to_string()
    }

    // bundle_dir is the path to the bundle directory
    // e.g: "$HOME/web2app_apps/app_name/target/debug/bundle"
    pub fn bundle_dir(&self) -> String {
        let build_dir = self.build_dir();
        let path = Path::new(&build_dir);

        let build_type = if self.is_release_build {
            "release"
        } else {
            "debug"
        };

        let path = path.join("target").join(build_type).join("bundle");
        path.to_str().unwrap().to_string()
    }

    pub fn print(&self) {
        println!("name: {}", self.name);
        println!("url: {}", self.url);
        println!("description: {}", self.description);
        println!("version: {}", self.version);
        println!("author: {}", self.author);
        println!("identifier: {}", self.identifier);
        println!(
            "icon: {}",
            self.icon.as_ref().unwrap_or(&String::from("None"))
        );
        println!(
            "User Agent: {}",
            self.user_agent.as_ref().unwrap_or(&String::from("Default"))
        );
        println!();
        println!("🚀 build_dir: {}", self.build_dir());
    }
}

pub struct FileBuildData<'a> {
    pub file: File,
    pub data_b64: &'a str,
    // map if search and replace text
    pub search_replace_texts: Option<HashMap<String, String>>,
}

impl FileBuildData<'_> {
    pub fn decode_and_write(&mut self) {
        let data = base64::engine::general_purpose::STANDARD
            .decode(self.data_b64)
            .unwrap();
        let mut data = String::from_utf8(data).unwrap();
        if let Some(search_replace_texts) = &self.search_replace_texts {
            for (key, value) in search_replace_texts {
                data = data.replace(key.as_str(), value);
            }
        }
        self.file.write_all(data.as_bytes()).unwrap();
    }
}

fn get_identifier_from_url(url: &str) -> String {
    let trimmed = url.trim();
    let stripped = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);

    let host = stripped.split(['/', '?', '#', ':']).next().unwrap_or("app");

    let mut identifier = String::new();
    let mut prev_dot = false;
    for c in host.chars() {
        if c.is_ascii_alphanumeric() || c == '-' {
            identifier.push(c.to_ascii_lowercase());
            prev_dot = false;
        } else if !prev_dot && !identifier.is_empty() {
            identifier.push('.');
            prev_dot = true;
        }
    }

    let identifier = identifier.trim_matches('.');
    if identifier.is_empty() {
        "com.example.web2app".to_string()
    } else {
        format!("{identifier}.web2app")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_from_urls() {
        assert_eq!(
            get_identifier_from_url("https://www.notion.so/"),
            "www.notion.so.web2app"
        );
        assert_eq!(
            get_identifier_from_url("https://trello.com/b/1234/board?foo=bar"),
            "trello.com.web2app"
        );
        assert_eq!(
            get_identifier_from_url("http://localhost:3000/dashboard"),
            "localhost.web2app"
        );
    }

    #[test]
    fn package_name_sanitizes_spaces_and_digits() {
        let mut args = Args {
            name: "My Notion App!".to_string(),
            url: "https://www.notion.so/".to_string(),
            description: "desc".to_string(),
            version: "0.1.0".to_string(),
            author: "author".to_string(),
            identifier: "com.example.testapp".to_string(),
            icon: None,
            is_release_build: true,
            user_agent: None,
        };
        assert_eq!(args.package_name(), "my_notion_app");

        args.name = "123App".to_string();
        assert_eq!(args.package_name(), "app_123app");
    }
}
