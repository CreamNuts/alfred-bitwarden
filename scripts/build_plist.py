#!/usr/bin/env python3
"""Generates workflow/info.plist.  Run after editing:  python3 scripts/build_plist.py"""
import pathlib
import plistlib

BUNDLE = "com.creamnuts.alfred.bitwarden"
VERSION = "0.1.0"
U = "B1A7E000-0000-4000-8000-0000000000{:02d}".format

KEYWORD, HOTKEY, EXTERNAL, UI, AFTER = U(1), U(2), U(3), U(10), U(20)

OPEN_SCRIPT = (
    f'/usr/bin/open "alfred://runtrigger/{BUNDLE}/open/" >/dev/null 2>&1 &\n'
    "printf '{\"items\":[{\"title\":\"Bitwarden\",\"subtitle\":\"Opening Bitwarden…\",\"valid\":false}]}\\n'"
)


def conn(dest):
    return [{"destinationuid": dest, "modifiers": 0, "modifiersubtext": "", "vitoclose": False}]


objects = [
    {
        "uid": KEYWORD, "type": "alfred.workflow.input.scriptfilter", "version": 3,
        "config": {
            "keyword": "{var:bw_keyword}", "withspace": False, "argumenttype": 2,
            "argumenttrimmode": 0, "argumenttreatemptyqueryasnil": True,
            "title": "Bitwarden", "subtext": "Search your vault · 금고 검색",
            "runningsubtext": "Opening Bitwarden…",
            "type": 0, "script": OPEN_SCRIPT, "scriptfile": "", "scriptargtype": 1, "escaping": 102,
            "queuemode": 2, "queuedelaymode": 0, "queuedelaycustom": 1,
            "queuedelayimmediatelyinitially": True,
            "alfredfiltersresults": False, "alfredfiltersresultsmatchmode": 0,
        },
    },
    {
        "uid": HOTKEY, "type": "alfred.workflow.trigger.hotkey", "version": 2,
        "config": {
            # ⌘⇧B, same as the previous Bitwarden workflow.
            "hotkey": 11, "hotmod": 1179648, "hotstring": "B", "action": 0, "argument": 0,
            "relatedAppsMode": 0, "focusedappvariable": False, "focusedappvariablename": "",
            "leftcursor": False, "modsmode": 0,
        },
    },
    {
        "uid": EXTERNAL, "type": "alfred.workflow.trigger.external", "version": 1,
        "config": {"triggerid": "open", "availableviaurlhandler": True},
    },
    {
        "uid": UI, "type": "alfred.workflow.userinterface.alfredui", "version": 1,
        "config": {"path": "Vault.alfredui", "stackview": False, "launchmode": 0},
    },
    {
        "uid": AFTER, "type": "alfred.workflow.action.script", "version": 2,
        "config": {
            "type": 0, "scriptargtype": 1, "escaping": 102, "concurrently": False, "scriptfile": "",
            "script": './Vault.alfredui/bwui-run.sh after',
        },
    },
]

config = [
    ("popupbutton", "bw_language", "Language · 언어", "Reopen the vault to apply · 다음에 열 때 적용",
     {"default": "auto", "pairs": [["System · 시스템 언어", "auto"], ["English", "en"], ["한국어", "ko"]]}),
    ("textfield", "bw_keyword", "Keyword · 키워드", "Open the vault · 금고 창 열기",
     {"default": "bw", "placeholder": "bw", "required": True, "trim": True}),
    ("checkbox", "touchid", "Touch ID", "Enable optional Keychain storage · 키체인 저장 옵션 표시",
     {"default": True, "required": False, "text": "Allow Touch ID · Touch ID 사용 허용"}),
    ("popupbutton", "autolock_mins", "Auto-lock · 자동 잠금", "After workflow inactivity · 워크플로우 미사용 시간",
     {"default": "60", "pairs": [["Off · 끔", "0"], ["5 min · 5분", "5"], ["15 min · 15분", "15"], ["30 min · 30분", "30"],
                                 ["1 h · 1시간", "60"], ["4 h · 4시간", "240"], ["8 h · 8시간", "480"]]}),
    ("checkbox", "lock_on_screen_lock", "Screen lock · 화면 잠금", "Lock the CLI vault with your Mac · Mac이 잠기면 CLI 금고도 잠금",
     {"default": True, "required": False, "text": "Lock vault · 금고 잠금"}),
    ("popupbutton", "clipboard_secs", "Clipboard · 클립보드", "Clear unchanged copies after · 복사한 값 삭제 시간",
     {"default": "30", "pairs": [["Off · 끔", "0"], ["10 s · 10초", "10"], ["30 s · 30초", "30"], ["1 min · 1분", "60"],
                                 ["2 min · 2분", "120"], ["5 min · 5분", "300"]]}),
    ("popupbutton", "sync_mins", "Auto-sync · 자동 동기화", "Sync on open if the last sync is older · 마지막 동기화 이후 경과 시간",
     {"default": "30", "pairs": [["Off · 끔", "0"], ["5 min · 5분", "5"], ["15 min · 15분", "15"], ["30 min · 30분", "30"],
                                 ["1 h · 1시간", "60"], ["4 h · 4시간", "240"]]}),
    ("textfield", "bwport", "Port · 포트", "Local bw serve port · 로컬 CLI 포트 (127.0.0.1)",
     {"default": "8087", "placeholder": "8087", "required": False, "trim": True}),
    ("textfield", "bw_path", "CLI path · bw 경로", "Leave blank to detect bw · 비우면 자동으로 찾습니다",
     {"default": "", "placeholder": "/opt/homebrew/bin/bw", "required": False, "trim": True}),
]

README = """## Bitwarden for Alfred 6

Run `bw login` in Terminal first. Open the vault with `bw` or ⌘⇧B. Change Language above to switch between English and Korean. System uses Korean for a Korean Mac and English otherwise.

- Enter your master password and press ↩. To enable Touch ID, opt in to Keychain storage. Use ⌘↩ on subsequent visits.
- Type to filter. ↑ ↓ select an item. ↩ copies the primary field and closes the window.
- ⌘U username · ⌘T TOTP · ⌘O copy password and open site · ⌥↩ paste
- ⌘1–6 tabs · ⌘I reveal · ⌘S favorite · ⌘R sync · ⌘L lock · ⌘G generate

Uses the local Bitwarden CLI server. Other local processes can access an unlocked vault. Touch ID is a workflow-level check. Use only on a trusted Mac.

## 한국어

터미널에서 `bw login` 후 `bw` 또는 ⌘⇧B로 엽니다. 위 언어 설정에서 한국어 또는 영어를 고를 수 있습니다.

- 마스터 비밀번호를 입력하고 ↩를 누릅니다. 키체인 저장에 동의하면 다음부터 ⌘↩로 Touch ID 인증을 시작할 수 있습니다.
- ↑ ↓ 항목 이동 · ↩ 복사 후 닫기 · ⌘U 사용자명 · ⌘T 인증 코드 · ⌘O 비밀번호 복사 후 사이트 열기 · ⌥↩ 붙여넣기
- ⌘1–6 탭 · ⌘I 보기 · ⌘S 즐겨찾기 · ⌘R 동기화 · ⌘L 잠금 · ⌘G 생성기

잠금 해제 중에는 다른 로컬 프로세스가 CLI 금고에 접근할 수 있습니다. Touch ID 확인은 워크플로우 안에서 적용됩니다. 신뢰하는 Mac에서만 사용하세요.

Independent project built with AI assistance. AI의 도움으로 개발한 비공식 프로젝트입니다.
"""

doc = {
    "bundleid": BUNDLE,
    "name": "Bitwarden",
    "description": "Search Bitwarden, copy logins and TOTP codes, and unlock with Touch ID in Alfred 6",
    "category": "Productivity",
    "createdby": "CreamNuts",
    "webaddress": "https://github.com/CreamNuts/alfred-bitwarden",
    "version": VERSION,
    "disabled": False,
    "readme": README,
    "objects": objects,
    "connections": {
        HOTKEY: conn(UI),
        EXTERNAL: conn(UI),
        UI: conn(AFTER),
    },
    "uidata": {
        KEYWORD: {"xpos": 40, "ypos": 40},
        HOTKEY: {"xpos": 40, "ypos": 180},
        EXTERNAL: {"xpos": 40, "ypos": 300},
        UI: {"xpos": 300, "ypos": 200},
        AFTER: {"xpos": 560, "ypos": 200},
    },
    "userconfigurationconfig": [
        {"type": t, "variable": v, "label": l, "description": d, "config": c}
        for (t, v, l, d, c) in config
    ],
    "variablesdontexport": [],
}

out = pathlib.Path(__file__).resolve().parent.parent / "workflow" / "info.plist"
with open(out, "wb") as f:
    plistlib.dump(doc, f, sort_keys=True)
print(f"wrote {out}")
