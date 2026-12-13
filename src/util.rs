use std::collections::HashMap;
use std::fs;
use std::io;
use std::path;
use std::process;

pub fn open_dir_in_explorer(dir: &str) {
    let cli_data: HashMap<&str, &str> = [
        ("windows", "explorer"),
        ("linux", "xdg-open"),
        ("macos", "open"),
    ]
    .iter()
    .cloned()
    .collect();

    if let Some(cmd) = cli_data.get(std::env::consts::OS) {
        if let Err(err) = process::Command::new(cmd).arg(dir).spawn() {
            eprintln!("failed to open output directory {}: {}", dir, err);
        }
    }
}

pub fn run_os_command(program: &str, args: &[&str], command_dir: Option<&str>) -> io::Result<()> {
    let mut command = process::Command::new(program);

    if let Some(dir) = command_dir {
        command.current_dir(dir);
    }

    command.args(args);

    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "command `{} {}` exited with status {}",
            program,
            args.join(" "),
            status
        )));
    }

    Ok(())
}

pub fn re_create_dir(name: &str) -> io::Result<()> {
    let dir = path::Path::new(&name);

    // first delete the directory if it exists
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }

    fs::create_dir_all(dir)
}

pub fn copy_file(source: &str, dest: String) -> io::Result<()> {
    fs::copy(source, dest)?;
    Ok(())
}
