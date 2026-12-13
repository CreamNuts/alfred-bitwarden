#!/usr/bin/env python3
"""Fake `bw serve` for development/tests. Fake data only.

    python3 tests/stub_serve.py 18087
    BWUI_API=http://127.0.0.1:18087 ./target/debug/bwui pulse 0
"""
import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse

PASSWORD = "correct horse"
STATE = {"status": "locked", "lastSync": "2026-12-10T07:00:00.000Z"}
FOLDERS = [{"id": "f-dev", "name": "Dev"}, {"id": "f-fin", "name": "금융"}]
ITEMS = [
    {"id": "i-github", "type": 1, "name": "GitHub", "favorite": True, "folderId": "f-dev", "reprompt": 0,
     "login": {"username": "alice", "password": "gh-secret", "totp": "otpauth://totp/GitHub:alice?secret=JBSWY3DPEHPK3PXP",
               "uris": [{"uri": "https://github.com/login"}]}},
    {"id": "i-google", "type": 1, "name": "Google", "favorite": False, "folderId": None, "reprompt": 0,
     "login": {"username": "alice@example.com", "password": "g-secret", "totp": None,
               "uris": [{"uri": "https://accounts.google.com"}, {"uri": "https://mail.google.com"}]}},
    {"id": "i-bank", "type": 1, "name": "은행", "favorite": False, "folderId": "f-fin", "reprompt": 1,
     "login": {"username": "kim", "password": "bank-secret", "totp": None, "uris": [{"uri": "https://bank.example.co.kr"}]}},
    {"id": "i-visa", "type": 3, "name": "Visa 카드", "favorite": False, "folderId": "f-fin", "reprompt": 0,
     "card": {"cardholderName": "ALICE KIM", "brand": "Visa", "number": "4111 1111 1111 1234",
              "expMonth": "4", "expYear": "2029", "code": "123"}},
    {"id": "i-id", "type": 4, "name": "내 신원", "favorite": False, "folderId": None, "reprompt": 0,
     "identity": {"firstName": "Alice", "lastName": "Kim", "email": "alice@example.com", "phone": "010-0000-0000",
                  "address1": "1 Example St", "city": "Seoul"}},
    {"id": "i-note", "type": 2, "name": "Wi-Fi", "favorite": False, "folderId": None, "reprompt": 0,
     "notes": "SSID: Home\npassword: hunter2\nrouter: 192.0.2.1"},
    {"id": "i-trash", "type": 1, "name": "Deleted", "deletedDate": "2026-01-01T00:00:00Z", "login": {}},
]


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, obj, code=200):
        body = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def body(self):
        n = int(self.headers.get("Content-Length") or 0)
        return json.loads(self.rfile.read(n) or b"{}")

    def locked(self):
        if STATE["status"] != "unlocked":
            self.send({"success": False, "message": "Vault is locked."}, 400)
            return True
        return False

    def do_GET(self):
        p = urlparse(self.path).path
        if p == "/status":
            return self.send({"success": True, "data": {"object": "template", "template": {
                "serverUrl": "https://vault.example.com", "lastSync": STATE["lastSync"],
                "userEmail": "alice@example.com", "userId": "u1", "status": STATE["status"]}}})
        if p.startswith("/generate"):
            return self.send({"success": True, "data": {"object": "string", "data": "Correct-Horse-Battery-Staple1"}})
        if self.locked():
            return
        if p == "/list/object/items":
            return self.send({"success": True, "data": {"object": "list", "data": ITEMS}})
        if p == "/list/object/folders":
            return self.send({"success": True, "data": {"object": "list", "data": FOLDERS + [{"id": None, "name": "No Folder"}]}})
        if p.startswith("/object/item/"):
            iid = p.rsplit("/", 1)[1]
            for it in ITEMS:
                if it["id"] == iid:
                    return self.send({"success": True, "data": it})
            return self.send({"success": False, "message": "Not found."}, 404)
        if p.startswith("/object/totp/"):
            code = f"{int(time.time() // 30) % 1000000:06d}"
            return self.send({"success": True, "data": {"object": "string", "data": code}})
        self.send({"success": False, "message": "unknown"}, 404)

    def do_POST(self):
        p = urlparse(self.path).path
        if p == "/unlock":
            if self.body().get("password") == PASSWORD:
                STATE["status"] = "unlocked"
                return self.send({"success": True, "data": {"title": "Your vault is now unlocked!", "raw": "sess"}})
            return self.send({"success": False, "message": "Invalid master password."})
        if p == "/lock":
            STATE["status"] = "locked"
            return self.send({"success": True, "data": {"title": "Your vault is locked."}})
        if p == "/sync":
            if self.locked():
                return
            STATE["lastSync"] = time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime())
            return self.send({"success": True, "data": {"title": "Syncing complete."}})
        self.send({"success": False}, 404)

    def do_PUT(self):
        p = urlparse(self.path).path
        if self.locked():
            return
        if p.startswith("/object/item/"):
            new = self.body()
            for i, it in enumerate(ITEMS):
                if it["id"] == new.get("id"):
                    ITEMS[i] = new
                    return self.send({"success": True, "data": new})
        self.send({"success": False}, 404)


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1] if len(sys.argv) > 1 else 18087)), H).serve_forever()
