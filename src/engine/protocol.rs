use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

const LONGEST: usize = 16_000 * 60 * 60 * 6;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Text(Transcript),
    Failed(String),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Transcript {
    pub text: String,
    pub language: Option<String>,
}

impl Reply {
    pub fn text(text: String, language: Option<String>) -> Self {
        Self::Text(Transcript { text, language })
    }
}

pub fn write_audio(out: &mut impl Write, samples: &[i16]) -> Result<()> {
    out.write_all(&u32::try_from(samples.len())?.to_le_bytes())?;
    let mut block = Vec::with_capacity(1 << 16);
    for part in samples.chunks(1 << 15) {
        block.clear();
        block.extend(part.iter().flat_map(|sample| sample.to_le_bytes()));
        out.write_all(&block)?;
    }
    out.flush()?;
    Ok(())
}

pub fn read_audio(input: &mut impl Read) -> Result<Option<Vec<f32>>> {
    let mut length = [0; 4];
    match input.read_exact(&mut length) {
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        result => result?,
    }
    let length = u32::from_le_bytes(length) as usize;
    ensure!(length <= LONGEST, "the recording is too long");
    let mut samples = Vec::with_capacity(length);
    let mut block = vec![0; 1 << 16];
    while samples.len() < length {
        let size = block.len().min((length - samples.len()) * 2);
        input.read_exact(&mut block[..size])?;
        let values =
            block[..size].as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes([b[0], b[1]]));
        samples.extend(values.map(|value| f32::from(value) / 32768.0));
    }
    Ok(Some(samples))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_survives_the_trip() {
        let samples: Vec<i16> = (0..100_000).map(|i| (i * 7 % 65_536 - 32_768) as i16).collect();
        let mut pipe = Vec::new();
        write_audio(&mut pipe, &samples).unwrap();
        write_audio(&mut pipe, &[]).unwrap();
        let mut input = pipe.as_slice();
        let read = read_audio(&mut input).unwrap().unwrap();
        let back: Vec<i16> = read.iter().map(|value| (value * 32768.0) as i16).collect();
        assert_eq!(back, samples);
        assert_eq!(read_audio(&mut input).unwrap(), Some(vec![]));
        assert_eq!(read_audio(&mut input).unwrap(), None);
    }

    #[test]
    fn a_cut_off_recording_is_an_error() {
        let mut pipe = Vec::new();
        write_audio(&mut pipe, &[1, 2, 3]).unwrap();
        pipe.pop();
        assert!(read_audio(&mut pipe.as_slice()).is_err());
    }
}
