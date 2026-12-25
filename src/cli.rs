use crate::audio;
use crate::dsp::{RATE, Resampler};
use crate::engine::Runner;
use crate::models;
use anyhow::{Context, Result};
use hound::{SampleFormat, WavReader};

pub const HELP: &str = "\
Said So: speak, and get the text

Usage: said-so [option]

  (no option)          open the window
  --toggle             start or stop recording in the running app
  --transcribe <file>  print the text of a WAV recording
  --list-microphones   print the microphones
  --version            show the version
  --help               show this help";

pub fn list_microphones() {
    let default = audio::default_microphone();
    for microphone in audio::microphones() {
        let mark = if Some(&microphone) == default.as_ref() { "*" } else { " " };
        println!("{mark} {}", microphone.name);
    }
}

pub fn transcribe(file: &str) -> Result<()> {
    if !models::ready() {
        eprintln!("Downloading the speech model ({} MB)", models::download_size() / 1_000_000);
        models::download(|part| eprint!("\r{:.0}%", part * 100.0))?;
        eprintln!();
    }
    println!("{}", Runner::new(None).transcribe(&read(file)?)?.text);
    Ok(())
}

fn read(file: &str) -> Result<Vec<i16>> {
    let reader = WavReader::open(file).with_context(|| format!("{file} is not a WAV file."))?;
    let format = reader.spec();
    let samples: Vec<f32> = match format.sample_format {
        SampleFormat::Float => reader.into_samples::<f32>().collect::<Result<_, _>>()?,
        SampleFormat::Int => {
            let loudest = (1_i64 << (format.bits_per_sample - 1)) as f32;
            let whole = reader.into_samples::<i32>();
            whole.map(|sample| Ok(sample? as f32 / loudest)).collect::<Result<_>>()?
        }
    };
    let channels = usize::from(format.channels.max(1));
    let mut mono: Vec<f32> =
        samples.chunks(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32).collect();
    if format.sample_rate != RATE {
        let mut converted = Vec::new();
        Resampler::new(format.sample_rate).push(&mono, &mut converted);
        mono = converted;
    }
    Ok(mono.iter().map(|sample| (sample * 32767.0) as i16).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hound::{WavSpec, WavWriter};

    #[test]
    fn any_wav_becomes_mono_at_the_right_rate() {
        let file = std::env::temp_dir().join(format!("said-so-{}.wav", std::process::id()));
        let spec = WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 24,
            sample_format: SampleFormat::Int,
        };
        let mut writer = WavWriter::create(&file, spec).unwrap();
        for _ in 0..48_000 {
            writer.write_sample(1 << 22).unwrap();
            writer.write_sample(0).unwrap();
        }
        writer.finalize().unwrap();
        let samples = read(file.to_str().unwrap()).unwrap();
        assert!((15_900..=16_000).contains(&samples.len()), "{}", samples.len());
        assert!((samples[8000] - 8192).abs() < 40, "{}", samples[8000]);
        assert!(read("missing.wav").is_err());
        std::fs::remove_file(file).unwrap();
    }
}
