# Third-party work

Said So is released under the [MIT license](LICENSE). It builds on:

- [Whisper](https://github.com/openai/whisper) large-v3-turbo by OpenAI, MIT license. The app downloads a
  [quantized copy](https://huggingface.co/ggerganov/whisper.cpp) on first run.
- [Silero VAD](https://github.com/snakers4/silero-vad) v6.2 by the Silero team, MIT license. The app downloads a
  [converted copy](https://huggingface.co/ggml-org/whisper-vad) on first run.
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) by Georgi Gerganov and contributors, MIT license.
- The Rust crates listed in [Cargo.toml](Cargo.toml), under MIT, Apache-2.0 and other permissive licenses that
  [deny.toml](deny.toml) allows.
- The Windows download includes the [Vulkan loader](https://github.com/KhronosGroup/Vulkan-Loader), Apache-2.0
  license.
