#!/usr/bin/env python3
"""A FAKE newer release for the launcher's updater, served on 127.0.0.1 only (scripts/checks/wine_smoke.sh, step
l_update). Never the internet, never GitHub.

  update_fake_release.py PROGRAM PORTFILE

PROGRAM is the launcher exe to pack (version 99.0.0, `overbright-99.0.0-windows-x86_64.zip`, one top folder with the
program and a marker file). Two releases are served: /good/releases (its SHA256SUMS is right) and /bad/releases (its
SHA256SUMS names another hash). The chosen port is written to PORTFILE once the server listens; the script runs until
it is stopped (SIGTERM). Every link in the lists points back to this server; the launcher accepts such links only in a
developer-harness build (crates/ob-launcher/src/launcher/update_check.rs)."""
import hashlib, http.server, io, json, signal, sys, zipfile

VERSION = "99.0.0"
TOP = f"overbright-{VERSION}-windows-x86_64"
NAME = TOP + ".zip"

program = open(sys.argv[1], "rb").read()
buf = io.BytesIO()
with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr(f"{TOP}/overbright.exe", program)
    z.writestr(f"{TOP}/NEW-VERSION.txt", VERSION + "\n")
ZIP = buf.getvalue()
SUM = hashlib.sha256(ZIP).hexdigest()


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        sys.stderr.write("fake-release: %s\n" % (a[0] % a[1:]))

    def reply(self, body, kind):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        base = f"http://127.0.0.1:{self.server.server_port}"
        which, _, rest = self.path.lstrip("/").partition("/")
        if which not in ("good", "bad"):
            self.send_error(404)
        elif rest.split("?")[0] == "releases":
            d = f"{base}/{which}/dl"
            doc = [{"tag_name": "v" + VERSION, "draft": False, "prerelease": False, "html_url": f"{base}/{which}/notes",
                    "assets": [{"name": NAME, "browser_download_url": f"{d}/{NAME}"},
                               {"name": "SHA256SUMS", "browser_download_url": f"{d}/SHA256SUMS"}]}]
            self.reply(json.dumps(doc).encode(), "application/json")
        elif rest == f"dl/{NAME}":
            self.reply(ZIP, "application/zip")
        elif rest == "dl/SHA256SUMS":
            h = SUM if which == "good" else "0" * 64
            self.reply(f"{h}  {NAME}\n".encode(), "text/plain")
        else:
            self.send_error(404)


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
signal.signal(signal.SIGTERM, lambda *a: (_ for _ in ()).throw(SystemExit(0)))
open(sys.argv[2], "w").write(str(srv.server_port))
try:
    srv.serve_forever()
except (KeyboardInterrupt, SystemExit):
    pass
