use super::protocol::{Reply, read_audio};
use super::speech::{Detector, Speech};
use super::text::{Piece, join};
use super::{LANGUAGE, PREPARE, WITHOUT_GPU};
use crate::{models, platform};
use anyhow::{Context, Result, anyhow};
use std::io::{Write, stdin, stdout};
use std::sync::mpsc::{Receiver, channel};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    get_lang_id, get_lang_max_id, get_lang_str,
};

const ONE_WINDOW: usize = 16_000 * 29;
const OLD_PROCESSOR: &str = "Said So needs a processor with AVX2, from about 2013 or newer.";
const HELPERS_FOR_GRAPHICS: usize = 4;

pub fn run(options: &[&str]) -> Result<()> {
    let language = options.iter().position(|option| *option == LANGUAGE);
    let language = language.and_then(|at| options.get(at + 1)).copied();
    let recordings = listen();
    whisper_rs::install_logging_hooks();
    let prepare = options.contains(&PREPARE);
    let capable = processor_is_new_enough();
    let graphics = capable && !options.contains(&WITHOUT_GPU) && platform::has_graphics();
    if prepare && !graphics {
        return Ok(());
    }
    let mut transcriber =
        if capable { Transcriber::load(graphics, language) } else { Err(anyhow!(OLD_PROCESSOR)) };
    if prepare {
        let silence = Speech { samples: vec![0.0; 16_000], cuts: Vec::new() };
        return transcriber?.decode(&silence, Some(0));
    }
    for samples in recordings {
        let text = match &mut transcriber {
            Ok(transcriber) => transcriber.transcribe(&samples),
            Err(e) => Err(anyhow!("{e:#}")),
        };
        let mut output = stdout().lock();
        serde_json::to_writer(&mut output, &text.unwrap_or_else(|e| Reply::Failed(e.to_string())))?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}

#[cfg(target_arch = "x86_64")]
fn processor_is_new_enough() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx2") && has!("fma") && has!("f16c") && has!("bmi2")
}

#[cfg(not(target_arch = "x86_64"))]
fn processor_is_new_enough() -> bool {
    true
}

fn listen() -> Receiver<Vec<f32>> {
    let (sender, recordings) = channel();
    std::thread::spawn(move || {
        let mut input = stdin().lock();
        while let Ok(Some(samples)) = read_audio(&mut input) {
            let _ = sender.send(samples);
        }
        platform::leave_at_once();
    });
    recordings
}

struct Transcriber {
    detector: Detector,
    context: WhisperContext,
    state: WhisperState,
    language: Option<i32>,
    threads: usize,
}

impl Transcriber {
    fn load(gpu: bool, language: Option<&str>) -> Result<Self> {
        let detector = Detector::load()?;
        let mut params = WhisperContextParameters::default();
        params.use_gpu(gpu).flash_attn(true);
        let context = WhisperContext::new_with_params(models::SPEECH.path()?, params)
            .context("The speech model could not be loaded.")?;
        let state =
            context.create_state().context("There is not enough memory for the speech model.")?;
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let most = if gpu { HELPERS_FOR_GRAPHICS } else { cores };
        let threads = cores.div_ceil(2).clamp(1, most);
        Ok(Self { detector, context, state, language: language.and_then(get_lang_id), threads })
    }

    fn transcribe(&mut self, samples: &[f32]) -> Result<Reply> {
        let speech = self.detector.find(samples)?;
        if speech.samples.is_empty() {
            return Ok(Reply::text(String::new(), None));
        }
        let guess = self.language.filter(|_| speech.samples.len() <= ONE_WINDOW);
        self.decode(&speech, guess)?;
        let spoken = match guess {
            None => self.state.full_lang_id_from_state(),
            Some(guess) => {
                let pieces = self.pieces()?;
                let spoken = self.spoken_language()?;
                if spoken == guess {
                    return Ok(self.reply(&pieces, &speech));
                }
                self.decode(&speech, Some(spoken))?;
                spoken
            }
        };
        self.language = Some(spoken);
        let pieces = self.pieces()?;
        Ok(self.reply(&pieces, &speech))
    }

    fn decode(&mut self, speech: &Speech, language: Option<i32>) -> Result<()> {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(i32::try_from(self.threads)?);
        params.set_language(language.and_then(get_lang_str));
        params.set_suppress_nst(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_special(false);
        params.set_print_timestamps(false);
        self.state.full(params, &speech.samples).context("The recording could not be transcribed.")
    }

    fn spoken_language(&mut self) -> Result<i32> {
        self.state.decode(&[self.context.token_sot()], 0, self.threads)?;
        let scores = self.state.get_logits()?;
        let score = |id: &i32| {
            let token = usize::try_from(self.context.token_lang(*id)).ok();
            token.and_then(|token| scores.get(token)).copied().unwrap_or(f32::MIN)
        };
        (0..=get_lang_max_id())
            .max_by(|a, b| score(a).total_cmp(&score(b)))
            .context("The language could not be recognized.")
    }

    fn pieces(&self) -> Result<Vec<Piece>> {
        self.state
            .as_iter()
            .map(|segment| {
                Ok(Piece {
                    start: segment.start_timestamp(),
                    end: segment.end_timestamp(),
                    text: segment.to_str_lossy()?.into_owned(),
                })
            })
            .collect()
    }

    fn reply(&self, pieces: &[Piece], speech: &Speech) -> Reply {
        let language = self.language.and_then(get_lang_str).map(str::to_owned);
        Reply::text(join(pieces, &speech.cuts), language)
    }
}
