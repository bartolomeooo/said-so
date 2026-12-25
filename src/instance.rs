use anyhow::Result;
use interprocess::local_socket::{Listener, ListenerOptions, Name, Stream, prelude::*};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

const RESTART_PATIENCE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Show,
    Toggle,
}

impl Request {
    fn word(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Toggle => "toggle",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        [Self::Show, Self::Toggle].into_iter().find(|request| request.word() == word.trim())
    }
}

pub fn send(request: Request) -> bool {
    let Ok(mut stream) = name().and_then(|name| Ok(Stream::connect(name)?)) else { return false };
    writeln!(stream, "{}", request.word()).is_ok()
}

pub fn wait_for_exit() {
    let start = Instant::now();
    while start.elapsed() < RESTART_PATIENCE {
        if name().and_then(|name| Ok(Stream::connect(name)?)).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn listen(handle: impl Fn(Request) + Send + 'static) -> Result<()> {
    let listener: Listener =
        ListenerOptions::new().name(name()?).try_overwrite(true).create_sync()?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            let _ = BufReader::new(stream).read_line(&mut line);
            if let Some(request) = Request::parse(&line) {
                handle(request);
            }
        }
    });
    Ok(())
}

#[cfg(windows)]
fn name() -> Result<Name<'static>> {
    use interprocess::local_socket::GenericNamespaced;
    let user = std::env::var("USERNAME").unwrap_or_default();
    Ok(format!("said-so-{user}").to_ns_name::<GenericNamespaced>()?)
}

#[cfg(not(windows))]
fn name() -> Result<Name<'static>> {
    use anyhow::Context;
    use interprocess::local_socket::GenericFilePath;
    let folder = dirs::runtime_dir()
        .or_else(|| Some(dirs::data_local_dir()?.join("said-so")))
        .context("There is no folder for app data.")?;
    std::fs::create_dir_all(&folder)?;
    Ok(folder.join("said-so.sock").to_fs_name::<GenericFilePath>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_requests_are_accepted() {
        assert_eq!(Request::parse("toggle\n"), Some(Request::Toggle));
        assert_eq!(Request::parse("show"), Some(Request::Show));
        assert_eq!(Request::parse("quit"), None);
        assert_eq!(Request::parse(""), None);
    }
}
