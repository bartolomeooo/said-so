use crate::system;
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const REPORT_INTERVAL: Duration = Duration::from_millis(250);
const ATTEMPTS: u32 = 3;

pub struct Model {
    file: &'static str,
    url: &'static str,
    size: u64,
    sha256: &'static str,
}

pub const SPEECH: Model = Model {
    file: "ggml-large-v3-turbo-q5_0.bin",
    url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q5_0.bin",
    size: 574_041_195,
    sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
};

pub const VOICE: Model = Model {
    file: "ggml-silero-v6.2.0.bin",
    url: "https://huggingface.co/ggml-org/whisper-vad/resolve/9ffd54a1e1ee413ddf265af9913beaf518d1639b/ggml-silero-v6.2.0.bin",
    size: 885_098,
    sha256: "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
};

const ALL: [&Model; 2] = [&VOICE, &SPEECH];

impl Model {
    pub fn path(&self) -> Result<PathBuf> {
        Ok(folder()?.join(self.file))
    }

    fn present(&self) -> bool {
        self.path().is_ok_and(|path| size(&path) == self.size)
    }

    fn fetch(&self, progress: &impl Fn(u64)) -> Result<()> {
        let path = self.path()?;
        let part = path.with_extension("part");
        if size(&part) > self.size {
            fs::remove_file(&part)?;
        }
        let mut attempts = 0;
        while size(&part) < self.size {
            let before = size(&part);
            receive(self.url, &part, progress)?;
            attempts = if size(&part) > before { 0 } else { attempts + 1 };
            ensure!(attempts < ATTEMPTS, "The download stopped. Check your connection.");
        }
        if checksum(&part)? != self.sha256 {
            fs::remove_file(&part)?;
            bail!("The downloaded model is damaged. Try again.");
        }
        fs::rename(&part, &path)?;
        Ok(())
    }
}

fn receive(url: &str, part: &Path, progress: &impl Fn(u64)) -> Result<()> {
    let mut size = size(part);
    let mut file = OpenOptions::new().create(true).append(true).open(part)?;
    let mut curl = download_command(url, size).spawn()?;
    let mut output = curl.stdout.take().context("The download could not start.")?;
    let mut block = vec![0; 1 << 18];
    let mut reported = Instant::now();
    loop {
        let read = output.read(&mut block)?;
        if read == 0 {
            break;
        }
        file.write_all(&block[..read]).context("The model could not be saved.")?;
        size += read as u64;
        if reported.elapsed() >= REPORT_INTERVAL {
            progress(size);
            reported = Instant::now();
        }
    }
    curl.wait()?;
    Ok(())
}

pub fn folder() -> Result<PathBuf> {
    Ok(dirs::data_local_dir().context("There is no folder for app data.")?.join("said-so/models"))
}

pub fn ready() -> bool {
    ALL.iter().all(|model| model.present())
}

pub fn download_size() -> u64 {
    ALL.iter().map(|model| model.size).sum()
}

pub fn download(progress: impl Fn(f32)) -> Result<()> {
    fs::create_dir_all(folder()?).context("The model folder could not be created.")?;
    let mut done = 0;
    for model in ALL {
        if !model.present() {
            let report = |bytes: u64| progress((done + bytes) as f32 / download_size() as f32);
            model.fetch(&report)?;
        }
        done += model.size;
    }
    Ok(())
}

fn download_command(url: &str, from: u64) -> Command {
    let mut command = system::command("curl");
    command.args(["--fail", "--silent", "--location", "--proto", "=https"]);
    command.args(["--connect-timeout", "20", "--speed-limit", "1", "--speed-time", "30"]);
    command.args(["--continue-at", &from.to_string(), url]);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    command
}

fn size(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |data| data.len())
}

fn checksum(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut block = vec![0; 1 << 20];
    loop {
        match file.read(&mut block)? {
            0 => return Ok(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect()),
            read => hash.update(&block[..read]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_come_from_fixed_revisions_over_https() {
        for model in ALL {
            assert!(model.url.starts_with("https://huggingface.co/"));
            assert!(model.url.ends_with(model.file));
            let revision = model.url.split('/').rev().nth(1).unwrap();
            assert_eq!(revision.len(), 40, "{revision}");
            assert_eq!(model.sha256.len(), 64);
        }
    }

    #[test]
    fn checksum_matches_a_known_value() {
        let file = std::env::temp_dir().join(format!("said-so-sum-{}", std::process::id()));
        fs::write(&file, "abc").unwrap();
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(checksum(&file).unwrap(), expected);
        fs::remove_file(file).unwrap();
    }
}
