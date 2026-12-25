use crate::audio::{self, Microphone, Recording, Sound};
use crate::config::Config;
use crate::dsp::RATE;
use crate::engine::{self, Engine, Transcript};
use crate::instance::{self, Request};
use crate::menu::{Choice, Menus};
use crate::models;
use crate::page::{Ask, Stage, Tell};
use crate::platform;
use crate::shortcut::Shortcut;
use crate::update::{Release, Update, Updater};
use crate::window::Window;
use anyhow::Result;
use std::path::PathBuf;
use std::time::Instant;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub enum Event {
    Page(String),
    Sound(u32, Sound),
    Allowed(bool),
    Transcribed(Result<Transcript>),
    Model(Model),
    Microphones(Vec<Microphone>, Option<Microphone>),
    Shortcut,
    Asked(Request),
    Chosen(Choice),
    Update(Update),
}

pub enum Model {
    Part(f32),
    Ready,
    Failed(String),
}

enum Phase {
    Setup { part: f32, problem: Option<String> },
    Idle { notice: Option<String> },
    Recording { since: Instant },
    Transcribing { seconds: f32 },
    Done { text: String },
}

type Target = EventLoopWindowTarget<Event>;
type Proxy = EventLoopProxy<Event>;

pub struct App {
    proxy: Proxy,
    path: PathBuf,
    config: Config,
    phase: Phase,
    window: Option<Window>,
    menus: Option<Menus>,
    shortcut: Option<Shortcut>,
    shortcut_problem: Option<String>,
    engine: Engine,
    recording: Option<Recording>,
    take: u32,
    asked_to_record: bool,
    microphones: (Vec<Microphone>, Option<Microphone>),
    updater: Updater,
    offer: Option<(Release, Stage)>,
    quit: bool,
}

impl App {
    pub fn new(proxy: Proxy, path: PathBuf) -> Self {
        let config = Config::load(&path);
        let engine = Engine::start(config.language.clone(), send(&proxy, Event::Transcribed));
        let updater = Updater::start(send(&proxy, Event::Update));
        Self {
            path,
            config,
            phase: Phase::Idle { notice: None },
            window: None,
            menus: None,
            shortcut: None,
            shortcut_problem: None,
            engine,
            recording: None,
            take: 0,
            asked_to_record: false,
            microphones: (Vec::new(), None),
            updater,
            offer: None,
            quit: false,
            proxy,
        }
    }

    pub fn start(&mut self, target: &Target, request: Request) {
        let _ = instance::listen(send(&self.proxy, Event::Asked));
        let animations = self.config.animations.unwrap_or(!platform::less_motion());
        self.menus = Menus::new(animations, send(&self.proxy, Event::Chosen)).ok();
        let pressed = send(&self.proxy, |()| Event::Shortcut);
        self.shortcut = Shortcut::new(move || pressed(())).ok();
        self.use_shortcut();
        let prepared = self.config.prepared_for.as_deref() == Some(VERSION);
        if !models::ready() || !prepared {
            self.download();
        }
        self.answer(target, request);
    }

    pub fn handle(&mut self, target: &Target, event: Event) {
        match event {
            Event::Page(message) => {
                if let Ok(ask) = serde_json::from_str(&message) {
                    self.serve(ask);
                }
            }
            Event::Sound(take, sound) if take == self.take => self.hear(sound),
            Event::Sound(..) => {}
            Event::Allowed(allowed) => self.begin(allowed),
            Event::Transcribed(result) => self.transcribed(result),
            Event::Model(news) => self.model(news),
            Event::Microphones(list, default) => {
                self.microphones = (list, default);
                self.tell_microphones();
            }
            Event::Shortcut => self.answer(target, Request::Toggle),
            Event::Asked(request) => self.answer(target, request),
            Event::Chosen(choice) => self.choose(target, choice),
            Event::Update(news) => self.updated(news),
        }
    }

    pub fn closed(&mut self, target: &Target) {
        if let Some(recording) = self.recording.take() {
            recording.finish();
        }
        self.window = None;
        show_in_dock(target, false);
        self.quit |= self.menus.is_none();
    }

    pub fn focused(&self) {
        let send = send(&self.proxy, |(list, default)| Event::Microphones(list, default));
        std::thread::spawn(move || send((audio::microphones(), audio::default_microphone())));
    }

    pub fn show(&mut self, target: &Target) {
        if self.window.is_none() {
            show_in_dock(target, true);
            self.window = Window::open(target, send(&self.proxy, Event::Page)).ok();
        }
        if let Some(window) = &self.window {
            window.focus();
        }
    }

    pub fn quitting(&self) -> bool {
        self.quit
    }

    fn answer(&mut self, target: &Target, request: Request) {
        if request == Request::Toggle && self.recording.is_some() {
            return self.stop();
        }
        self.show(target);
        if request == Request::Toggle {
            self.record();
        }
    }

    fn choose(&mut self, target: &Target, choice: Choice) {
        match choice {
            Choice::Toggle => self.answer(target, Request::Toggle),
            Choice::Show => self.show(target),
            Choice::Update => {
                self.show(target);
                self.update();
            }
            Choice::Animations => {
                let now = self.config.animations.unwrap_or(!platform::less_motion());
                self.config.animations = Some(!now);
                self.save();
                if let Some(menus) = &self.menus {
                    menus.set_animations(!now);
                }
                self.tell_hello();
            }
            Choice::Quit => self.quit = true,
        }
    }

    fn serve(&mut self, ask: Ask) {
        match ask {
            Ask::Ready => self.introduce(),
            Ask::Record => self.record(),
            Ask::Stop => self.stop(),
            Ask::Cancel => self.cancel(),
            Ask::Edit(text) => {
                if let Phase::Done { text: kept } = &mut self.phase {
                    *kept = text;
                }
            }
            Ask::Microphone(id) => {
                let known = &self.microphones.0;
                self.config.microphone =
                    known.iter().find(|one| Some(&one.id) == id.as_ref()).cloned();
                self.save();
            }
            Ask::Capture(true) => {
                if let Some(shortcut) = &mut self.shortcut {
                    shortcut.clear();
                }
            }
            Ask::Capture(false) => self.use_shortcut(),
            Ask::Shortcut(keys) => self.change_shortcut(keys),
            Ask::Download => self.download(),
            Ask::Update => self.update(),
            Ask::Drag => {
                if let Some(window) = &self.window {
                    window.drag();
                }
            }
        }
    }

    fn introduce(&self) {
        self.tell_hello();
        self.tell_phase(false);
        self.tell_microphones();
        self.tell_shortcut();
        self.tell_update();
        self.focused();
    }

    fn record(&mut self) {
        let updating = matches!(self.offer, Some((_, Stage::Installing)));
        let free = matches!(self.phase, Phase::Idle { .. } | Phase::Done { .. });
        if !free || updating || self.asked_to_record {
            return;
        }
        self.asked_to_record = true;
        self.engine.warm();
        platform::request_microphone(send(&self.proxy, Event::Allowed));
    }

    fn begin(&mut self, allowed: bool) {
        self.asked_to_record = false;
        if !allowed {
            self.engine.rest();
            return self.enter(Phase::Idle { notice: Some(platform::MICROPHONE_HELP.into()) });
        }
        self.take = self.take.wrapping_add(1);
        let take = self.take;
        let report = send(&self.proxy, move |sound| Event::Sound(take, sound));
        self.recording = Some(Recording::start(self.config.microphone.clone(), report));
        self.enter(Phase::Recording { since: Instant::now() });
    }

    fn stop(&mut self) {
        if let Some(recording) = self.recording.take() {
            recording.finish();
        }
    }

    fn cancel(&mut self) {
        if self.recording.take().is_some() {
            self.take = self.take.wrapping_add(1);
            self.engine.rest();
            self.enter(Phase::Idle { notice: None });
        }
    }

    fn hear(&mut self, sound: Sound) {
        match sound {
            Sound::Frame(frame) => self.tell(&Tell::Sound { frame: &frame }),
            Sound::Finished(samples) => {
                self.recording = None;
                let seconds = samples.len() as f32 / RATE as f32;
                self.engine.transcribe(samples);
                self.enter(Phase::Transcribing { seconds });
            }
            Sound::Failed(problem) => {
                self.recording = None;
                self.engine.rest();
                self.enter(Phase::Idle { notice: Some(problem) });
            }
        }
    }

    fn transcribed(&mut self, result: Result<Transcript>) {
        match result {
            Ok(Transcript { text, .. }) if text.is_empty() => {
                self.enter(Phase::Idle { notice: Some("No speech was heard.".into()) });
            }
            Ok(Transcript { text, language }) => {
                if language.is_some() && language != self.config.language {
                    self.config.language = language;
                    self.save();
                }
                self.enter(Phase::Done { text });
            }
            Err(e) => self.enter(Phase::Idle { notice: Some(e.to_string()) }),
        }
    }

    fn download(&mut self) {
        let report = send(&self.proxy, Event::Model);
        let part = if models::ready() { 1.0 } else { 0.0 };
        self.enter(Phase::Setup { part, problem: None });
        std::thread::spawn(move || {
            if let Err(e) = models::download(|part| report(Model::Part(part))) {
                return report(Model::Failed(e.to_string()));
            }
            report(Model::Part(1.0));
            let _ = engine::prepare();
            report(Model::Ready);
        });
    }

    fn model(&mut self, news: Model) {
        let Phase::Setup { part, .. } = &self.phase else { return };
        let next = match news {
            Model::Part(part) => Phase::Setup { part, problem: None },
            Model::Failed(problem) => Phase::Setup { part: *part, problem: Some(problem) },
            Model::Ready => {
                self.config.prepared_for = Some(VERSION.into());
                self.save();
                Phase::Idle { notice: Some("Ready. Press the button and speak.".into()) }
            }
        };
        self.enter(next);
    }

    fn use_shortcut(&mut self) {
        let result = self.shortcut.as_mut().map(|shortcut| shortcut.set(&self.config.shortcut));
        self.shortcut_problem = result.and_then(Result::err).map(|e| e.to_string());
        self.tell_shortcut();
    }

    fn change_shortcut(&mut self, keys: String) {
        let Some(shortcut) = &mut self.shortcut else { return };
        match shortcut.set(&keys) {
            Ok(()) => {
                self.config.shortcut = keys;
                self.shortcut_problem = None;
                self.save();
                self.tell_shortcut();
            }
            Err(e) => {
                self.use_shortcut();
                self.shortcut_problem = Some(e.to_string());
                self.tell_shortcut();
            }
        }
    }

    fn update(&mut self) {
        let free = matches!(self.phase, Phase::Idle { .. } | Phase::Setup { .. });
        if let Some((release, stage)) = &mut self.offer
            && free
            && *stage != Stage::Installing
        {
            *stage = Stage::Installing;
            self.updater.install(release.clone());
            self.tell_update();
        }
    }

    fn updated(&mut self, news: Update) {
        match news {
            Update::Available(release) => {
                if let Some(menus) = &self.menus {
                    menus.offer_update(&release.version.to_string());
                }
                self.offer = Some((release, Stage::Offered));
            }
            Update::Installed => self.quit = self.updater.restart(),
            Update::Failed => {
                if let Some((_, stage)) = &mut self.offer {
                    *stage = Stage::Failed;
                }
            }
        }
        self.tell_update();
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        if let Some(menus) = &self.menus {
            menus.set_recording(self.recording.is_some());
        }
        self.tell_phase(true);
    }

    fn save(&self) {
        let _ = self.config.save(&self.path);
    }

    fn tell(&self, message: &Tell) {
        if let Some(window) = &self.window {
            window.tell(message);
        }
    }

    fn tell_hello(&self) {
        self.tell(&Tell::Hello { platform: platform::NAME, animations: self.config.animations });
    }

    fn tell_phase(&self, fresh: bool) {
        self.tell(&match &self.phase {
            Phase::Setup { part, problem } => Tell::Setup {
                part: *part,
                megabytes: models::download_size() / 1_000_000,
                problem: problem.as_deref(),
            },
            Phase::Idle { notice } => Tell::Idle { notice: notice.as_deref() },
            Phase::Recording { since } => {
                Tell::Recording { seconds: since.elapsed().as_secs_f32(), fresh }
            }
            Phase::Transcribing { seconds } => Tell::Transcribing { seconds: *seconds, fresh },
            Phase::Done { text } => Tell::Done { text, fresh },
        });
    }

    fn tell_microphones(&self) {
        let (list, default) = &self.microphones;
        self.tell(&Tell::Microphones {
            list,
            default: default.as_ref().map(|one| one.id.as_str()),
            chosen: self.config.microphone.as_ref().map(|one| one.id.as_str()),
        });
    }

    fn tell_shortcut(&self) {
        let keys = if self.shortcut.is_some() { &self.config.shortcut } else { "" };
        self.tell(&Tell::Shortcut { keys, problem: self.shortcut_problem.as_deref() });
    }

    fn tell_update(&self) {
        if let Some((release, stage)) = &self.offer {
            self.tell(&Tell::Update { version: release.version.to_string(), stage: *stage });
        }
    }
}

fn send<T>(
    proxy: &Proxy,
    wrap: impl Fn(T) -> Event + Send + Sync + 'static,
) -> impl Fn(T) + Send + Sync + 'static {
    let proxy = proxy.clone();
    move |value| {
        let _ = proxy.send_event(wrap(value));
    }
}

#[cfg(target_os = "macos")]
fn show_in_dock(target: &Target, visible: bool) {
    use tao::platform::macos::{ActivationPolicy, EventLoopWindowTargetExtMacOS};
    let policy = if visible { ActivationPolicy::Regular } else { ActivationPolicy::Accessory };
    target.set_activation_policy_at_runtime(policy);
}

#[cfg(not(target_os = "macos"))]
fn show_in_dock(_: &Target, _: bool) {}
