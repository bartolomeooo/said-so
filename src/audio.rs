use crate::dsp::{Frame, Meter, Resampler};
use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    SupportedBufferSize,
};
use rtrb::{Consumer, Producer, RingBuffer};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

const TICK: Duration = Duration::from_millis(40);
const DELIVERIES_PER_SECOND: u32 = 25;
const SECONDS_IN_RESERVE: usize = 3;
const OPEN_TIMEOUT: Option<Duration> = Some(Duration::from_secs(3));

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Microphone {
    pub id: String,
    pub name: String,
}

pub enum Sound {
    Frame(Frame),
    Finished(Vec<i16>),
    Failed(String),
}

pub struct Recording {
    stop: Sender<()>,
}

impl Recording {
    pub fn start(microphone: Option<Microphone>, report: impl Fn(Sound) + Send + 'static) -> Self {
        let (stop, stopped) = channel();
        std::thread::spawn(move || match record(microphone.as_ref(), &stopped, &report) {
            Ok(Some(samples)) => report(Sound::Finished(samples)),
            Ok(None) => {}
            Err(e) => report(Sound::Failed(format!("{e:#}"))),
        });
        Self { stop }
    }

    pub fn finish(self) {
        let _ = self.stop.send(());
    }
}

pub fn microphones() -> Vec<Microphone> {
    let Ok(devices) = host().input_devices() else { return Vec::new() };
    let mut found: Vec<_> = devices.filter_map(|device| describe(&device)).collect();
    found.sort_by_key(|microphone| microphone.name.to_lowercase());
    found
}

pub fn default_microphone() -> Option<Microphone> {
    describe(&host().default_input_device()?)
}

fn host() -> cpal::Host {
    #[cfg(target_os = "linux")]
    if let Ok(host) = cpal::host_from_id(cpal::HostId::PulseAudio) {
        return host;
    }
    cpal::default_host()
}

fn describe(device: &cpal::Device) -> Option<Microphone> {
    Some(Microphone {
        id: device.id().ok()?.to_string(),
        name: device.description().ok()?.name().to_owned(),
    })
}

fn open(microphone: Option<&Microphone>) -> Result<cpal::Device> {
    let host = host();
    let chosen = microphone
        .and_then(|microphone| microphone.id.parse().ok())
        .and_then(|id| host.device_by_id(&id));
    chosen.or_else(|| host.default_input_device()).context("No microphone is connected.")
}

fn record(
    microphone: Option<&Microphone>,
    stopped: &Receiver<()>,
    report: &dyn Fn(Sound),
) -> Result<Option<Vec<i16>>> {
    let (_stream, mut input) = listen(&open(microphone)?)?;
    let mut resampler = Resampler::new(input.rate);
    let mut meter = Meter::new();
    let mut samples = Vec::new();
    let mut block = Vec::new();
    loop {
        let signal = stopped.recv_timeout(TICK);
        if signal == Err(RecvTimeoutError::Disconnected) {
            return Ok(None);
        }
        block.clear();
        resampler.push(&input.take(), &mut block);
        samples.extend(block.iter().map(|sample| (sample * 32767.0) as i16));
        if signal.is_ok() || (input.failed.load(Relaxed) && !samples.is_empty()) {
            return Ok(Some(samples));
        }
        if input.failed.load(Relaxed) {
            bail!("The microphone stopped working.");
        }
        meter.push(&block);
        report(Sound::Frame(meter.frame()));
    }
}

struct Input {
    samples: Consumer<f32>,
    failed: Arc<AtomicBool>,
    rate: u32,
}

impl Input {
    fn take(&mut self) -> Vec<f32> {
        let ready = self.samples.slots();
        (0..ready).filter_map(|_| self.samples.pop().ok()).collect()
    }
}

fn listen(device: &cpal::Device) -> Result<(Stream, Input)> {
    let config = device.default_input_config().context("The microphone cannot be used.")?;
    let format = config.sample_format();
    let sizes = *config.buffer_size();
    let mut config = config.config();
    let rate = config.sample_rate;
    if cfg!(target_os = "linux") {
        config.buffer_size = short_deliveries(rate, sizes);
    }
    let (sender, samples) = RingBuffer::new(rate as usize * SECONDS_IN_RESERVE);
    let failed = Arc::new(AtomicBool::new(false));
    let stream = match format {
        SampleFormat::F32 => build::<f32>(device, config, sender, &failed),
        SampleFormat::I16 => build::<i16>(device, config, sender, &failed),
        SampleFormat::I32 => build::<i32>(device, config, sender, &failed),
        other => bail!("The microphone uses an unsupported format ({other})."),
    }
    .context("The microphone could not be opened.")?;
    stream.play().context("The microphone could not be started.")?;
    Ok((stream, Input { samples, failed, rate }))
}

fn short_deliveries(rate: u32, sizes: SupportedBufferSize) -> BufferSize {
    match sizes {
        SupportedBufferSize::Range { min, max } if min <= max => {
            BufferSize::Fixed((rate / DELIVERIES_PER_SECOND).clamp(min, max))
        }
        _ => BufferSize::Default,
    }
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut sender: Producer<f32>,
    failed: &Arc<AtomicBool>,
) -> Result<Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels.max(1));
    let share = 1.0 / channels as f32;
    let failed = failed.clone();
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _| {
            for frame in data.chunks_exact(channels) {
                let sum: f32 = frame.iter().map(|sample| f32::from_sample_(*sample)).sum();
                let _ = sender.push(sum * share);
            }
        },
        move |e: cpal::Error| match e.kind() {
            ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied => {}
            _ => failed.store(true, Relaxed),
        },
        OPEN_TIMEOUT,
    )?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_is_asked_for_in_short_deliveries() {
        let range = |min, max| SupportedBufferSize::Range { min, max };
        assert_eq!(short_deliveries(48_000, range(1, 1 << 20)), BufferSize::Fixed(1920));
        assert_eq!(short_deliveries(48_000, range(4096, 8192)), BufferSize::Fixed(4096));
        assert_eq!(short_deliveries(48_000, SupportedBufferSize::Unknown), BufferSize::Default);
    }
}
