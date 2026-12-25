# Security

Please report security problems privately, through
[GitHub's private reporting](https://github.com/bartolomeooo/said-so/security/advisories/new),
not in a public issue. Only the latest version gets fixes.

What matters most here:

- The app records your voice. The sound and the text must never leave the computer, and
  neither is written to the disk.
- The speech models are downloaded on first run. The app only accepts files with the
  SHA-256 checksums written in `src/models.rs`.
- The updater downloads and replaces the app. It only accepts files from this
  repository's releases, over HTTPS, whose SHA-256 checksum matches the one GitHub
  reports.
- The window shows a page built into the app. It cannot open other pages or use the
  network.
