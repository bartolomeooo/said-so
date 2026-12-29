<img src="assets/logo.svg" width="112" alt="Said So logo: layers of plywood that start as a wave and end as straight lines">

# Said So

[![Release](https://img.shields.io/github/v/release/bartolomeooo/said-so)](https://github.com/bartolomeooo/said-so/releases/latest)

Speak, and get the text. Said So records your voice, turns it into text on your own
computer, and gives you one button to copy it. Nothing you say is sent anywhere. It is
free and open source.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/demo-dark.gif">
  <img src="docs/demo-light.gif" width="640" alt="Said So recording a voice as a wave, then turning it into text to copy">
</picture>

## How it works

```
microphone ─► Silero VAD ─► Whisper large-v3-turbo ─► text ─► Copy all
              (is anyone     (what was said,
               speaking?)     in about 100 languages)
```

1. Press the button or the shortcut, and speak. The wave is your real voice.
2. Press it again. The whole text appears at once.
3. Fix a word if you need to, then press **Copy all**.

You do not choose the language: Said So recognizes it. A longer pause after a sentence
starts a new paragraph, and silence gives no made-up text.

| System | Speech runs on | State |
|--------|----------------|-------|
| macOS 13+, Apple silicon | Graphics chip (Metal) | Tested |
| macOS 13+, Intel | Processor | Needs testers |
| Windows 10 and 11 | Graphics card (Vulkan), or the processor without one | No ready-made version yet |
| Linux | Graphics card (Vulkan), or the processor without one | Tried in a container, needs testers |

On Windows and Linux you need a 64-bit Intel or AMD processor from about 2013 or newer
(with AVX2).

## Install

**macOS and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/bartolomeooo/said-so/master/install.sh | sh
```

**Windows**: there is no ready-made version yet, but you can
[build it yourself](#build-it-yourself).

On first run the app downloads the speech model (574 MB) and checks it. After that it
works without the internet.

The app looks for a new version once a day and offers it at the top of the window. One
click installs it. Checking contacts GitHub and sends nothing about you or your voice.

You can also download the files from [Releases](../../releases/latest). The app has no
paid Apple or Microsoft signature yet, so your system warns about a file downloaded with
a browser. The command above checks the file's checksum instead.

## The shortcut

The shortcut starts and stops recording from any app: **⌥ Space** on macOS,
**Ctrl + Alt + Space** on Windows and Linux. Click it in the window to change it.

On Linux with Wayland, apps cannot listen for shortcuts by themselves. Add one in your
system's keyboard settings that runs `~/.local/bin/said-so --toggle`.

## Staying light

Measured on a MacBook with an Apple M1:

| When | Processor | Memory |
|------|-----------|--------|
| In the menu bar, window closed | 0% | about 40 MB |
| Window open, nothing happening | 0% | about 100 MB |
| Recording | about a fifth of one core | plus 650 MB for the speech model |

The speech model runs in a separate process. It loads while you speak and leaves two
minutes after your last recording, so its memory goes back to the system. A short note
takes about 2 seconds to turn into text, a one-minute recording about 5.

Without a graphics card the processor does all the work, and that is much slower: the
same computer needs 10 to 20 seconds for a short note.

## Build it yourself

1. Install [Rust](https://rustup.rs) and [CMake](https://cmake.org/download/). Rust
   picks the right version for this project on its own.
2. Add what your system needs:

   - **macOS**: run `xcode-select --install`.
   - **Linux**: see the list of packages in
     [setup-linux.sh](scripts/setup-linux.sh), and the
     [Vulkan SDK](https://vulkan.lunarg.com/sdk/home).
   - **Windows**: the
     [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
     [LLVM](https://releases.llvm.org) and the Vulkan SDK.

3. In the project folder:

   ```sh
   cargo run --release
   ```

   On macOS, build the app bundle instead, so that macOS asks for the microphone in the
   app's own name:

   ```sh
   ./scripts/bundle-macos.sh
   open "dist/Said So.app"
   ```

4. Check that everything passes with `./scripts/check.sh`.

`said-so --transcribe recording.wav` prints the text of a WAV file, and
`said-so --help` lists the other options.

## Remove it

| System | Delete the app | Delete the model and settings |
|--------|----------------|-------------------------------|
| macOS | `/Applications/Said So.app` | `~/Library/Application Support/said-so` |
| Linux | `~/.local/bin/said-so` | `~/.local/share/said-so` and `~/.config/said-so` |
| Windows | `%LOCALAPPDATA%\Programs\Said So` | `%LOCALAPPDATA%\said-so` and `%APPDATA%\said-so` |

## Contribute

Reports from Windows, Linux and Intel Macs are the most useful help right now. To change
the code, start here:

- [CONTRIBUTING.md](CONTRIBUTING.md): how to test and send a change
- [src/README.md](src/README.md): how the code is organized
- [ui/README.md](ui/README.md): how the window works and looks
- [docs/releasing.md](docs/releasing.md): how a new version reaches people

## License

[MIT](LICENSE). The models and libraries it uses are listed in
[THIRD-PARTY.md](THIRD-PARTY.md).
