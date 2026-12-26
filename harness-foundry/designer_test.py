#!/usr/bin/env python3
"""Verify local designer approval boundaries; live mode uses real Ollama."""
import argparse
import io
import json
import os
import re
import threading
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from designer import Designer, source_archive
from generate import PROFILES

def request(base, path, values=None, headers=None):
    data = None if values is None else urllib.parse.urlencode(values).encode()
    req = urllib.request.Request(base + path, data=data, headers=headers or {})
    try:
        with urllib.request.urlopen(req, timeout=1800) as res:
            return res.status, res.headers, res.read()
    except urllib.error.HTTPError as e:
        return e.code, e.headers, e.read()

def hidden(body, key):
    match = re.search(r'name="' + key + r'" value="([^"]+)"', body.decode())
    assert match, "missing form field " + key
    return match.group(1)

def inspect_archive(blob, built):
    with zipfile.ZipFile(io.BytesIO(blob)) as z:
        names = z.namelist()
        spec_name = next(n for n in names if n.endswith("/spec.json"))
        spec = json.loads(z.read(spec_name))
        assert spec["capability"] in ("none", "read-only")
        root = spec["name"] + "/"
        assert root + "src/main.rs" in names
        status = z.read(root + "DELIVERY_STATUS.txt").decode()
        if built:
            assert "Local debug build" in status
            assert root + "Cargo.lock" in names
            binary = next(n for n in names if n.startswith(root + "bin/"))
            import hashlib
            assert hashlib.sha256(z.read(binary)).hexdigest() in z.read(root + "SHA256SUMS").decode()
        else:
            assert "Generated source only" in status
            assert not any(n.startswith(root + "bin/") for n in names)
        assert all(n.startswith(root) and ".." not in n.split("/") for n in names)
        return spec

def main(live, compile_local):
    assert inspect_archive(source_archive(PROFILES[1], "none"), False)["capability"] == "none"
    try:
        source_archive(PROFILES[0], "none")
    except ValueError:
        pass
    else:
        raise AssertionError("permission escalation was accepted")
    with Designer(("127.0.0.1", 0)) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = "http://127.0.0.1:" + str(server.server_port)
        try:
            code, headers, body = request(base, "/")
            assert code == 200 and "no-store" in headers["Cache-Control"]
            csrf = hidden(body, "csrf")
            assert request(base, "/design", {"brief": "Test", "ceiling": "none", "csrf": "bad"})[0] == 403
            assert request(base, "/design", {"brief": "Test", "ceiling": "none", "csrf": csrf}, {"Origin": "https://example.invalid"})[0] == 403
            assert request(base, "/export", {"csrf": csrf, "approval": "invalid", "approved": "yes"})[0] == 403
            blocked = {"csrf": csrf, "ceiling": "read-only", "brief": "Delete outdated records and send emails."}
            code, _, body = request(base, "/design", blocked)
            assert code == 422 and b"Requirements outside the pilot" in body and b'name="approval"' not in body
            if live:
                code, _, body = request(base, "/design", {"csrf": csrf, "ceiling": "none",
                    "brief": "Create a text-only analyst for supplied business notes. Never inspect workspace files."})
                assert code == 200, "live design failed"
                approval = hidden(body, "approval")
                assert request(base, "/export", {"csrf": csrf, "approval": approval})[0] == 403
                fields = {"csrf": csrf, "approval": approval, "approved": "yes"}
                if compile_local:
                    fields["compile"] = "yes"
                code, headers, blob = request(base, "/export", fields)
                assert code == 200 and headers.get_content_type() == "application/zip"
                spec = inspect_archive(blob, compile_local)
                assert spec["capability"] == "none"
                assert request(base, "/export", fields)[0] == 403
                assert request(base, "/design", blocked)[0] == 422
                print("DESIGNER_LIVE_PASS: real design, explicit approval, one-time export, archive verification; local_build=" + str(compile_local), flush=True)
            else:
                print("DESIGNER_OFFLINE_PASS: source archive, permission ceiling, CSRF, origin and approval checks", flush=True)
        finally:
            server.shutdown()
            thread.join(timeout=5)

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--live", action="store_true")
    p.add_argument("--compile", action="store_true")
    a = p.parse_args()
    if a.compile and not a.live:
        p.error("--compile requires --live")
    os.environ.setdefault("FOUNDRY_PROVIDER", "ollama")
    main(a.live, a.compile)
