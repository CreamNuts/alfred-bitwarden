<p align="center">
  <img src="workflow/icon.png" width="80" height="80" alt="">
</p>

<h1 align="center">Alfred 6용 Bitwarden</h1>

<p align="center">Alfred 창 하나에서 금고를 검색하고 비밀번호와 일회용 인증 코드를 복사하세요.</p>

<p align="center">
  <a href="https://github.com/CreamNuts/alfred-bitwarden/releases/latest"><img src="https://img.shields.io/github/v/release/CreamNuts/alfred-bitwarden?label=release&amp;color=1769d1" alt="Release"></a>
  <a href="https://github.com/CreamNuts/alfred-bitwarden/actions/workflows/ci.yml"><img src="https://github.com/CreamNuts/alfred-bitwarden/actions/workflows/ci.yml/badge.svg?branch=main" alt="macOS CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-566273" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow"><strong>Bitwarden.alfredworkflow 다운로드</strong></a> · <a href="README.md" lang="en">English</a> · <strong>한국어</strong>
</p>

<p align="center">
  <img src="docs/screenshots/list-ko.png" width="804" alt="가상 계정 목록과 선택한 로그인의 단축키">
</p>

<p align="center"><sub>Apple Silicon 및 Intel 지원 · Alfred 6 Powerpack과 Bitwarden CLI 필요</sub></p>

## 빠른 시작

1. `brew install bitwarden-cli`로 [Bitwarden CLI](https://bitwarden.com/help/cli/)를 설치합니다. 자체 호스팅 서버는 로그인 전에 `bw config server <URL>`로 설정합니다.
2. 터미널에서 `bw login`을 실행합니다. 데스크톱 앱과 CLI의 로그인 세션은 별개입니다.
3. [Bitwarden.alfredworkflow](https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow)를 두 번 클릭해 설치합니다. 같은 키워드나 단축키를 쓰는 기존 워크플로우는 꺼 주세요.
4. Alfred에 `bw`를 입력하거나 <kbd>⌘⇧B</kbd>를 누릅니다. 마스터 비밀번호를 입력하고 <kbd>↩</kbd>를 누른 뒤 항목 이름으로 검색하세요.

> [!IMPORTANT]
> 신뢰하는 Mac에서 사용하세요. 금고가 열려 있으면 다른 로컬 프로세스도 CLI 금고를 읽을 수 있습니다. 창을 닫아도 세션은 유지됩니다. **⌘L**을 눌러 잠그세요. [보안 안내](#실제-금고를-연결하기-전에)

### Touch ID로 잠금 해제

처음 잠금을 풀 때 **Touch ID 사용을 위해 키체인에 저장**을 선택하고 비밀번호를 입력합니다. 다음 잠금 화면부터 **Touch ID로 열기** 버튼이나 <kbd>⌘↩</kbd>로 인증할 수 있습니다. 창을 열기만 하면 인증 요청이 뜨지 않습니다.

![가상 계정의 Touch ID 버튼과 비밀번호 입력란](docs/screenshots/locked-ko.png)

모든 화면은 예시 데이터로 촬영했습니다.

## 금고 사용법

이름, 사용자명, 사이트, 폴더로 검색합니다. 브라우저에서 보고 있는 도메인과 일치하는 항목, 자주 사용한 항목, 즐겨찾기를 우선 표시합니다. 도메인 일치는 정렬에만 쓰이므로 붙여넣기 전에 선택한 항목을 확인하세요.

| 단축키 | 동작 |
| --- | --- |
| <kbd>↑</kbd> <kbd>↓</kbd> / <kbd>⌘F</kbd> | 항목 선택 / 검색창으로 이동 |
| <kbd>↩</kbd> / <kbd>⌥↩</kbd> | 기본값 복사 후 닫기 / 직전 앱에 붙여넣기 |
| <kbd>⌘U</kbd> / <kbd>⌘T</kbd> | 로그인 사용자명 / 현재 TOTP 코드 복사 |
| <kbd>⌘O</kbd> | 비밀번호 복사 후 웹사이트 열기 |
| <kbd>⌘1–6</kbd> | 전체, 즐겨찾기, 로그인, 카드, 신원, 메모 |
| <kbd>⌘I</kbd> / <kbd>⌘S</kbd> | 숨긴 값 보기·가리기 / Bitwarden 즐겨찾기 변경 |
| <kbd>⌘E</kbd> / <kbd>⌘G</kbd> | 웹 볼트 열기 / 비밀번호 또는 암호 구문 생성 |
| <kbd>⌘R</kbd> / <kbd>⌘L</kbd> | 동기화 / CLI 금고 잠금 |

카드, 신원, 메모, SSH 키에서 ↩를 누르면 각각 카드 번호, 이름, 메모 본문, 공개 키를 복사합니다. 다른 단축키는 상세 영역에 표시됩니다. 붙여넣기에는 손쉬운 사용 권한이 필요할 수 있고 브라우저 인식에는 자동화 권한이 필요할 수 있습니다.

## 언어와 환경설정

**Alfred Preferences → Workflows → Bitwarden → Configure Workflow → Language · 언어**에서 언어를 고른 뒤 창을 다시 여세요. **시스템 언어**는 macOS 기본 언어가 한국어일 때 한국어를, 그 외에는 영어를 씁니다. **English**와 **한국어**를 직접 지정할 수도 있습니다. 같은 설정에서 키워드, CLI 경로와 포트, Touch ID, 동기화 주기, 클립보드 삭제 시간, 자동 잠금을 바꿀 수 있습니다.

## 문제 해결

<details>
<summary>잠금 화면에 Touch ID 버튼이 보이지 않아요</summary>

워크플로우 설정에서 Touch ID 사용을 허용하세요. **Touch ID 사용을 위해 키체인에 저장**을 체크하고 비밀번호로 잠금을 한 번 해제합니다. **⌘L**로 다시 잠그면 버튼이 보입니다. 다른 워크플로우를 쓰다가 옮긴 경우에도 처음 한 번은 등록이 필요합니다.
</details>

<details>
<summary>CLI를 찾지 못하거나 계속 로그인을 요구해요</summary>

터미널에서 `command -v bw`로 확인한 절대 경로를 설정의 **bw 경로**에 넣으세요. `bw status`로 계정을 확인하고 `bw login`으로 로그인한 뒤 **다시 확인**을 누르세요. 다른 앱이 8087 포트를 쓰고 있다면 설정에서 비어 있는 포트를 지정하세요.
</details>

<details>
<summary>배포 파일을 검증하거나 직접 빌드하고 싶어요</summary>

[같은 릴리스](https://github.com/CreamNuts/alfred-bitwarden/releases/latest)에서 워크플로우와 SHA-256 파일을 모두 내려받은 뒤 해당 폴더에서 `shasum -a 256 -c Bitwarden.alfredworkflow.sha256`을 실행하세요. 바이너리는 임시 서명했으며 Apple 공증을 받지 않았습니다. macOS에서 차단되는 경우 [직접 빌드하는 방법](CONTRIBUTING.md#build-locally)을 참고하세요.
</details>

## 실제 금고를 연결하기 전에

- 신뢰할 수 있는 개인용 Mac에서 사용하세요. 기본 설정은 `127.0.0.1:8087`에 [`bw serve`](https://bitwarden.com/help/cli/)를 시작하거나 기존 서버에 연결합니다. **금고가 열려 있으면 다른 로컬 프로세스도 이 API를 통해 금고를 읽을 수 있습니다.** 전용 포트를 쓰고 CLI의 Origin 보호를 유지하세요. 창을 닫아도 세션은 유지됩니다. 즉시 잠그려면 **⌘L**을 누르세요. 기본 설정에서는 60분 동안 사용하지 않거나 화면이 잠기면 금고도 잠깁니다.
- 마스터 비밀번호와 생성한 값은 Alfred 임시 작업 변수와 파이프로 전달합니다. 명령줄 인자에는 넣지 않습니다. 실제 비밀번호로 디버깅하지 마세요. 키체인 저장을 선택하면 계정 이메일에 연결해 마스터 비밀번호를 보관합니다. 워크플로우는 키체인에서 값을 읽기 전에 macOS 인증을 요청합니다. 키체인 항목 자체에 생체 인증 조건이 걸리지는 않으며 macOS가 다른 인증 수단을 제시할 수 있습니다. 저장한 사본은 잠금 화면의 **Touch ID 끄기**로 삭제합니다.
- 재확인 항목의 민감한 값에 접근할 때 macOS 인증을 사용합니다. Bitwarden 마스터 비밀번호 재입력과는 차이가 있으며 로컬 CLI 서버에 직접 접근하는 다른 프로그램에는 이 확인이 적용되지 않습니다.
- 클립보드에는 숨김·임시 표시를 붙이고 내용이 그대로면 기본 30초 후 삭제합니다. 다른 앱이 내용을 읽을 수 있습니다. `~/Library/Caches/com.creamnuts.alfred.bitwarden`에 항목 ID, 사용 시각, 감지한 도메인 등 로컬 상태를 저장합니다.
- 독립적인 보안 감사를 받지 않은 첫 릴리스입니다. 테스트 계정으로 먼저 확인하세요. 이슈나 스크린샷에 비밀번호, 금고 내용, 계정 정보를 포함하지 마세요.

---

[보안 문제 비공개 제보](https://github.com/CreamNuts/alfred-bitwarden/security/advisories/new) · [빌드와 기여](CONTRIBUTING.md) · [MIT 라이선스](LICENSE)

Rust와 Alfred 6 UI Toolkit을 사용하고 AI의 도움을 받아 개발했습니다. Bitwarden 및 Alfred와 제휴하지 않은 비공식 워크플로우입니다.
