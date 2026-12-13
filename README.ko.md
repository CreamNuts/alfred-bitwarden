# Alfred 6용 Bitwarden

[워크플로우 다운로드](https://github.com/CreamNuts/alfred-bitwarden/releases/latest/download/Bitwarden.alfredworkflow) · [릴리스와 체크섬](https://github.com/CreamNuts/alfred-bitwarden/releases) · [English](README.md)

Alfred 창 하나에서 Bitwarden 금고를 검색하고 비밀번호와 일회용 인증 코드를 복사할 수 있습니다. Alfred 6 UI Toolkit과 Rust 실행 파일 `bwui`를 사용합니다. AI의 도움을 받아 개발한 비공식 프로젝트입니다.

![예시 금고 목록과 선택한 로그인 항목의 단축키](docs/screenshots/list-ko.png)

## 시작하기

1. macOS에 **Alfred 6와 Powerpack**, [Bitwarden CLI](https://bitwarden.com/help/cli/)를 설치합니다. Homebrew를 쓴다면 `brew install bitwarden-cli`를 실행하세요.
2. 터미널에서 `bw login`으로 로그인합니다. 자체 호스팅 서버는 먼저 `bw config server <URL>`로 설정하세요.
3. **Bitwarden.alfredworkflow**를 내려받아 두 번 클릭합니다. 키워드나 단축키가 겹치는 기존 워크플로우는 꺼 주세요. Apple Silicon과 Intel을 모두 지원합니다. 배포 파일은 임시 서명했으며 Apple 공증을 받지 않았습니다. macOS가 실행을 차단하면 [직접 빌드](#빌드와-테스트)할 수 있습니다.
4. Alfred에 **bw**를 입력하거나 **⌘⇧B**를 누릅니다. 마스터 비밀번호를 입력하고 **↩**를 누르세요. 다음부터 Touch ID를 쓰려면 잠금을 풀기 전에 **Touch ID 사용을 위해 키체인에 저장**을 선택하세요.

![Touch ID 버튼이 있는 잠금 화면](docs/screenshots/locked-ko.png)

화면은 가상 계정으로 촬영했습니다. 비밀번호를 저장하면 다음 잠금 화면부터 **Touch ID로 열기** 버튼이 표시됩니다. 버튼이나 **⌘↩**를 눌러 인증합니다. 창을 열 때 자동으로 인증을 요청하지 않습니다.

## 금고 사용법

이름, 사용자명, 사이트, 폴더로 검색합니다. 브라우저에서 보고 있는 도메인과 일치하는 항목, 자주 사용한 항목, 즐겨찾기를 우선 표시합니다. 도메인 일치는 정렬에만 쓰이므로 붙여넣기 전에 선택한 항목을 확인하세요.

| 단축키 | 동작 |
| --- | --- |
| ↑ ↓ / ⌘F | 항목 선택 / 검색창으로 이동 |
| ↩ / ⌥↩ | 기본값 복사 후 닫기 / 직전 앱에 붙여넣기 |
| ⌘U / ⌘T | 로그인 사용자명 / 현재 TOTP 코드 복사 |
| ⌘O | 비밀번호 복사 후 웹사이트 열기 |
| ⌘1–6 | 전체, 즐겨찾기, 로그인, 카드, 신원, 메모 |
| ⌘I / ⌘S | 숨긴 값 보기·가리기 / Bitwarden 즐겨찾기 변경 |
| ⌘E / ⌘G | 웹 볼트 열기 / 비밀번호 또는 암호 구문 생성 |
| ⌘R / ⌘L | 동기화 / CLI 금고 잠금 |

카드, 신원, 메모, SSH 키에서 ↩를 누르면 각각 카드 번호, 이름, 메모 본문, 공개 키를 복사합니다. 다른 단축키는 상세 영역에 표시됩니다. 붙여넣기에는 손쉬운 사용 권한이 필요할 수 있고 브라우저 인식에는 자동화 권한이 필요할 수 있습니다.

**Alfred Preferences → Workflows → Bitwarden → Configure Workflow → Language · 언어**에서 언어를 고른 뒤 창을 다시 여세요. **시스템 언어**는 macOS 기본 언어가 한국어일 때 한국어를, 그 외에는 영어를 씁니다. **English**와 **한국어**를 직접 지정할 수도 있습니다. 같은 설정에서 키워드, CLI 경로와 포트, Touch ID, 동기화 주기, 클립보드 삭제 시간, 자동 잠금을 바꿀 수 있습니다.

## 실제 금고를 연결하기 전에

- 신뢰할 수 있는 개인용 Mac에서 사용하세요. 기본 설정은 `127.0.0.1:8087`에 [`bw serve`](https://bitwarden.com/help/cli/#serve)를 시작하거나 기존 서버에 연결합니다. **금고가 열려 있으면 다른 로컬 프로세스도 이 API를 통해 금고를 읽을 수 있습니다.** 전용 포트를 쓰고 CLI의 Origin 보호를 유지하세요. 창을 닫아도 세션은 유지됩니다. 즉시 잠그려면 **⌘L**을 누르세요. 기본 설정에서는 60분 동안 사용하지 않거나 화면이 잠기면 금고도 잠깁니다.
- 마스터 비밀번호와 생성한 값은 Alfred 임시 작업 변수와 파이프로 전달합니다. 명령줄 인자에는 넣지 않습니다. 실제 비밀번호로 디버깅하지 마세요. 키체인 저장을 선택하면 계정 이메일에 연결해 마스터 비밀번호를 보관합니다. 워크플로우는 키체인에서 값을 읽기 전에 macOS 인증을 요청합니다. 키체인 항목 자체에 생체 인증 조건이 걸리지는 않으며 macOS가 다른 인증 수단을 제시할 수 있습니다. 저장한 사본은 잠금 화면의 **Touch ID 끄기**로 삭제합니다.
- 재확인 항목의 민감한 값에 접근할 때 macOS 인증을 사용합니다. Bitwarden 마스터 비밀번호 재입력과는 차이가 있으며 로컬 CLI 서버에 직접 접근하는 다른 프로그램에는 이 확인이 적용되지 않습니다.
- 클립보드에는 숨김·임시 표시를 붙이고 내용이 그대로면 기본 30초 후 삭제합니다. 다른 앱이 내용을 읽을 수 있습니다. `~/Library/Caches/com.creamnuts.alfred.bitwarden`에 항목 ID, 사용 시각, 감지한 도메인 등 로컬 상태를 저장합니다.
- 독립적인 보안 감사를 받지 않은 첫 릴리스입니다. 테스트 계정으로 먼저 확인하세요. 이슈나 스크린샷에 비밀번호, 금고 내용, 계정 정보를 포함하지 마세요.

## 빌드와 테스트

Rust와 macOS 명령줄 도구를 설치한 뒤 저장소 루트에서 실행합니다.

```sh
cargo test --locked
cargo build --locked
python3 tests/smoke.py
./scripts/install.sh
```

설치 스크립트는 Alfred 기본 환경설정 경로를 사용합니다. 다른 곳에 동기화하고 있다면 패키지를 직접 가져오세요. 아래 명령으로 `dist/`에 범용 패키지를 만듭니다.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package.sh --universal
```

레이아웃과 설정은 `python3 scripts/build_ui.py`와 `python3 scripts/build_plist.py`로 다시 생성합니다. 통합 테스트는 가짜 데이터로 로컬 임시 서버를 띄우고 키체인 접근을 끕니다.

[MIT 라이선스](LICENSE)
