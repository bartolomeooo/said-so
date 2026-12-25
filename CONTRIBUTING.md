# Contributing

Bug reports, test results and pull requests are all welcome. Each has a short form that
tells you what to include: [open an issue](../../issues/new/choose). For a large change,
open an issue first, so we can agree on the approach before you spend time on it.

## Set up

Fork the repository, clone your fork, and follow
[Build it yourself](README.md#build-it-yourself).

## Tests

| Command | What it checks | Needs |
|---------|----------------|-------|
| `cargo test` | Resampling, the wave, pauses and paragraphs, settings, messages, updates | Nothing |
| `./scripts/smoke-test.sh target/release/said-so` | A real recording becomes the right text | The speech model, downloaded on first use |
| `./scripts/test-window-linux.sh` | Recording, transcribing and copying in the real window | Linux, and the packages from [ci.yml](.github/workflows/ci.yml) |

`tests/jfk.wav` is a public domain recording of John F. Kennedy from 1961.

## Send a change

1. Create a branch in your fork.
2. Make the change and run `./scripts/check.sh`.
3. Open a pull request to `master`. The template asks what changed and how you tested
   it. You do not need every system: say which one you used, and CI covers the rest.

CI runs the same checks on macOS, Linux and Windows, and also checks the licenses
and known security problems of dependencies. Your first pull request waits until the
maintainer starts CI. Only the maintainer merges, and each pull request becomes one
commit on `master`.

## Rules for the code

CI enforces most of these:

- No comments. Use clear names, and put explanations in the README of the folder.
- No `unwrap`, `expect` or `panic` outside tests. Return an error with a message the
  user can act on.
- `unsafe` only in `src/platform/`.
- Files stay under 500 lines.
- Never allocate, lock or do I/O in the audio callback.
- Nothing runs while nothing happens: no timers, no polling, no drawing.
- Keep one topic per pull request, and write everything in English.

By contributing you agree that your work is licensed under the MIT license.
