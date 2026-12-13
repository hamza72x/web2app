### Intro

Convert any web page into a desktop app (but, lightweight ~3MB)

-   The bundle size will be around 3MB
-   Demo: [https://i.imgur.com/BLr03oF.mp4](https://i.imgur.com/BLr03oF.mp4)

### Pre-requisites

Follow the official [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

#### macOS

```bash
# Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

#### Linux

First install the Rust toolchain:
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then install the Tauri v2 system dependencies for your Linux distribution:

<details>
<summary>Ubuntu / Debian (and derivatives such as Pop!_OS, KDE Neon, etc.)</summary>

```sh
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

</details>

<details>
<summary>Fedora</summary>

```sh
sudo dnf check-update
sudo dnf install -y webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel libxdo-devel
```

</details>

<details>
<summary>OpenSUSE</summary>

```sh
sudo zypper in -y webkit2gtk3-devel libopenssl-devel curl wget file libappindicator3-1 librsvg-devel
```

</details>

<details>
<summary>Other</summary>

See the [Tauri v2 Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux) for your distribution (requires `webkit2gtk-4.1` development libraries).

</details>

#### Windows

-   Setup Tauri v2 prerequisites for Windows: [https://v2.tauri.app/start/prerequisites/#windows](https://v2.tauri.app/start/prerequisites/#windows)

### Install

Requires Rust 1.92+ and Tauri CLI v2:

```bash
cargo install tauri-cli --version "^2" --locked

cargo install web2app
```

### Usages

```bash
# Run with args

web2app args -n Notion -u https://www.notion.so -i icon.png
```

```bash
# Run with interactive mode

web2app interactive

# 🍀 Enter Name (TestApp):
# 🍀 Enter URL (https://trello.com):
# 🍀 Enter Description (An example application.):
# 🍀 Enter Version (0.1.0):
# 🍀 Enter Author (John Doe):
# 🍀 Enter Identifier (com.example.testapp):
# 🍀 Enter Icon (icon_path.png):
# 🍀 Enter User Agent (Mozilla/5.0):
```

### Output

-   The output will be saved in `$HOME/web2app_apps/<name>` directory.

### Roadmap

-   [x] Zoom In/Out
-   [x] Reload
-   [x] Standard Copy/Paste
-   [x] Custom User Agent
-   [x] Desktop Notification (working for some apps)
-   [x] Back and forward navigation
-   [ ] Automatically fetch icon from website
-   [ ] Dark Reader Extension (already there but, not fully working)
-   [ ] Retain window size and position after restart
-   [ ] Separate `web2app_apps` repo to host common built apps through Github Action
-   [ ] File download support

### Libraries

-   [Tauri v2](https://github.com/tauri-apps/tauri)
-   [home](https://github.com/brson/home)
