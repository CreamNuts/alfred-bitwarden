# Working on Bitwarden for Alfred

Use fictional accounts and generated test data. For security concerns, follow [SECURITY.md](SECURITY.md). Keep real vault data, Alfred preferences and compiled binaries out of commits.

## Build locally

Install Rust with Cargo, Python 3 and the macOS command line tools. The installed workflow needs Alfred 6 with Powerpack and a signed-in Bitwarden CLI. The automated tests use a local fixture server and work without a Bitwarden account.

```sh
git clone https://github.com/CreamNuts/alfred-bitwarden.git
cd alfred-bitwarden
cargo build --locked
cargo test --locked
python3 tests/smoke.py
```

To install in Alfred's default preferences directory, run `./scripts/install.sh`. It updates the local workflow in place and preserves user preferences. If you use a custom preferences directory, build an archive with `./scripts/package.sh` and open `dist/Bitwarden.alfredworkflow` instead. Keep a single installed copy for the bundle ID.

## Where to make changes

| Component | Source |
| --- | --- |
| Alfred layout, shortcuts and events | [scripts/build_ui.py](scripts/build_ui.py) |
| Workflow configuration and triggers | [scripts/build_plist.py](scripts/build_plist.py) |
| Language detection and shared labels | [src/i18n.rs](src/i18n.rs), [src/labels.json](src/labels.json) |
| View updates, item rendering and actions | [src/ui.rs](src/ui.rs), [src/model.rs](src/model.rs), [src/main.rs](src/main.rs) |
| CLI requests, macOS integration and local state | [src/api.rs](src/api.rs), [src/mac.rs](src/mac.rs), [src/system.rs](src/system.rs), [src/state.rs](src/state.rs) |

After changing labels, layout or settings, regenerate the bundled files. Commit the generators and their outputs together.

```sh
python3 scripts/build_ui.py
python3 scripts/build_plist.py
python3 tests/validate_workflow.py
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

For interface changes, check English and Korean in Alfred using sample data. Verify the initial unlock, retry after an error, lock with ⌘L and keyboard focus after a tab change. Never include a real vault in screenshots.

## Universal package

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package.sh --universal
(cd dist && shasum -a 256 -c Bitwarden.alfredworkflow.sha256)
python3 tests/validate_workflow.py dist/Bitwarden.alfredworkflow
```

The archive check verifies the exact file list, generated files, executable bits, both macOS architectures and the ad hoc signature. It runs the bilingual smoke test against the extracted package. A universal build on an Apple Silicon runner only executes the native slice.
