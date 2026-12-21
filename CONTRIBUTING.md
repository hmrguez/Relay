# Contributing to Relay

For a bug, [open an issue](https://github.com/hmrguez/Relay/issues/new/choose) with the smallest project and steps that reproduce it. For a feature, describe the task you want to complete and where the current workflow gets in the way.

Issues, pull requests, and attachments are public. Use sample data and remove credentials, connection strings, private paths, and agent transcripts. Keep sensitive vulnerability details out of public reports.

## Build locally

Use macOS with Git, Xcode and its Metal toolchain, a recent stable Rust toolchain with rustfmt and Clippy, and Node.js 20+ with npm. Run these checks from the [Relay checkout](README.md#build-and-run).

```sh
xcode-select -p
xcrun --find metal
rustc --version
cargo --version
node --version
npm --version
```

If Metal is missing, select the full Xcode installation and install the Metal toolchain from Xcode's components. If you use rustup, `rustup component add rustfmt clippy` installs the development tools.

| Command | Result |
| --- | --- |
| `make build` | Build and verify a debug app in `dist/Relay.app` |
| `make run` | Build and open the app |
| `make build PROFILE=release` | Replace the local app bundle with an optimized build |

The Makefile installs the locked npm dependencies, creates the icon, bundles TypeScript and its language server, and signs the app ad hoc. Node.js and agent CLIs remain external. Relay embeds the regular, italic, bold, and bold italic faces from [JetBrains Mono 2.304](https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304) in the executable. The app includes the [SIL Open Font License](assets/fonts/jetbrains-mono/OFL.txt) in its Resources folder.

To test a change without touching your own project, launch Relay with a disposable checkout. Editing autosaves files, and Git actions run against that checkout.

```sh
dist/Relay.app/Contents/MacOS/Relay "/path/to/test-project"
```

## Check a change

Run `make check` for the Rust file length check, formatting, and default test suite. The suite uses disposable Git repositories and exercises the macOS window reopen delegate. It also starts the bundled TypeScript language server.

```sh
make check
cargo clippy --locked --all-targets
```

For a strict lint pass, add `-- -D warnings` to the Clippy command. Use `make check-lines` for a quick check of the 250-line limit per Rust file, including comments and tests.

### Optional integration tests

Run the checks relevant to the feature you changed. Each language test needs the corresponding [local server](docs/workspace.md#set-up-code-navigation).

| Command | What it exercises |
| --- | --- |
| `cargo test --locked browse_rust -- --ignored` | Rust navigation with rust-analyzer |
| `cargo test --locked browse_python -- --ignored` | Python navigation with Pyright |
| `cargo test --locked browse_java -- --ignored` | Java navigation with Eclipse JDT LS |
| `sh tests/postgres.sh` | Temporary PostgreSQL cluster on a private Unix socket. Requires `initdb`, `pg_ctl`, and `psql` |
| `python3 tests/s3.py` | AWS CLI v2 upload, list, and download against a loopback server with test credentials |

## Apple Silicon builds and releases

The [macOS workflow](.github/workflows/macos.yml) runs on every branch and tag push. It checks formatting, file lengths, types and Clippy warnings, runs tests, and audits both lockfiles for high and critical vulnerabilities. Each successful build uploads `Relay-<version>-macos-arm64.zip` to the Actions run. This intermediate build is signed ad hoc. For installation, use the signed and notarized ZIP on [GitHub Releases](https://github.com/hmrguez/Relay/releases).

**Only pushes to main in hmrguez/Relay publish releases.** Set up the [release secret](docs/releases.md) first. To release, bump `[package].version` in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, and commit both files. Use `make version` to see the version that will ship. The build sets the app's numeric version before signing.

The first successful push publishes the first release. After that, the workflow publishes only if the version exceeds every published SemVer tag, including prereleases. It accepts tags with or without a leading `v` and ignores drafts. For example, `1.2.0-rc.1` publishes as a prerelease, and `1.2.0` can follow it. GitHub creates the `v<version>` tag on the pushed commit. If that tag already points elsewhere, publishing fails.

Run `node --test .github/scripts/release.test.cjs` after `npm ci --ignore-scripts` to test the version checks locally.

## Prepare a pull request

1. Work on a branch in your fork. Use the [source guide](ARCHITECTURE.md) to locate the view, state, and tests for the feature.
2. Keep each feature in a separate commit. Include a regression test when fixing a bug and update the relevant [user guide](README.md#documentation) when behavior changes.
3. For interface changes, check keyboard navigation and narrow layouts. Include a screenshot using sample data. Keep existing confirmations and read-only defaults intact.
4. Explain what changed, how to try it, and which checks you ran. Mention anything you couldn't verify.
