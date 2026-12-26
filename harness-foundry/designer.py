#!/usr/bin/env python3
"""Loopback-only customer pilot: brief -> real design -> explicit approval -> source ZIP."""
import argparse
import hashlib
import hmac
import html
import io
import json
import os
import secrets
import subprocess
import tempfile
import zipfile
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import parse_qs
from generate import design, generate, validate, REGISTRY, UnsupportedRequirements

CSS = """
*{box-sizing:border-box}body{font:16px/1.55 system-ui,sans-serif;background:#f5f7fa;color:#182330;margin:0}
main{max-width:860px;margin:auto;padding:48px 22px}header{margin-bottom:36px}h1{font-size:36px;line-height:1.1;letter-spacing:-1px;margin:12px 0}
small,.muted{color:#526273}.brand{font-size:13px;letter-spacing:2px;font-weight:700;color:#176663}
section{background:white;padding:25px;border:1px solid #dbe2e8;border-radius:12px;margin-bottom:18px}
label{display:block;font-weight:650;margin:16px 0 6px}textarea,select{font:inherit;width:100%;border:1px solid #aab9c5;border-radius:6px;padding:10px;background:white}
textarea{min-height:120px}button{border:0;border-radius:7px;background:#176663;color:white;padding:11px 18px;font:inherit;font-weight:650;cursor:pointer;margin-top:18px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#f3f5f7;padding:16px;border-radius:6px;font-size:13px}
.notice{border-left:3px solid #b8822a;padding:10px 14px;background:#fff8ec}a{color:#176663}input[type=checkbox]{margin-right:8px}footer{font-size:13px;color:#526273}
"""
def esc(value):
    return html.escape(str(value), quote=True)

def page(body):
    return ("""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Harness Foundry | RASVAI</title><style>""" + CSS +
        """</style><main><header><div class="brand">RASVAI / HARNESS FOUNDRY</div><h1>Build your own AI harness.</h1><p>Describe the work. Review the proposed permissions. Own the generated source.</p><small>v0.1 candidate · local customer pilot · two supported capability profiles</small></header>""" +
        body + """<footer>Source generation is not runtime qualification. Read-only tools are not an OS sandbox. Use only non-sensitive test data.</footer></main></html>""").encode()

def source_archive(spec, ceiling, compile_local=False):
    validate(spec, ceiling)
    with tempfile.TemporaryDirectory(prefix="foundry-export-") as tmp:
        root = generate(spec, Path(tmp), ceiling)
        binary = None
        status = "Generated source only. Not compiled or qualified for this customer. Review dependency licenses and run acceptance tests before distribution.\n"
        if compile_local:
            env = {k: v for k, v in os.environ.items() if k in {
                "PATH", "HOME", "USERPROFILE", "SYSTEMROOT", "SystemRoot",
                "RUSTUP_HOME", "CARGO_HOME", "TEMP", "TMP", "TMPDIR", "LANG"}}
            target = Path(tmp) / "target"
            env["CARGO_TARGET_DIR"] = str(target)
            def cargo(*args):
                subprocess.run(["cargo", *args, "--manifest-path", str(root / "Cargo.toml")],
                    cwd=root, env=env, capture_output=True, check=True, timeout=600)
            cargo("generate-lockfile")
            cargo("test", "--locked")
            cargo("build", "--locked")
            binary = target / "debug" / (spec["name"] + (".exe" if os.name == "nt" else ""))
            result = subprocess.check_output([str(binary), "--describe"], cwd=root, env=env, timeout=15, text=True)
            if json.loads(result) != json.loads((root / "spec.json").read_text()):
                raise RuntimeError("embedded manifest mismatch")
            status = "Local debug build, generated contract unit tests and embedded manifest check passed. Customer task runtime, redistribution and production security have not been qualified.\n"
        out = io.BytesIO()
        with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for p in sorted(root.rglob("*")):
                if p.is_file():
                    z.write(p, root.name + "/" + str(p.relative_to(root)))
            if binary:
                z.write(binary, root.name + "/bin/" + binary.name)
                z.writestr(root.name + "/SHA256SUMS", hashlib.sha256(binary.read_bytes()).hexdigest() + "  bin/" + binary.name + "\n")
            z.writestr(root.name + "/DELIVERY_STATUS.txt", status)
        return out.getvalue()

class Designer(HTTPServer):
    def __init__(self, addr):
        super().__init__(addr, Handler)
        self.token = secrets.token_urlsafe(32)
        self.pending = {}

class Handler(BaseHTTPRequestHandler):
    def send_body(self, status, payload, kind="text/html; charset=utf-8", filename=None):
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'")
        if filename:
            self.send_header("Content-Disposition", 'attachment; filename="' + filename + '"')
        self.end_headers()
        self.wfile.write(payload)

    def local_host(self):
        return self.headers.get("Host", "") in {"127.0.0.1:" + str(self.server.server_port), "localhost:" + str(self.server.server_port)}

    def hidden(self):
        return '<input type="hidden" name="csrf" value="' + esc(self.server.token) + '">'

    def do_GET(self):
        if not self.local_host():
            return self.send_body(403, b"Invalid host", "text/plain")
        if self.path != "/":
            return self.send_body(404, b"Not found", "text/plain")
        self.send_body(200, page('<section><h2>01 / Requirements</h2><form method="post" action="/design">' +
            self.hidden() + '<label for="brief">What should your harness do?</label><textarea id="brief" name="brief" required maxlength="4000" placeholder="Review a Rust repository and report source-backed risks without changing files."></textarea><label for="ceiling">Maximum permitted capability</label><select id="ceiling" name="ceiling"><option value="none">Text only — no tools</option><option value="read-only">Read-only workspace inspection</option></select><p class="muted">The model can select less access, never more. Provider: ' +
            esc(os.environ.get("FOUNDRY_PROVIDER", "ollama")) +
            '. Hosted providers receive the brief; use approved non-sensitive requirements only.</p><button>Design harness</button></form></section>'))

    def do_POST(self):
        if not self.local_host():
            return self.send_body(403, b"Invalid host", "text/plain")
        origin = self.headers.get("Origin")
        if origin and origin != "http://" + self.headers.get("Host", ""):
            return self.send_body(403, b"Invalid origin", "text/plain")
        try:
            n = int(self.headers.get("Content-Length", "0"))
            if not 0 < n <= 32000:
                raise ValueError("invalid form size")
            if self.headers.get_content_type() != "application/x-www-form-urlencoded":
                raise ValueError("invalid content type")
            values = parse_qs(self.rfile.read(n).decode("utf-8"), max_num_fields=8, strict_parsing=True)
            if any(len(v) != 1 for v in values.values()):
                raise ValueError("duplicate field")
            form = {k: v[0] for k, v in values.items()}
            if not hmac.compare_digest(form.get("csrf", ""), self.server.token):
                return self.send_body(403, b"Invalid request token", "text/plain")
            if self.path == "/design":
                self.server.pending.clear()
                ceiling = form.get("ceiling", "none")
                if ceiling not in REGISTRY:
                    raise ValueError("invalid capability ceiling")
                spec = design(form.get("brief", ""), ceiling)
                validate(spec, ceiling)
                approval = secrets.token_urlsafe(24)
                self.server.pending.clear()
                self.server.pending[approval] = (spec, ceiling)
                self.send_body(200, page('<section><h2>02 / Review design</h2><p>Selected capability: <strong>' +
                    esc(spec["capability"]) + '</strong> · model: ' + esc(spec["model"]) +
                    '</p><pre>' + esc(json.dumps(spec, indent=2, ensure_ascii=False)) +
                    '</pre><p class="notice">This is a proposed design. It has not been compiled or runtime-tested.</p><form method="post" action="/export">' +
                    self.hidden() + '<input type="hidden" name="approval" value="' + esc(approval) +
                    '"><label><input type="checkbox" name="approved" value="yes" required>I approve these instructions and tool permissions.</label><label><input type="checkbox" name="compile" value="yes">Also compile and smoke-test locally (requires Rust, network for dependencies and local disk space).</label><button>Generate package</button></form><p><a href="/">Start again</a></p></section>'))
            elif self.path == "/export":
                approval = form.get("approval", "")
                if form.get("approved") != "yes" or approval not in self.server.pending:
                    return self.send_body(403, b"Explicit approval required", "text/plain")
                spec, ceiling = self.server.pending.pop(approval)
                compile_local = form.get("compile") == "yes"
                payload = source_archive(spec, ceiling, compile_local)
                self.send_body(200, payload, "application/zip", spec["name"] + ("-local-build.zip" if compile_local else "-source.zip"))
            else:
                self.send_body(404, b"Not found", "text/plain")
        except UnsupportedRequirements as exc:
            self.send_body(422, page('<section><h2>Requirements outside the pilot</h2><p class="notice">' + esc(str(exc)) + '</p><p>No design or approval token has been issued. Only supplied-text analysis and read-only workspace inspection are available.</p><a href="/">Revise requirements</a></section>'))
        except Exception as exc:
            # Do not expose provider credentials, request bodies or traceback in browser.
            self.send_body(400, page('<section><h2>Request unsuccessful</h2><p>' +
                esc("Design or export failed: " + type(exc).__name__) + '</p><p>Check local provider configuration or try a shorter brief.</p><a href="/">Return to designer</a></section>'))

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--port", type=int, default=8765)
    args = p.parse_args()
    os.environ.setdefault("FOUNDRY_PROVIDER", "ollama")
    with Designer(("127.0.0.1", args.port)) as server:
        print("Harness Foundry: http://127.0.0.1:" + str(server.server_port), flush=True)
        server.serve_forever()
