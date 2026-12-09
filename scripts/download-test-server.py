#!/usr/bin/env python3
"""Controlled loopback fixture for Lumen's installed download acceptance."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import argparse
import time


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/":
            body = b'''<!doctype html><meta charset="utf-8"><title>Download acceptance</title>
<style>body{font:18px sans-serif;margin:48px}a{display:block;margin:18px 0}</style>
<h1>Download acceptance</h1><a href="/download" download>Download 4 MiB test file</a>
<a href="/slow" download>Download slow 16 MiB cancellation test</a>
<a href="/broken" download>Download intentionally broken file</a>
<a href="/missing" download>Download missing test file</a>'''
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path in ("/download", "/slow"):
            length = (16 if self.path == "/slow" else 4) * 1024 * 1024
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Disposition", 'attachment; filename="lumen-download.bin"')
            self.send_header("Content-Length", str(length))
            self.end_headers()
            chunk = b"LUMEN-DOWNLOAD-ACCEPTANCE\n" * 512
            sent = 0
            while sent < length:
                part = chunk[: min(len(chunk), length - sent)]
                try:
                    self.wfile.write(part)
                    self.wfile.flush()
                except BrokenPipeError:
                    break
                sent += len(part)
                time.sleep(0.025)
            print(f"DOWNLOAD_SENT bytes={sent}", flush=True)
            return
        if self.path == "/broken":
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Disposition", 'attachment; filename="lumen-broken.bin"')
            self.send_header("Content-Length", str(4 * 1024 * 1024))
            self.end_headers()
            try:
                self.wfile.write(b"partial fixture payload")
                self.wfile.flush()
            except BrokenPipeError:
                pass
            self.close_connection = True
            print("DOWNLOAD_BROKEN sent=partial", flush=True)
            return
        self.send_error(404, "Controlled missing download")

    def log_message(self, fmt, *args):
        print("HTTP " + fmt % args, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8765)
    port = parser.parse_args().port
    print(f"DOWNLOAD_FIXTURE_READY http://127.0.0.1:{port}/", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
