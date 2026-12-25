use std::f32::consts::PI;

pub const RATE: u32 = 16_000;
pub const BANDS: usize = 10;
const BARS_PER_SECOND: f32 = 18.0;
const SPECTRUM: usize = 512;
const LOWEST: f32 = 130.0;
const HIGHEST: f32 = 6500.0;
const PHASES: usize = 256;
const CROSSINGS: f64 = 16.0;

pub struct Resampler {
    step: f64,
    taps: usize,
    kernel: Vec<f32>,
    history: Vec<f32>,
    position: f64,
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        let step = f64::from(rate) / f64::from(RATE);
        let cutoff = 0.94 / step.max(1.0);
        let half = (CROSSINGS / cutoff).ceil() as usize;
        let taps = half * 2;
        let mut kernel = Vec::with_capacity(taps * PHASES);
        for phase in 0..PHASES {
            let offset = phase as f64 / PHASES as f64 + half as f64 - 1.0;
            let row: Vec<f64> =
                (0..taps).map(|tap| weight(tap as f64 - offset, cutoff, half as f64)).collect();
            let sum: f64 = row.iter().sum();
            kernel.extend(row.iter().map(|value| (value / sum) as f32));
        }
        Self { step, taps, kernel, history: vec![0.0; half - 1], position: 0.0 }
    }

    pub fn push(&mut self, input: &[f32], output: &mut Vec<f32>) {
        self.history.extend_from_slice(input);
        loop {
            let start = self.position as usize;
            let Some(window) = self.history.get(start..start + self.taps) else { break };
            let phase = ((self.position - start as f64) * PHASES as f64) as usize;
            let row = &self.kernel[phase * self.taps..][..self.taps];
            output.push(window.iter().zip(row).map(|(sample, weight)| sample * weight).sum());
            self.position += self.step;
        }
        let used = (self.position as usize).min(self.history.len());
        self.history.drain(..used);
        self.position -= used as f64;
    }
}

fn weight(distance: f64, cutoff: f64, half: f64) -> f64 {
    use std::f64::consts::PI;
    if distance.abs() >= half {
        return 0.0;
    }
    let x = distance * cutoff * PI;
    let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
    let window = 0.5 + 0.5 * (PI * distance / half).cos();
    sinc * window
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Frame {
    pub bars: Vec<[f32; 2]>,
    pub bands: [f32; BANDS],
}

pub struct Meter {
    recent: Vec<f32>,
    window: Vec<f32>,
    low: f32,
    high: f32,
    filled: f32,
    bars: Vec<[f32; 2]>,
}

impl Meter {
    pub fn new() -> Self {
        let window = (0..SPECTRUM)
            .map(|i| {
                let x = 2.0 * PI * i as f32 / SPECTRUM as f32;
                (0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos()) / SPECTRUM as f32
            })
            .collect();
        let recent = vec![0.0; SPECTRUM];
        Self { recent, window, low: 0.0, high: 0.0, filled: 0.0, bars: Vec::new() }
    }

    pub fn push(&mut self, samples: &[f32]) {
        let per_bar = RATE as f32 / BARS_PER_SECOND;
        for &sample in samples {
            self.low = self.low.min(sample);
            self.high = self.high.max(sample);
            self.filled += 1.0;
            if self.filled >= per_bar {
                self.bars.push([self.low, self.high]);
                self.filled -= per_bar;
                (self.low, self.high) = (0.0, 0.0);
            }
        }
        self.recent.extend_from_slice(samples);
        self.recent.drain(..self.recent.len() - SPECTRUM);
    }

    pub fn frame(&mut self) -> Frame {
        Frame { bars: std::mem::take(&mut self.bars), bands: self.bands() }
    }

    fn bands(&self) -> [f32; BANDS] {
        let mut real: Vec<f32> =
            self.recent.iter().zip(&self.window).map(|(sample, weight)| sample * weight).collect();
        let mut imaginary = vec![0.0; SPECTRUM];
        transform(&mut real, &mut imaginary);
        let width = RATE as f32 / SPECTRUM as f32;
        let edge = |band: usize| LOWEST * (HIGHEST / LOWEST).powf(band as f32 / BANDS as f32);
        std::array::from_fn(|band| {
            let from = (edge(band) / width) as usize;
            let to = (edge(band + 1) / width).ceil() as usize;
            let loudest = (from..=to).map(|i| real[i].hypot(imaginary[i])).fold(1e-6, f32::max);
            20.0 * loudest.log10()
        })
    }
}

fn transform(real: &mut [f32], imaginary: &mut [f32]) {
    let size = real.len();
    let bits = size.trailing_zeros();
    for i in 0..size {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            real.swap(i, j);
            imaginary.swap(i, j);
        }
    }
    let mut half = 1;
    while half < size {
        for k in 0..half {
            let (sin, cos) = (-PI * k as f32 / half as f32).sin_cos();
            for a in (k..size).step_by(half * 2) {
                let b = a + half;
                let re = real[b] * cos - imaginary[b] * sin;
                let im = real[b] * sin + imaginary[b] * cos;
                (real[b], imaginary[b]) = (real[a] - re, imaginary[a] - im);
                real[a] += re;
                imaginary[a] += im;
            }
        }
        half *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frequency: f32, rate: u32, seconds: f32) -> Vec<f32> {
        (0..(rate as f32 * seconds) as usize)
            .map(|i| (2.0 * PI * frequency * i as f32 / rate as f32).sin() * 0.5)
            .collect()
    }

    fn resample(input: &[f32], rate: u32) -> Vec<f32> {
        let mut resampler = Resampler::new(rate);
        let mut output = Vec::new();
        for block in input.chunks(441) {
            resampler.push(block, &mut output);
        }
        output
    }

    fn loudness(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn speech_frequencies_survive_every_rate() {
        for rate in [8_000, 16_000, 22_050, 44_100, 48_000, 96_000] {
            let output = resample(&tone(1000.0, rate, 1.0), rate);
            assert!((15_900..=16_000).contains(&output.len()), "{rate}: {}", output.len());
            let expected = tone(1000.0, RATE, 1.0);
            let middle = 2000..14_000;
            let error: Vec<f32> = middle.clone().map(|i| output[i] - expected[i]).collect();
            assert!(loudness(&error) < 0.004, "{rate}: {}", loudness(&error));
        }
    }

    #[test]
    fn sounds_above_the_limit_do_not_fold_back() {
        let output = resample(&tone(11_000.0, 48_000, 1.0), 48_000);
        assert!(loudness(&output[1000..15_000]) < 0.001);
    }

    #[test]
    fn bars_keep_the_peaks_and_the_pace() {
        let mut meter = Meter::new();
        for block in tone(200.0, RATE, 2.02).chunks(640) {
            meter.push(block);
        }
        let frame = meter.frame();
        assert_eq!(frame.bars.len(), 36);
        assert!(frame.bars.iter().all(|[low, high]| *low < -0.49 && *high > 0.49));
        assert!(meter.frame().bars.is_empty());
    }

    #[test]
    fn low_and_high_sounds_land_in_different_bands() {
        let loudest = |frequency: f32| {
            let mut meter = Meter::new();
            meter.push(&tone(frequency, RATE, 0.1));
            let bands = meter.frame().bands;
            (0..BANDS).max_by(|a, b| bands[*a].total_cmp(&bands[*b])).unwrap()
        };
        assert_eq!(loudest(160.0), 0);
        assert_eq!(loudest(1000.0), 5);
        assert_eq!(loudest(5500.0), 9);
    }
}
