use crate::models;
use anyhow::{Context, Result};
use whisper_rs::{WhisperVadContext, WhisperVadContextParams, WhisperVadParams};

const RATE: usize = 16_000;
const HUNDREDTH: usize = RATE / 100;
const PADDING: usize = RATE / 4;

#[derive(Debug, PartialEq)]
pub struct Cut {
    pub at: i64,
    pub removed: i64,
}

#[derive(Debug, Default, PartialEq)]
pub struct Speech {
    pub samples: Vec<f32>,
    pub cuts: Vec<Cut>,
}

pub struct Detector {
    context: WhisperVadContext,
}

impl Detector {
    pub fn load() -> Result<Self> {
        let path = models::VOICE.path()?;
        let path = path.to_str().context("The model folder has an odd name.")?;
        let mut params = WhisperVadContextParams::new();
        params.set_n_threads(1);
        params.set_use_gpu(false);
        let context = WhisperVadContext::new(path, params)
            .context("The voice detection model could not be loaded.")?;
        Ok(Self { context })
    }

    pub fn find(&mut self, samples: &[f32]) -> Result<Speech> {
        let mut params = WhisperVadParams::new();
        params.set_min_speech_duration(150);
        params.set_min_silence_duration(300);
        params.set_speech_pad(0);
        let found = self
            .context
            .segments_from_samples(params, samples)
            .context("The recording could not be searched for speech.")?;
        let spoken: Vec<_> = found
            .map(|part| (part.start as usize * HUNDREDTH, part.end as usize * HUNDREDTH))
            .collect();
        Ok(keep(samples, &spoken))
    }
}

fn keep(samples: &[f32], spoken: &[(usize, usize)]) -> Speech {
    let mut speech = Speech::default();
    let mut kept_until = 0;
    for &(start, end) in spoken {
        let start = start.saturating_sub(PADDING).max(kept_until);
        let end = (end + PADDING).min(samples.len());
        if start >= end {
            continue;
        }
        if start > kept_until && !speech.samples.is_empty() {
            speech.cuts.push(Cut {
                at: (speech.samples.len() / HUNDREDTH) as i64,
                removed: ((start - kept_until) / HUNDREDTH) as i64,
            });
        }
        speech.samples.extend_from_slice(&samples[start..end]);
        kept_until = end;
    }
    speech
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_pauses_are_removed_and_remembered() {
        let samples: Vec<f32> = (0..RATE * 10).map(|i| i as f32).collect();
        let speech = keep(&samples, &[(RATE, RATE * 2), (RATE * 6, RATE * 7)]);
        assert_eq!(speech.samples.len(), RATE * 3);
        assert_eq!(speech.samples[0], (RATE - PADDING) as f32);
        assert_eq!(speech.cuts, [Cut { at: 150, removed: 350 }]);
    }

    #[test]
    fn short_pauses_stay_untouched() {
        let samples = vec![0.0; RATE * 4];
        let speech = keep(&samples, &[(RATE, RATE * 2), (RATE * 2 + PADDING, RATE * 3)]);
        assert_eq!(speech.samples.len(), RATE * 2 + PADDING * 2);
        assert_eq!(speech.cuts, []);
    }

    #[test]
    fn silence_leaves_nothing() {
        assert_eq!(keep(&[0.0; 1000], &[]), Speech::default());
    }
}
