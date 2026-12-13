# Security

## Report a vulnerability privately

Use [GitHub private vulnerability reporting](https://github.com/CreamNuts/alfred-bitwarden/security/advisories/new) for a suspected exposure of a secret, authentication problem or other security issue. Reports in English and Korean are welcome.

Include the workflow version, macOS and Alfred versions, Bitwarden CLI version, expected behavior and what you observed. Describe the smallest example you can reproduce with fictional data. Keep master passwords, session keys, TOTP seeds, vault exports, raw logs, personal URLs and real screenshots out of the report.

보안 문제는 [비공개 제보](https://github.com/CreamNuts/alfred-bitwarden/security/advisories/new)를 이용해 주세요. 한국어로 작성하셔도 됩니다. 테스트용 데이터로 재현한 증상과 버전만 적고 실제 계정 정보나 비밀번호, 세션 키, 인증 코드, 로그는 보내지 마세요.

## Trust boundaries

- The workflow uses the [Bitwarden CLI](https://bitwarden.com/help/cli/) on a local HTTP port. Processes on the Mac can access an unlocked server independently of the workflow. Use a dedicated port on a Mac you trust. Lock with **⌘L** when finished.
- The optional Keychain entry stores the master password. The workflow uses macOS device-owner authentication before retrieving it. The entry itself has no biometric access control. The same distinction applies to the workflow’s check for items marked for re-prompt.
- The workflow passes the master password through a temporary Alfred variable, then sends it to the helper on standard input. Treat the Alfred debugger and process environment as sensitive.
- Clipboard markers are advisory. Other software can read copied content before the clipboard clears.

See the [English guide](README.md#before-using-a-real-vault) or [한국어 안내](README.ko.md#실제-금고를-연결하기-전에) for defaults and limitations.
