# Code

| Path | Contents |
|------|----------|
| `main.rs` | Command line options and the event loop |
| `app.rs` | The state of the app: setup, idle, recording, transcribing, done |
| `page.rs` | Every message between the app and the window, and the page itself |
| `window.rs` | The window, a system web view that shows [`ui/`](../ui/README.md) |
| `menu.rs`, `shortcut.rs`, `picture.rs` | The menu bar icon and menus, the global shortcut, built-in images |
| `audio.rs` | Recording with [cpal](https://github.com/RustAudio/cpal) |
| `dsp.rs` | Resampling, and the numbers the wave is drawn from |
| `engine/` | Speech to text in a separate process |
| `models.rs` | Downloading and checking the models |
| `instance.rs` | One running app, and `--toggle` |
| `update/` | Finding, checking and installing new versions |
| `platform/` | Differences between systems |
| `cli.rs` | `--transcribe` and the other options |

## How a recording flows

```
audio callback ─► ring buffer ─► recording thread ─► 16 kHz samples ─► engine process ─► text
                                        └─► 25 times a second: bars and bands for the wave
```

On Linux the recording asks for a delivery every 40 ms. By default PulseAudio sends two
seconds at once, which is too late for the wave and more than the ring buffer held.

Everything reaches `App::handle` as an `Event`, on the main thread. Other threads only
send events, so the state has one owner. Sounds carry the number of their recording, and
those from a cancelled one are ignored.

## The engine process

`engine/mod.rs` starts the same program again with `--engine` and talks to it through its
input and output: samples in, one line of JSON out. This has three reasons:

- When the process ends, all of its memory goes back to the system. It ends two minutes
  after the last recording.
- If a graphics driver crashes, the app survives and tries again on the processor.
- It starts when recording starts, so the model is loaded before you stop speaking.

The process leaves the moment its input closes, without cleaning up: the graphics library
stops with an error when it is cleaned up in the middle of its work.

Inside, `speech.rs` finds speech with Silero VAD and cuts out long pauses. When there is
no speech, the large model does not run at all. `text.rs` puts the text together, and
turns a pause of about two seconds after a finished sentence into a new paragraph.

`worker.rs` runs Whisper. Recognizing the language first would double the time of a short
recording, so it starts with the language of the last one. Then it asks the model for the
language, which is almost free at that point, and repeats the work only if the guess was
wrong. Recordings longer than one window (30 seconds) always recognize it first.

Shortening the 30-second window for short recordings is a known trick, but do not use it
here: on 40 real clips it raised the share of wrong words from 2% to 16% in English and
from 6% to 62% in Polish.

## Staying light

- The event loop sleeps until something happens.
- Closing the window removes the whole web view. Only the menu bar icon stays.
- The page draws only while something moves.
- Recordings are kept as 16-bit samples, about 2 MB a minute, and never saved.
- The model is a 5-bit version of large-v3-turbo.

- The first run of a new version takes about ten seconds longer, because the graphics
  card prepares the model again. The app does this right after an update, once, so
  nobody waits for it after speaking.

The programs for graphics cards on Windows and Linux are compiled with the Vulkan SDK from
`scripts/setup-vulkan.sh`. Its version must be about as old as the whisper.cpp inside
`whisper-rs`: a much newer one rejects some of them, and the build stops with "undefined
symbol". Raise both together.

`GGML_NATIVE=OFF` in `.cargo/config.toml` makes the program run on other computers than
the one that built it. Keep it.

## Saved state

`config.json` in the user's config folder, under `said-so`: the microphone, the shortcut,
the last language, whether to animate and which version the model was prepared for. A file that cannot be read is kept as
`config.json.broken`, and the app starts with defaults.
