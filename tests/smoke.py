"""Test the shipping shell entry point against fake vault data only."""
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread
from http.server import ThreadingHTTPServer
import json
import shutil
import subprocess
import sys
import stub_serve as stub

ROOT = Path(__file__).resolve().parents[1]


def check(runner, state, port, lang):
    env = dict(HOME=str(state), PATH="/usr/bin:/bin:/usr/sbin:/sbin",
               BWUI_API=f"http://127.0.0.1:{port}", BWUI_STATE_DIR=str(state),
               bw_language=lang, touchid="0", sync_mins="0", autolock_mins="0",
               lock_on_screen_lock="0")

    def run(*args, secret=""):
        raw = subprocess.check_output([runner, *args], env={**env, "bwui_secret": secret}, timeout=10)
        assert not secret or secret.encode() not in raw
        return json.loads(raw)

    stub.STATE["status"] = "locked"
    locked = run("pulse", "0")
    assert locked["variables"]["pane"] == "locked"
    assert locked["window"]["resize"] == {"width": 440, "height": 104}
    ids = locked["update"]["ids"]
    assert ids["lockTitle"]["text"] == ("Unlock vault" if lang == "en" else "금고 잠금 해제")
    assert ids["rememberChk"]["hidden"] and ids["touchAction"]["hidden"]
    assert set(run("pulse", "1")) == {"pulse"}
    failed = run("unlock", "0", secret="incorrect test value")
    assert failed["variables"]["bwui_secret"] == ""
    assert failed["window"]["resize"]["height"] == 126
    view = run("unlock", "0", secret=stub.PASSWORD)
    assert view["variables"]["bwui_secret"] == ""
    assert view["window"]["resize"] == {"width": 780, "height": 610}
    ids = view["update"]["ids"]
    assert ids["dLbl2"]["text"] == ("Password" if lang == "en" else "비밀번호")
    assert "gh-secret" not in json.dumps(view)
    assert len(ids["vaultList"]["data"]["src"]) == 6
    for tab in ("identity", "card", "fav", "login", "note"):
        data = run("tab", tab)
        assert "vaultList" in data["update"]["ids"] and "window" not in data
        assert "hunter2" not in json.dumps(data)
    assert run("lock")["variables"]["pane"] == "locked"
    stub.STATE["status"] = "unlocked"
    assert run("pulse", "1")["variables"]["pane"] == "list"
    cache = state / "ui-state.json"
    cache.write_text(json.dumps({**json.loads(cache.read_text()), "last_status_check": 0}))
    stub.STATE["status"] = "locked"
    assert run("pulse", "1")["variables"]["pane"] == "locked"
    assert stub.PASSWORD not in cache.read_text()
    print(f"{lang}: lock, unlock, tabs, masking and external transitions passed")


if __name__ == "__main__":
    stub.PASSWORD = "  Fake \"$value\" ' & 한글\n "
    with TemporaryDirectory(prefix="bwui tests ") as tmp, ThreadingHTTPServer(("127.0.0.1", 0), stub.H) as server:
        tmp = Path(tmp)
        Thread(target=server.serve_forever, daemon=True).start()
        if len(sys.argv) > 1:
            pkg = Path(sys.argv[1]).resolve()
        else:
            pkg = tmp / "Vault.alfredui"
            shutil.copytree(ROOT / "workflow/Vault.alfredui", pkg)
            shutil.copy2(ROOT / "target/debug/bwui", pkg / "bwui")
        layout = (pkg / "ui.json").read_text()
        for line in layout.splitlines():
            if "{value:pwField.text}" in line:
                assert '"bwui_secret"' in line
        assert layout.count("{value:pwField.text}") == 2
        for lang in ("en", "ko"):
            check(pkg / "bwui-run.sh", tmp / lang, server.server_port, lang)
        server.shutdown()
