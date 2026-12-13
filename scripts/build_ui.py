#!/usr/bin/env python3
"""Generates workflow/Vault.alfredui/ui.json (the static window layout).

Run after editing:  python3 scripts/build_ui.py
Dynamic content (rows, detail, pane switching) comes from `bwui` responses.
"""
import json
import pathlib

RUN = "./bwui-run.sh"
LABELS = json.loads((pathlib.Path(__file__).resolve().parents[1] / "src/labels.json").read_text(encoding="utf-8"))
# Start compact before the first pulse. Pane changes resize the same window in ui.rs.
W, H = 440, 24
SEL = "{value:vaultList.selected.iid}"

TABS = [("all", "All", "⌘1"), ("fav", "Favorites", "⌘2"), ("login", "Logins", "⌘3"),
        ("card", "Cards", "⌘4"), ("identity", "IDs", "⌘5"), ("note", "Notes", "⌘6")]


def script(*args, is_async=False):
    a = {"type": "script", "src": RUN, "args": list(args)}
    if is_async:
        a["async"] = True
    return a


def label(id_=None, text="", size=12, weight=None, colour=None, align=None,
          mono=None, region=None, width=None, trunc="truncatetail", **extra):
    font = {"size": size}
    if weight:
        font["weight"] = weight
    if mono:
        font["monospaced"] = mono
    d = {"type": "label", "text": text, "font": font}
    if id_:
        d["id"] = id_
    if colour:
        d["colour"] = colour
    if align:
        d["textalign"] = align
    if trunc:
        d["linebreak"] = trunc
    c = {}
    if region:
        c["region"] = region
        if region in ("left", "right"):
            c["position"] = "centre"
        if region == "centre":
            c["stretch"] = "horizontal"
    if width:
        c["size"] = {"width": width}
    if c:
        d["constraints"] = c
    d.update(extra)
    return d


def symbol(src, width, tint="secondaryLabelColor", id_=None, region="left", box=None):
    d = {"type": "imageview", "contenttintcolour": tint,
         "image": {"type": "symbol", "src": src, "size": {"width": width}},
         "constraints": {"region": region, "position": "centre", "size": box or (width + 2)}}
    if id_:
        d["id"] = id_
    return d


def button(id_, text, shortcut=None, action=None, **extra):
    d = {"id": id_, "type": "button", "text": text}
    if shortcut:
        d["shortcut"] = shortcut
    if action:
        d["events"] = [{"triggers": "actioned", "action": action}]
    d.update(extra)
    return d


def hstack(components, spacing=6, region=None, **extra):
    d = {"type": "view", "layout": "inline", "direction": "horizontal",
         "spacing": spacing, "components": components}
    if region:
        d["constraints"] = {"region": region, "position": "centre"}
    d.update(extra)
    return d


def vstack(components, spacing=4, region=None, **extra):
    d = {"type": "view", "layout": "inline", "direction": "vertical",
         "spacing": spacing, "components": components}
    if region:
        d["constraints"] = {"region": region}
    d.update(extra)
    return d


def border(components, spacing=8, region=None, **extra):
    d = {"type": "view", "layout": "border", "spacing": spacing, "components": components}
    if region:
        d["constraints"] = {"region": region}
    d.update(extra)
    return d


# ------------------------------------------------------------------ header

def tab(key, text, key_hint):
    on = key == "all"
    return {
        "id": f"tab_{key}", "type": "view", "layout": "inline", "direction": "horizontal",
        "padding": 2, "cornerradius": 6, "cliptobounds": True,
        **({"background": "controlAccentColor"} if on else {}),
        "components": [{
            "constraints": {"insets": {"left": 5, "right": 5}},
            "id": f"tab_{key}_btn", "type": "button", "text": f"{text}  {key_hint}",
            "shortcut": key_hint, "bordered": False,
            "font": {"size": 12, "weight": "semibold" if on else "medium"},
            "contenttintcolour": "#ffffff" if on else "secondaryLabelColor",
            "events": [{"triggers": "actioned", "action": script("tab", key, is_async=True)}],
        }],
    }


header = border([
    vstack([
        border([{
            "constraints": {"region": "left"},
            "id": "tabBar", "type": "view", "layout": "inline", "direction": "horizontal",
            "spacing": 2, "padding": 2, "cornerradius": 8, "cliptobounds": True,
            "background": "#8080801e", "border": {"width": 1, "colour": "#8080802a"},
            "components": [tab(*t) for t in TABS],
        }], spacing=0),
        label("headerSummary", "Bitwarden…", size=11, colour="secondaryLabelColor", mono="digits"),
    ], spacing=3, region="left"),
    hstack([
        button("genBtn", LABELS["genBtn"][0], "⌘G", script("gen-open")),
        button("syncBtn", LABELS["syncBtn"][0], "⌘R", script("sync", is_async=True)),
        button("lockBtn", LABELS["lockBtn"][0], "⌘L", script("lock", is_async=True)),
    ], region="right"),
], region="top")

# ------------------------------------------------------------------ list pane

search_row = border([
    symbol("magnifyingglass", 14, box=15),
    {
        "constraints": {"region": "centre"},
        "id": "searchField", "type": "textfield", "text": "",
        "placeholder": "Search by name, username, site or folder",
        "textinsets": {"horizontal": 8, "vertical": 4},
        "events": [
            {"triggers": "changed", "action": {"type": "function", "src": "vaultList", "args": "filterdata"}},
            {"triggers": "actioned", "action": script("copy", "main", SEL, "close")},
        ],
    },
], region="top")

cell_root = {
    "id": "cBg", "type": "view", "layout": "border", "padding": 7, "spacing": 10,
    "cornerradius": 7, "cliptobounds": True,
    "components": [
        symbol("key.fill", 15, tint="systemBlueColor", id_="cIcon", box=20),
        vstack([
            label("cTitle", size=13, weight="semibold"),
            label("cSub", size=11, colour="secondaryLabelColor"),
        ], spacing=2, constraints={"region": "centre", "position": "centre", "stretch": "horizontal"}),
        vstack([
            label("cBadge", size=10, weight="semibold", align="right"),
            label("cMeta", size=10, colour="secondaryLabelColor", align="right"),
        ], spacing=3, constraints={"region": "right", "position": "centre", "size": {"width": 112}}),
    ],
}

vault_list = {
    "constraints": {"region": "centre"},
    "id": "vaultList", "type": "dataview", "spacing": 2,
    "placeholder": "No matching items",
    "cell": {
        "height": 44,
        "init": {"cBg.background": None, "cTitle.colour": "labelColor",
                 "cSub.colour": "secondaryLabelColor", "cMeta.colour": "secondaryLabelColor"},
        "selected": {"cBg.background": "alfredSelectedResultBackgroundColor",
                     "cTitle.colour": "alfredSelectedResultTextColor",
                     "cSub.colour": "alfredSelectedResultTextColor",
                     "cMeta.colour": "alfredSelectedResultTextColor"},
        "root": cell_root,
    },
    "events": [
        {"triggers": "changed", "action": script("select", SEL, is_async=True)},
        {"triggers": ["actioned", "doubleclicked"], "action": script("copy", "main", SEL, "close")},
    ],
    "data": {
        "type": "basic",
        "filter": {"type": "basic", "args": "match", "match": "{value:searchField.text}",
                   "matchmode": "wordmatchanyorder"},
        "src": [],
    },
}


def detail_row(n):
    return border([
        label(f"dLbl{n}", size=11, colour="secondaryLabelColor", region="left", width=78),
        label(f"dVal{n}", size=12, mono="digits", region="centre", trunc="truncatemiddle"),
        label(f"dKey{n}", size=11, weight="medium", colour="secondaryLabelColor",
              align="right", region="right", width=34),
    ], spacing=10, id=f"dRow{n}")


detail_card = vstack([
    border([
        symbol("key.fill", 16, tint="systemBlueColor", id_="dIcon", box=20),
        label("dTitle", "", size=13, weight="semibold", region="centre"),
        label("dMeta", "", size=11, colour="secondaryLabelColor", align="right",
              region="right", width=260),
    ], spacing=8),
    *[detail_row(n) for n in range(1, 5)],
], spacing=5, id="detailCard", padding=10, cornerradius=8,
    background="#8080800f", border={"width": 1, "colour": "#8080802a"})

footer = border([
    label("footerMsg", "", size=11, colour="secondaryLabelColor", region="centre"),
    hstack([
        label("revealHint", LABELS["revealHint"][0], size=11, colour="tertiaryLabelColor"),
        button("webBtn", LABELS["webBtn"][0], "⌘E", script("web", SEL)),
        button("pasteBtn", LABELS["pasteBtn"][0], "⌥↩", script("paste", SEL)),
        button("primaryBtn", "Copy password  ↩", None, script("copy", "main", SEL, "close")),
    ], region="right"),
], spacing=10)

list_body = border([
    search_row,
    vault_list,
    vstack([detail_card, footer], spacing=8, region="bottom"),
], spacing=8, region="centre", shortcuts=[
    {"shortcut": "↑", "action": {"type": "function", "src": "vaultList", "args": "selectup"}},
    {"shortcut": "↓", "action": {"type": "function", "src": "vaultList", "args": "selectdown"}},
    {"shortcut": "⌘U", "action": script("copy", "u", SEL)},
    {"shortcut": "⌘T", "action": script("copy", "t", SEL)},
    {"shortcut": "⌘O", "action": script("copy", "o", SEL)},
    {"shortcut": "⌘I", "action": script("reveal", SEL)},
    {"shortcut": "⌘S", "action": script("fav", SEL, is_async=True)},
    {"shortcut": "⌘F", "action": {"type": "json", "src": {"update": {"ids": {"searchField": {"focus": True}}}}}},
])

list_pane = border([header, list_body], spacing=10, id="listPane", hidden=True)

# ------------------------------------------------------------------ lock pane

unlock_action = script("unlock", "{value:rememberChk.checked}", is_async=True)
unlock_action["variables"] = {"bwui_secret": "{value:pwField.text}"}

lock_heading = border([
    symbol("lock.fill", 20, tint="controlAccentColor", id_="lockIcon", box=28),
    vstack([
        label("lockTitle", LABELS["lockTitle"][0], size=16, weight="semibold"),
        label("lockSub", "", size=11, colour="secondaryLabelColor", trunc="truncatemiddle"),
    ], spacing=2, constraints={"region": "centre", "stretch": "horizontal"}),
    hstack([
        button("touchBtn", LABELS["touchBtn"][0], "⌘↩", script("unlock-touchid", is_async=True),
               bordered=False, font={"size": 13, "weight": "semibold"}, contenttintcolour="#ffffff",
               constraints={"size": {"width": 150, "height": 30}}),
    ], region="right", id="touchAction", hidden=True, background="controlAccentColor",
       cornerradius=7, cliptobounds=True),
], spacing=10)

password_row = border([
    {
        "id": "pwField", "type": "passwordfield", "text": "",
        "placeholder": "Master password",
        "textinsets": {"horizontal": 10, "vertical": 6},
        "constraints": {"region": "centre"},
        "accessibility": {"label": "Master password"},
        "events": [{"triggers": "actioned", "action": unlock_action}],
    },
    button("unlockBtn", LABELS["unlockBtn"][0], action=unlock_action,
           constraints={"region": "right", "position": "centre", "size": {"width": 150}}),
], spacing=10)

lock_options = border([
    {"type": "view", "layout": "stack", "constraints": {"region": "centre"},
     "components": [
         {"id": "rememberChk", "type": "checkbox", "checked": False,
          "text": LABELS["rememberChk"][0], "font": {"size": 12}},
         border([button("forgetBtn", LABELS["forgetBtn"][0], action=script("forget-touchid"),
                        bordered=False, font={"size": 12}, contenttintcolour="secondaryLabelColor",
                        constraints={"region": "left", "position": "centre"})],
                id="forgetRow", hidden=True),
     ]},
    button("lockGenBtn", LABELS["lockGenBtn"][0], "⌘G", script("gen-open"), bordered=False,
           font={"size": 12}, contenttintcolour="secondaryLabelColor",
           constraints={"region": "right", "position": "centre"}),
], spacing=8)

lock_pane = border([
    vstack([lock_heading, password_row, lock_options], spacing=11, region="top"),
    label("lockMsg", size=12, colour="secondaryLabelColor", region="bottom", hidden=True),
], spacing=0, id="lockPane", hidden=True)

# ------------------------------------------------------------------ login / busy

login_pane = vstack([
    border([
        symbol("person.crop.circle.badge.exclamationmark", 20, tint="systemOrangeColor", box=24),
        label("loginTitle", "", size=16, weight="semibold", region="centre"),
    ], spacing=10),
    vstack([
        label("loginBody1", "", size=12, colour="secondaryLabelColor"),
        label("loginBody2", "", size=12, colour="secondaryLabelColor"),
    ], spacing=3),
    hstack([
        button("loginBtn", LABELS["loginBtn"][0], None, script("login-terminal")),
        button("recheckBtn", LABELS["recheckBtn"][0], None, script("recheck", is_async=True)),
    ]),
], spacing=12, id="loginPane", hidden=True)

busy_pane = border([
    symbol("shield.lefthalf.filled", 20, tint="controlAccentColor", box=24),
    label("busyLbl", "Bitwarden…", size=14, weight="medium",
          constraints={"region": "centre", "position": "centre", "stretch": "horizontal"}),
], spacing=10, id="busyPane")

# ------------------------------------------------------------------ document

doc = {
    "bundleid": "com.creamnuts.alfred.bitwarden",
    "variablesconfig": {
        "initialized": {"default": "0"},
        "bwui_secret": {"default": "", "scriptenv": True},
        "pane": {"default": "busy"},
        "sel": {"default": ""},
        **{k: {"src": "variable", "scriptenv": True} for k in (
            "bw_language", "bwport", "bw_path", "clipboard_secs", "autolock_mins",
            "lock_on_screen_lock", "sync_mins", "touchid")},
    },
    "pulse": {"src": RUN, "args": ["pulse", "{var:initialized}"],
              "now": True, "interval": 1, "intervalmode": "delay"},
    "window": {
        "title": "Bitwarden",
        "size": {"width": W, "height": H},
        "padding": 12,
        "root": {"id": "paneStack", "type": "view", "layout": "stack",
                 "components": [list_pane, lock_pane, login_pane, busy_pane]},
    },
}

out = pathlib.Path(__file__).resolve().parent.parent / "workflow" / "Vault.alfredui" / "ui.json"
out.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(f"wrote {out}")
