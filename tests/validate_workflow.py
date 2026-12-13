"""Check generated files and, optionally, a universal release archive on macOS."""
import json
from pathlib import Path
import plistlib
import re
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory
import zipfile

ROOT = Path(__file__).resolve().parents[1]
BUNDLE = ROOT / "workflow"
PACKAGE = "Vault.alfredui"
BINARY = f"{PACKAGE}/bwui"
RUNNER = f"{PACKAGE}/bwui-run.sh"
SOURCES = {"info.plist", "icon.png", RUNNER, f"{PACKAGE}/ui.json"}


def validate_sources():
    info = plistlib.loads((BUNDLE / "info.plist").read_bytes())
    doc = json.loads((BUNDLE / PACKAGE / "ui.json").read_text(encoding="utf-8"))
    assert info["bundleid"] == doc["bundleid"] == "com.creamnuts.alfred.bitwarden"
    assert not info["disabled"]
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^version\s*=\s*"([^"]+)"', manifest, re.MULTILINE)
    assert version and info["version"] == version.group(1)
    settings = {o["variable"]: o["config"] for o in info["userconfigurationconfig"]}
    assert settings["bw_language"]["default"] == "auto"
    assert {v for _, v in settings["bw_language"]["pairs"]} == {"auto", "en", "ko"}
    assert doc["variablesconfig"]["bw_language"]["scriptenv"]
    assert doc["variablesconfig"]["bwui_secret"]["default"] == ""
    assert doc["variablesconfig"]["bwui_secret"]["scriptenv"]
    ids = {}

    def walk(o):
        if isinstance(o, dict):
            if o.get("layout") == "grid":
                assert "rows" in o and "cols" in o and "columns" not in o
            if "id" in o and "type" in o:
                assert o["id"] not in ids, f"duplicate UI id: {o['id']}"
                ids[o["id"]] = o
            if o.get("type") == "script":
                assert "pwField" not in str(o["args"]) and "bwui_secret" not in str(o["args"])
            for value in o.values():
                walk(value)
        elif isinstance(o, list):
            for value in o:
                walk(value)

    walk(doc)
    assert ids["pwField"]["type"] == "passwordfield"
    assert ids["pwField"]["events"] == ids["unlockBtn"]["events"]
    assert ids["touchBtn"]["shortcut"] == "⌘↩"
    assert "hidden" not in ids["vaultList"]
    labels = json.loads((ROOT / "src/labels.json").read_text(encoding="utf-8"))
    for key, (en, ko) in labels.items():
        assert en and ko and ids[key]["text"] == en, key
    print(f"Version {info['version']}, {len(ids)} unique UI elements, {len(labels)} label pairs")


def validate_archive(archive):
    with zipfile.ZipFile(archive) as z, TemporaryDirectory(prefix="Alfred workflow ") as tmp:
        names = z.namelist()
        assert len(names) == len(set(names))
        assert set(names) == SOURCES | {f"{PACKAGE}/", BINARY}, names
        for name in SOURCES:
            assert z.read(name) == (BUNDLE / name).read_bytes(), name
        z.extractall(tmp)
        for name in (RUNNER, BINARY):
            assert z.getinfo(name).external_attr >> 16 & stat.S_IXUSR, name
            (Path(tmp) / name).chmod(0o755)
        exe = Path(tmp) / BINARY
        archs = subprocess.check_output(["lipo", "-archs", exe], text=True).split()
        assert set(archs) == {"arm64", "x86_64"}, archs
        subprocess.run(["codesign", "--verify", "--all-architectures", "--strict", exe], check=True)
        subprocess.run([sys.executable, ROOT / "tests/smoke.py", exe.parent], check=True)


if __name__ == "__main__":
    validate_sources()
    if len(sys.argv) > 1:
        validate_archive(sys.argv[1])
