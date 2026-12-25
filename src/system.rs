use std::process::Command;

#[cfg(windows)]
pub fn command(name: &str) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let program = std::path::Path::new(&root).join("System32").join(format!("{name}.exe"));
    hidden(Command::new(program))
}

#[cfg(not(windows))]
pub fn command(name: &str) -> Command {
    Command::new(name)
}

#[cfg(windows)]
pub fn hidden(mut command: Command) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
pub fn hidden(command: Command) -> Command {
    command
}
