# Releasing

Only the maintainer can release. One command does it:

```sh
./scripts/release.sh patch
```

Use `minor` for new features and `major` for changes that break people's setup. The
script raises the version in `Cargo.toml` and opens a pull request. When it is merged,
`.github/workflows/release.yml`:

1. sees that the version has no release yet,
2. runs all of CI again,
3. builds macOS (Apple and Intel in one app), Windows and Linux, and transcribes a test
   recording with each of them,
4. publishes the files with checksums, proof of where they were built, and notes made
   from the titles of merged pull requests.

People who already have the app see the new version within a day. The install commands
in the README always fetch the latest one.

## Without GitHub Actions

When Actions cannot run, publish from a Mac instead. Run `./scripts/check.sh`, then
`release.sh`, and merge its pull request. GitHub asks you to confirm that you merge
without CI. Then:

```sh
git switch master && git pull
./scripts/publish.sh macos linux
```

It runs all checks, builds the systems you name, transcribes a test recording and
publishes the files with their checksums. Linux is built in
[Docker](https://www.docker.com) from `scripts/linux.Dockerfile`. Windows can only be
built on Windows, so leave it out: `install.ps1` tells people that it is not ready, and
the app there does not offer the update.

Files published this way have no proof of where they were built. The next version made by
Actions has it again.

## Checking a file

For a version made by Actions:

```sh
gh attestation verify said-so-macos-universal.zip --repo bartolomeooo/said-so
```

## Signatures

The macOS app is signed without an Apple developer account. Because of that, macOS
asks for the microphone again after each update. An Apple Developer ID would fix this
and the warning for files downloaded with a browser. A Windows certificate would do the
same for SmartScreen.

## Changing a model

The addresses, sizes and checksums are in `src/models.rs`. Always point to a fixed
revision, never to `main`. People download a changed model once, after the update. The
old file stays on their disk, so mention it in the notes.
