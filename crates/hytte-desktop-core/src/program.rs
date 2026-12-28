use std::io;
use std::process::{Command, Stdio};

pub fn show_window(link: &str) -> io::Result<()> {
    program("hytte-desktop")?.arg(link).status().map(drop)
}

pub(crate) fn program(name: &str) -> io::Result<Command> {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let sibling = std::env::current_exe()?.with_file_name(&name);
    let mut command = if sibling.exists() {
        Command::new(sibling)
    } else {
        Command::new(name)
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    Ok(command)
}
