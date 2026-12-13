<p align="center">
  <img src="workflow/icon.png" width="80" height="80" alt="">
</p>

<h1 align="center">Bitwarden for Alfred 6</h1>

<p align="center">Search your vault, copy a password or check a one-time code without leaving Alfred.</p>

<p align="center">
  <a href="https://github.com/CreamNuts/alfred-bitwarden/releases/latest"><img src="https://img.shields.io/github/v/release/CreamNuts/alfred-bitwarden?label=release&amp;color=1769d1" alt="Release"></a>
  <a href="https://github.com/CreamNuts/alfred-bitwarden/actions/workflows/ci.yml"><img src="https://github.com/CreamNuts/alfred-bitwarden/actions/workflows/ci.yml/badge.svg?branch=main" alt="macOS CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-566273" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow"><strong>Download Bitwarden.alfredworkflow</strong></a> · <strong>English</strong> · <a href="README.ko.md" lang="ko">한국어</a>
</p>

<p align="center">
  <img src="docs/screenshots/list-en.png" width="804" alt="Vault with sample accounts and shortcuts for the selected login">
</p>

<p align="center"><sub>Apple Silicon and Intel · Requires Alfred 6 with Powerpack and the Bitwarden CLI</sub></p>

## Quick start

1. Install the [Bitwarden CLI](https://bitwarden.com/help/cli/) with `brew install bitwarden-cli`. If you self-host, set your server with `bw config server <URL>` before signing in.
2. Run `bw login` in Terminal. The CLI has its own session even if you already use the desktop app.
3. Import [Bitwarden.alfredworkflow](https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow) by double-clicking it. Disable any conflicting `bw` keyword or hotkey.
4. Type `bw` in Alfred or press <kbd>⌘⇧B</kbd>. Enter your master password, press <kbd>↩</kbd> and start typing an item name.

> [!IMPORTANT]
> Use a trusted Mac. Other local processes can read the unlocked CLI vault. Closing the window keeps the session open. Press **⌘L** to lock it. [Read the security notes](#before-using-a-real-vault).

### Unlock with Touch ID

On your first unlock, select **Save in Keychain for Touch ID** before submitting your password. On your next visit, click **Touch ID** or press <kbd>⌘↩</kbd>. The window waits for you to start authentication.

![Touch ID and password controls with a fictional account](docs/screenshots/locked-en.png)

All screenshots use sample data.

## Using the vault

Start typing a name, username, site or folder. The list prioritizes matching browser domains, frequently used items and favorites. Check the selected entry before pasting. Domain matches are a sorting hint.

| Shortcut | Action |
| --- | --- |
| <kbd>↑</kbd> <kbd>↓</kbd> / <kbd>⌘F</kbd> | Select an item / focus search |
| <kbd>↩</kbd> / <kbd>⌥↩</kbd> | Copy the primary field and close / paste into the previous app |
| <kbd>⌘U</kbd> / <kbd>⌘T</kbd> | Copy a login’s username / current TOTP code |
| <kbd>⌘O</kbd> | Copy the login password and open its website |
| <kbd>⌘1–6</kbd> | All, favorites, logins, cards, identities, notes |
| <kbd>⌘I</kbd> / <kbd>⌘S</kbd> | Reveal or hide fields / toggle the favorite in Bitwarden |
| <kbd>⌘E</kbd> / <kbd>⌘G</kbd> | Open the web vault / generate a password or passphrase |
| <kbd>⌘R</kbd> / <kbd>⌘L</kbd> | Sync / lock the CLI vault |

For a card, identity, note or SSH key, Return copies the card number, name, note text or public key. The detail view shows the other available shortcuts. Pasting may require Accessibility access. Browser matching uses macOS Automation when supported.

## Language and settings

In **Alfred Preferences → Workflows → Bitwarden → Configure Workflow**, choose **Language · 언어** and reopen the window. **System** uses Korean if it is your primary macOS language and English otherwise. You can also select **English** or **한국어** explicitly. The same panel controls the keyword, CLI path and port, Touch ID, sync, clipboard and lock timers.

## Troubleshooting

<details>
<summary>The vault is locked and there is no Touch ID button</summary>

Enable Touch ID in Configure Workflow. Unlock once with **Save in Keychain for Touch ID** checked, then press **⌘L** to see the button. If you have just switched from a different workflow, set up Keychain storage here too.
</details>

<details>
<summary>Alfred cannot find the CLI or still asks me to sign in</summary>

Run `command -v bw` in Terminal and put the resulting absolute path in **CLI path** if automatic detection fails. Confirm that `bw status` shows the expected account. After `bw login`, click **Check again**. If another app owns port 8087, choose a free port in Configure Workflow.
</details>

<details>
<summary>How can I verify the download or build it myself?</summary>

Download the workflow and its SHA-256 file from the [same release](https://github.com/CreamNuts/alfred-bitwarden/releases/latest). In their directory, run `shasum -a 256 -c Bitwarden.alfredworkflow.sha256`. The binary is ad hoc signed and has no Apple notarization. If macOS blocks it, follow the [local build instructions](CONTRIBUTING.md#build-locally).
</details>

## Before using a real vault

- Use a trusted, single-user Mac. The helper starts or reuses [`bw serve`](https://bitwarden.com/help/cli/) at `127.0.0.1:8087` by default. **Other local processes can read an unlocked vault through this API.** Use a dedicated port and keep the CLI’s origin protection enabled. Closing the window leaves the CLI session running. Press **⌘L** to lock it immediately. By default the workflow locks after 60 minutes of inactivity or when the screen locks.
- The workflow passes master passwords and generated values through a temporary Alfred action variable and a pipe, outside command-line arguments. Avoid debugging with real secrets. Optional Keychain storage saves the master password for the account email. The workflow asks macOS to authenticate before reading it. The Keychain entry itself has no biometric requirement. macOS may offer another authentication method. Use **Turn off Touch ID** on the lock screen to remove the saved copy.
- Sensitive actions on items marked for re-prompt use macOS authentication. This differs from entering the Bitwarden master password again. Other clients of the local CLI server are outside this check.
- Copied values are marked concealed and transient. The clipboard is cleared after 30 seconds by default if it is unchanged. Other apps can still read it. Local workflow state includes item IDs, usage timestamps and the detected domain under `~/Library/Caches/com.creamnuts.alfred.bitwarden`.
- This is an early release without an independent security audit. Try it with a test account first. Please keep real credentials, vault output and account details out of issues and screenshots.

---

[Report a security issue privately](https://github.com/CreamNuts/alfred-bitwarden/security/advisories/new) · [Build and contribute](CONTRIBUTING.md) · [MIT license](LICENSE)

Built with Rust and the Alfred 6 UI Toolkit, with AI assistance. This independent workflow is unaffiliated with Bitwarden and Alfred.
