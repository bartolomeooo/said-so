mod protocol;
mod speech;
mod text;
pub mod worker;

use crate::system;
use anyhow::{Context, Result, bail};
pub use protocol::Transcript;
use protocol::{Reply, write_audio};
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

pub const WORKER: &str = "--engine";
pub const WITHOUT_GPU: &str = "--without-gpu";
pub const LANGUAGE: &str = "--language";
pub const PREPARE: &str = "--prepare";
const REST: Duration = Duration::from_secs(120);

enum Job {
    Warm,
    Transcribe(Vec<i16>),
    Rest,
}

pub struct Engine {
    jobs: Sender<Job>,
}

impl Engine {
    pub fn start(
        language: Option<String>,
        report: impl Fn(Result<Transcript>) + Send + 'static,
    ) -> Self {
        let (jobs, queue) = channel();
        std::thread::spawn(move || serve(&queue, Runner::new(language), &report));
        Self { jobs }
    }

    pub fn warm(&self) {
        let _ = self.jobs.send(Job::Warm);
    }

    pub fn transcribe(&self, samples: Vec<i16>) {
        let _ = self.jobs.send(Job::Transcribe(samples));
    }

    pub fn rest(&self) {
        let _ = self.jobs.send(Job::Rest);
    }
}

pub fn prepare() -> Result<()> {
    let mut command = system::hidden(Command::new(std::env::current_exe()?));
    command.args([WORKER, PREPARE]);
    command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut process = command.spawn()?;
    let _still_here = process.stdin.take();
    process.wait()?;
    Ok(())
}

fn serve(queue: &Receiver<Job>, mut runner: Runner, report: &dyn Fn(Result<Transcript>)) {
    let mut resting = false;
    loop {
        let job = if resting { queue.recv_timeout(REST) } else { queue.recv().map_err(Into::into) };
        match job {
            Ok(Job::Warm) => {
                runner.warm();
                resting = false;
            }
            Ok(Job::Transcribe(samples)) => {
                report(runner.transcribe(&samples));
                resting = true;
            }
            Ok(Job::Rest) => resting = true,
            Err(RecvTimeoutError::Timeout) => {
                runner.worker = None;
                resting = false;
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

pub struct Runner {
    worker: Option<Worker>,
    language: Option<String>,
    gpu_failed: bool,
}

impl Runner {
    pub fn new(language: Option<String>) -> Self {
        Self { worker: None, language, gpu_failed: false }
    }

    fn warm(&mut self) {
        if self.worker.is_none() {
            self.worker = Worker::start(!self.gpu_failed, self.language.as_deref()).ok();
        }
    }

    pub fn transcribe(&mut self, samples: &[i16]) -> Result<Transcript> {
        let mut result = self.attempt(samples);
        if result.is_err() && !self.gpu_failed {
            self.gpu_failed = true;
            result = self.attempt(samples);
        }
        if let Ok(Transcript { language: Some(language), .. }) = &result {
            self.language = Some(language.clone());
        }
        result
    }

    fn attempt(&mut self, samples: &[i16]) -> Result<Transcript> {
        self.warm();
        let worker = self.worker.as_mut().context("The speech engine did not start.")?;
        let result = worker.transcribe(samples);
        if result.is_err() {
            self.worker = None;
        }
        result
    }
}

struct Worker {
    process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Worker {
    fn start(gpu: bool, language: Option<&str>) -> Result<Self> {
        let mut command = system::hidden(Command::new(std::env::current_exe()?));
        command.arg(WORKER);
        if !gpu {
            command.arg(WITHOUT_GPU);
        }
        if let Some(language) = language {
            command.args([LANGUAGE, language]);
        }
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut process = command.spawn()?;
        let input = process.stdin.take().context("no input")?;
        let output = BufReader::new(process.stdout.take().context("no output")?);
        Ok(Self { process, input, output })
    }

    fn transcribe(&mut self, samples: &[i16]) -> Result<Transcript> {
        write_audio(&mut self.input, samples).context("The speech engine stopped.")?;
        let mut line = String::new();
        self.output.read_line(&mut line)?;
        match serde_json::from_str(&line).context("The speech engine stopped.")? {
            Reply::Text(transcript) => Ok(transcript),
            Reply::Failed(message) => bail!(message),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
