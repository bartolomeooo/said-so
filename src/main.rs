#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod cli;
mod config;
mod dsp;
mod engine;
mod instance;
mod menu;
mod models;
mod page;
mod picture;
mod platform;
mod shortcut;
mod system;
mod update;
mod window;

use anyhow::{Result, bail};
use app::App;
use config::Config;
use instance::Request;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [engine::WORKER, ref options @ ..] => return engine::worker::run(options),
        [] => return open(Request::Show),
        ["--toggle"] => return open(Request::Toggle),
        [update::AFTER_UPDATE] => {
            instance::wait_for_exit();
            return open(Request::Show);
        }
        _ => {}
    }
    platform::use_console();
    match args[..] {
        ["--transcribe", file] => cli::transcribe(file)?,
        ["--list-microphones"] => cli::list_microphones(),
        ["--version"] => println!("Said So {}", env!("CARGO_PKG_VERSION")),
        ["--help" | "-h"] => println!("{}", cli::HELP),
        _ => bail!("unknown option {}\n\n{}", args.join(" "), cli::HELP),
    }
    Ok(())
}

fn open(request: Request) -> Result<()> {
    if instance::send(request) {
        return Ok(());
    }
    let events = EventLoopBuilder::with_user_event().build();
    let mut app = Some(App::new(events.create_proxy(), Config::path()?));
    events.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        let Some(current) = &mut app else { return };
        match event {
            Event::NewEvents(StartCause::Init) => current.start(target, request),
            Event::UserEvent(event) => current.handle(target, event),
            Event::Reopen { .. } => current.show(target),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => current.closed(target),
            Event::WindowEvent { event: WindowEvent::Focused(true), .. } => current.focused(),
            _ => {}
        }
        if current.quitting() {
            app = None;
            *flow = ControlFlow::Exit;
        }
    })
}
