# Bitwarden for Alfred 6

[Download the workflow](https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow) · [Releases and checksums](https://github.com/CreamNuts/alfred-bitwarden/releases) · [한국어](README.ko.md)

Search your Bitwarden vault, copy a password and check a one-time code in one native Alfred window. The workflow uses the Alfred 6 UI Toolkit and a Rust helper called `bwui`. It is an independent project built with AI assistance.

![Alfred showing sample vault items and the selected login’s shortcuts](docs/screenshots/list-en.png)

## Get started

1. Install **Alfred 6 with Powerpack** and the [Bitwarden CLI](https://bitwarden.com/help/cli/) on macOS. With Homebrew, run `brew install bitwarden-cli`.
2. Run `bw login` in Terminal. If you use a self-hosted server, run `bw config server <URL>` first.
3. Download and double-click **Bitwarden.alfredworkflow**. Disable any other workflow using the same keyword or hotkey. The download includes Apple Silicon and Intel binaries. It is ad hoc signed and has no Apple notarization. If macOS blocks it, you can [build it locally](#build-and-test).
4. Type **bw** in Alfred or press **⌘⇧B**. Enter your master password and press **Return**. To use Touch ID next time, check **Save in Keychain for Touch ID** before unlocking.

![Compact unlock window with an optional Touch ID button](docs/screenshots/locked-en.png)

The screenshots use fictional data. The Touch ID button appears once a password has been saved. Click the button or press **⌘↩** to authenticate. Opening the window alone does not prompt you.

## Using the vault

Start typing a name, username, site or folder. The list prioritizes matching browser domains, frequently used items and favorites. Check the selected entry before pasting. Domain matches are a sorting hint.

| Shortcut | Action |
| --- | --- |
| ↑ ↓ / ⌘F | Select an item / focus search |
| ↩ / ⌥↩ | Copy the primary field and close / paste into the previous app |
| ⌘U / ⌘T | Copy a login’s username / current TOTP code |
| ⌘O | Copy the login password and open its website |
| ⌘1–6 | All, favorites, logins, cards, identities, notes |
| ⌘I / ⌘S | Reveal or hide fields / toggle the favorite in Bitwarden |
| ⌘E / ⌘G | Open the web vault / generate a password or passphrase |
| ⌘R / ⌘L | Sync / lock the CLI vault |

For a card, identity, note or SSH key, Return copies the card number, name, note text or public key. The detail view shows the other available shortcuts. Pasting may require Accessibility access. Browser matching uses macOS Automation when supported.

In **Alfred Preferences → Workflows → Bitwarden → Configure Workflow**, choose **Language · 언어** and reopen the window. **System** uses Korean if it is your primary macOS language and English otherwise. You can also select **English** or **한국어** explicitly. The same panel controls the keyword, CLI path and port, Touch ID, sync, clipboard and lock timers.

## Before using a real vault

- Use a trusted, single-user Mac. The helper starts or reuses [`bw serve`](https://bitwarden.com/help/cli/#serve) at `127.0.0.1:8087` by default. **Other local processes can read an unlocked vault through this API.** Use a dedicated port and keep the CLI’s origin protection enabled. Closing the window leaves the CLI session running. Press **⌘L** to lock it immediately. By default the workflow locks after 60 minutes of inactivity or when the screen locks.
- The workflow passes master passwords and generated values through a temporary Alfred action variable and a pipe, outside command-line arguments. Avoid debugging with real secrets. Optional Keychain storage saves the master password for the account email. The workflow asks macOS to authenticate before reading it. The Keychain entry itself has no biometric requirement. macOS may offer another authentication method. Use **Turn off Touch ID** on the lock screen to remove the saved copy.
- Sensitive actions on items marked for re-prompt use macOS authentication. This differs from entering the Bitwarden master password again. Other clients of the local CLI server are outside this check.
- Copied values are marked concealed and transient. The clipboard is cleared after 30 seconds by default if it is unchanged. Other apps can still read it. Local workflow state includes item IDs, usage timestamps and the detected domain under `~/Library/Caches/com.creamnuts.alfred.bitwarden`.
- This is an early release without an independent security audit. Try it with a test account first. Please keep real credentials, vault output and account details out of issues and screenshots.

## Build and test

With Rust and the macOS command line tools installed, run these commands from the repository root.

```sh
cargo test --locked
cargo build --locked
python3 tests/smoke.py
./scripts/install.sh
```

The installer uses the default Alfred preferences directory. If you sync preferences elsewhere, import the packaged workflow instead. To build a universal archive in `dist/`, run

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package.sh --universal
```

Regenerate the bundled layout and settings with `python3 scripts/build_ui.py` and `python3 scripts/build_plist.py`. The smoke test uses a temporary loopback server with fictional data and disables Keychain access.

[MIT license](LICENSE)
