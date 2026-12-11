#!/usr/bin/env python3
"""Exercise installed Settings through gtk-launch with an isolated profile."""
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
PAGE = (ROOT / 'fixtures/page-a.html').as_uri()


def wait_until(check, label, seconds=15):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        result = check()
        if result:
            return result
        time.sleep(.1)
    raise AssertionError(f'timed out waiting for {label}')


def run_case(tab_count, minimal_chrome):
    home = Path(tempfile.mkdtemp(prefix=f'lumen-settings-{tab_count}-'))
    state = home / '.local/state/lumen-browser/lumen-browser-state.json'
    state.parent.mkdir(parents=True)
    tabs = [{'id': n + 1, 'title': f'Page {n + 1}', 'url': PAGE,
             'scroll_y': 0, 'form_state': ''} for n in range(tab_count)]
    state.write_text(json.dumps({'session': {'active': 0, 'next_id': tab_count + 1,
                                             'tabs': tabs}, 'preferences': {
        'layout': 'vertical', 'sidebar_side': 'left', 'sidebar_width': 180,
        'sidebar_collapsed_width': 36, 'sidebar_collapsed': True,
        'sidebar_hover': True, 'transparency': True,
        'minimal_chrome': minimal_chrome}}))
    env = os.environ.copy()
    env.update(HOME=str(home), XDG_CONFIG_HOME=str(home / 'config'),
               XDG_DATA_HOME=str(home / 'data'),
               XDG_DATA_DIRS=str(Path.home() / '.local/share') + ':/usr/local/share:/usr/share',
               LUMEN_LAYOUT_PROBE=str(home / 'bounds.json'), RUST_BACKTRACE='1')
    log_path = home / 'launcher.log'
    with log_path.open('w') as log:
        launcher = subprocess.Popen(['gtk-launch', 'lumen-browser'], env=env,
                                    stdout=log, stderr=subprocess.STDOUT)
        pid = None
        try:
            def app_client():
                for client in json.loads(subprocess.check_output(['hyprctl', 'clients', '-j'])):
                    candidate = client.get('pid')
                    if not candidate:
                        continue
                    try:
                        environment = Path(f'/proc/{candidate}/environ').read_bytes()
                    except OSError:
                        continue
                    if b'HOME=' + str(home).encode() + b'\0' in environment:
                        return client
                return None

            client = wait_until(app_client, 'launcher browser')
            pid = client['pid']
            wait_until(lambda: (home / 'bounds.dom0').exists(), 'toolbar readiness')
            subprocess.check_call(['hyprctl', 'repl',
                f'hl.dispatch(hl.dsp.focus({{window="address:{client["address"]}"}}))'])
            command_file = home / 'bounds.command'

            def visible():
                if not Path(f'/proc/{pid}').exists():
                    raise AssertionError(f'browser exited: {log_path.read_text()[-3000:]}')
                try:
                    bounds = json.loads((home / 'bounds.json').read_text())
                    return next(item['visible'] and item['width'] > 100
                                for item in bounds if item['name'] == 'lumen-settings-host')
                except (FileNotFoundError, ValueError, StopIteration):
                    return False

            def assert_address():
                dom = json.loads((home / 'bounds.dom0').read_text())
                assert dom['address'] == PAGE, dom

            # Open the real native popover, then activate its third action.
            command_file.write_text('{"type":"openMenu"}')
            time.sleep(.5)
            subprocess.check_call(['wtype', '-k', 'Down', '-k', 'Down', '-k', 'Return'])
            wait_until(visible, 'Settings from menu')
            assert_address()
            for cycle in range(5):
                command_file.write_text('{"type":"closeSettings"}')
                wait_until(lambda: not visible(), f'close {cycle}')
                command_file.write_text('{"type":"openSettings"}')
                wait_until(visible, f'open {cycle}')
                assert_address()
            assert Path(f'/proc/{pid}').exists()
            saved_tabs = json.loads(state.read_text())['session']['tabs']
            assert len(saved_tabs) == tab_count and all(tab['url'] == PAGE for tab in saved_tabs)
            text = log_path.read_text()
            assert 'panicked at' not in text and 'fatal error' not in text.lower(), text[-3000:]
            print(f'PASS: {tab_count} tab(s), minimal_chrome={minimal_chrome}, '
                  f'menu and 5 command cycles, pid {pid}')
        finally:
            if pid and Path(f'/proc/{pid}').exists():
                os.kill(pid, signal.SIGTERM)
            launcher.wait(timeout=5)
            print(f'evidence: {home}')


for minimal_chrome in (False, True):
    for count in (1, 3):
        run_case(count, minimal_chrome)
