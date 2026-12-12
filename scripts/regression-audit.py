#!/usr/bin/env python3
"""Run matched Lumen smoke, screenshot, and process measurements in headless Sway.

No installed launcher or browser profile is used. The harness owns a private
Wayland socket, D-Bus session, temporary XDG roots, app processes, and output.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import select
import shutil
import statistics
import subprocess
import tempfile
import time


BASELINE = "f082143ef5a3062fdb22150a6187dea0556c2c8b"
CURRENT = "a53d36d99f28a555a3f8c7cd8c853d749f1428aa"


def run(command: list[str], *, env: dict[str, str], timeout: int = 30, cwd: Path | None = None) -> str:
    result = subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f"{command!r} failed ({result.returncode}): {result.stderr[-3000:]}")
    return result.stdout


def wait_for(check, label: str, seconds: float = 20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        value = check()
        if value:
            return value
        time.sleep(0.05)
    raise TimeoutError(f"timed out waiting for {label}")


def process_tree(root_pid: int) -> list[int]:
    children: dict[int, list[int]] = {}
    for item in Path("/proc").iterdir():
        if not item.name.isdigit():
            continue
        try:
            stat = (item / "stat").read_text()
            fields = stat[stat.rfind(")") + 2 :].split()
            children.setdefault(int(fields[1]), []).append(int(item.name))
        except (OSError, ValueError, IndexError):
            continue
    result, pending = [], [root_pid]
    while pending:
        pid = pending.pop()
        result.append(pid)
        pending.extend(children.get(pid, []))
    return result


def process_sample(root_pid: int, duration: float = 1) -> dict[str, float | int]:
    ticks = os.sysconf("SC_CLK_TCK")

    def collect():
        pids = process_tree(root_pid)
        pss_kib, cpu_ticks = 0, 0
        for pid in pids:
            try:
                fields = Path(f"/proc/{pid}/stat").read_text()
                fields = fields[fields.rfind(")") + 2 :].split()
                cpu_ticks += int(fields[11]) + int(fields[12])
            except (OSError, ValueError, IndexError):
                pass
            try:
                pss_kib += int(next(line.split()[1] for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines() if line.startswith("Pss:")))
            except (OSError, ValueError, StopIteration):
                pass
        return len(pids), pss_kib, cpu_ticks

    first = collect()
    time.sleep(duration)
    second = collect()
    return {
        "processes": second[0],
        "pss_mib": round(second[1] / 1024, 2),
        "cpu_percent": round(max(0, second[2] - first[2]) / ticks / duration * 100, 2),
    }


def sample_summary(samples: list[dict], key: str) -> dict[str, float | int]:
    values = [sample[key] for sample in samples]
    return {"median": statistics.median(values), "min": min(values), "max": max(values)}


def repeated_sample(root_pid: int, count: int = 3) -> dict:
    samples = [process_sample(root_pid) for _ in range(count)]
    result = {"runs": samples}
    for key in ("pss_mib", "cpu_percent", "processes"):
        result[key] = sample_summary(samples, key)
    return result


def app_window(tree: dict, pid: int):
    if tree.get("pid") == pid and tree.get("app_id") == "lumen-browser":
        return tree
    for key in ("nodes", "floating_nodes"):
        for child in tree.get(key, []):
            found = app_window(child, pid)
            if found:
                return found
    return None


class Audit:
    def __init__(self, runtime: Path, sway_socket: Path, bus_address: str):
        self.command_id = 0
        self.env = os.environ.copy()
        self.env.pop("WAYLAND_DISPLAY", None)
        self.env.pop("SWAYSOCK", None)
        self.env.pop("DBUS_SESSION_BUS_ADDRESS", None)
        self.env["XDG_RUNTIME_DIR"] = str(runtime)
        self.env["WAYLAND_DISPLAY"] = next(p.name for p in runtime.glob("wayland-*") if not p.name.endswith(".lock"))
        self.env["SWAYSOCK"] = str(sway_socket)
        self.env["DBUS_SESSION_BUS_ADDRESS"] = bus_address
        self.env["GDK_BACKEND"] = "wayland"

    def sway(self, command: str) -> None:
        run(["swaymsg", "-t", "command", command], env=self.env)

    def tree(self) -> dict:
        return json.loads(run(["swaymsg", "-t", "get_tree", "-r"], env=self.env))

    def state(self, home: Path) -> dict:
        path = home / ".local/state/lumen-browser/lumen-browser-state.json"
        return json.loads(path.read_text()) if path.is_file() else {}

    def wait_tabs(self, home: Path, count: int, seconds: float = 15) -> dict:
        def check():
            state = self.state(home)
            return state if len(state.get("session", {}).get("tabs", [])) == count else None
        try:
            return wait_for(check, f"{count} persisted tab(s)", seconds)
        except TimeoutError as error:
            actual = len(self.state(home).get("session", {}).get("tabs", []))
            raise TimeoutError(f"{error}; observed {actual}") from error

    def command(self, home: Path, value: dict) -> None:
        self.command_id += 1
        value["audit"] = self.command_id
        (home / "bounds.command").write_text(json.dumps(value))

    def snapshot(self, pid: int, path: Path) -> Path:
        wait_for(lambda: app_window(self.tree(), pid), "visible browser window")
        run(["grim", str(path)], env=self.env)
        return path


def build_worktree(worktree: Path) -> None:
    env = os.environ.copy()
    run(["bun", "install", "--frozen-lockfile"], env=env, timeout=120, cwd=worktree / "ui")
    run(["bun", "run", "build"], env=env, timeout=180, cwd=worktree / "ui")
    run(["cargo", "build", "--release", "--locked"], env=env, timeout=600, cwd=worktree)


def run_revision(audit: Audit, label: str, worktree: Path, output: Path) -> dict:
    binary = worktree / "target/release/lumen-browser"
    if not binary.is_file():
        raise FileNotFoundError(f"release binary missing: {binary}; pass --build to create it")
    home = Path(tempfile.mkdtemp(prefix=f".profile-{label}-", dir=output))
    for directory in ("config", "cache", "data", "tmp"):
        (home / directory).mkdir()
    env = audit.env.copy()
    env.update(
        HOME=str(home),
        XDG_CONFIG_HOME=str(home / "config"),
        XDG_CACHE_HOME=str(home / "cache"),
        XDG_DATA_HOME=str(home / "data"),
        TMPDIR=str(home / "tmp"),
        LUMEN_WINDOW_SIZE="1100x760",
        LUMEN_LAYOUT_PROBE=str(home / "bounds.json"),
        LUMEN_TRACE_POINTER="1",
    )
    log_path = output / f"{label}.log"
    started = time.monotonic()
    with log_path.open("w") as log:
        process = subprocess.Popen(
            [str(binary), "--profile", "--local-fixtures", "--react-native"],
            cwd=worktree,
            env=env,
            stdout=log,
            stderr=subprocess.STDOUT,
        )
        succeeded = False
        try:
            node = wait_for(lambda: app_window(audit.tree(), process.pid), "startup window", 30)
            startup_seconds = time.monotonic() - started
            state = audit.wait_tabs(home, 1)
            assert state["session"]["tabs"][0]["url"].startswith("file://")
            wait_for(lambda: (home / "bounds.dom0").is_file(), "toolbar DOM probe")
            time.sleep(1)
            audit.snapshot(process.pid, output / f"{label}-startup.png")
            for width, height in ((900, 680), (1100, 760)):
                audit.sway(f'[pid="{process.pid}"] resize set width {width} px height {height} px')
                wait_for(
                    lambda: (window := app_window(audit.tree(), process.pid))
                    and window["rect"]["width"] == width
                    and window["rect"]["height"] == height,
                    f"window resize to {width}x{height}",
                )
                wait_for(
                    lambda: (bounds := json.loads((home / "bounds.json").read_text()))
                    and bounds[0]["width"] == width
                    and bounds[0]["height"] == height,
                    f"GTK geometry at {width}x{height}",
                )
            measurements = {"startup_window_seconds": round(startup_seconds, 3), "tabs": {}}

            # Reopen the same single-tab profile once to record a warm start.
            cold_pids = process_tree(process.pid)
            audit.sway(f'[pid="{process.pid}"] kill')
            process.wait(timeout=15)
            wait_for(lambda: all(not Path(f"/proc/{pid}").exists() for pid in cold_pids), "cold process cleanup", 15)
            warm_started = time.monotonic()
            with log_path.open("a") as log:
                process = subprocess.Popen(
                    [str(binary), "--profile", "--local-fixtures", "--react-native"],
                    cwd=worktree,
                    env=env,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                )
                wait_for(lambda: app_window(audit.tree(), process.pid), "warm startup window", 30)
                audit.wait_tabs(home, 1)
                measurements["warm_startup_seconds"] = round(time.monotonic() - warm_started, 3)

            idle_fixture = (worktree / "fixtures/page-c.html").resolve().as_uri()
            audit.command(home, {"type": "navigate", "url": idle_fixture})
            wait_for(
                lambda: any(tab["url"] == idle_fixture for tab in audit.state(home).get("session", {}).get("tabs", [])),
                "navigation to static CPU fixture",
            )
            time.sleep(2)
            measurements["tabs"]["1"] = repeated_sample(process.pid)

            # Drive the same typed shell commands used by React through the
            # opt-in native acceptance probe; synthetic key injection is not
            # reliable in this headless compositor.
            fixture = (worktree / "fixtures/page-b.html").resolve().as_uri()
            audit.command(home, {"type": "navigate", "url": fixture})
            wait_for(
                lambda: any(tab["url"] == fixture for tab in audit.state(home).get("session", {}).get("tabs", [])),
                "shell navigation to page B",
            )
            time.sleep(1)
            audit.snapshot(process.pid, output / f"{label}-navigation.png")

            for page, filename in (("openPrivacy", "privacy"), ("openHistory", "history"),
                                   ("openBookmarks", "bookmarks"), ("openDownloads", "downloads")):
                audit.command(home, {"type": page})
                time.sleep(0.5)
                audit.snapshot(process.pid, output / f"{label}-{filename}.png")

            # Tab create/close/reopen and persisted closed-tab metadata.
            audit.command(home, {"type": "createTab", "url": fixture})
            state = audit.wait_tabs(home, 2)
            closed_id = state["session"]["tabs"][-1]["id"]
            audit.command(home, {"type": "closeTab", "id": closed_id})
            state = wait_for(
                lambda: (s if len(s.get("session", {}).get("tabs", [])) == 1 and len(s.get("recently_closed", [])) == 1 else None)
                if (s := audit.state(home)) else None,
                "closed-tab persistence",
            )
            audit.command(home, {"type": "restoreClosedTab"})
            state = audit.wait_tabs(home, 2)
            assert not state.get("recently_closed"), state

            # Settings page and preference persistence are driven through the
            # same trusted-shell probe command used by existing acceptance code.
            command_path = home / "bounds.command"
            command_path.write_text(json.dumps({"type": "openSettings"}))
            bounds_path = home / "bounds.json"
            def settings_visible():
                try:
                    return any(item["name"] == "lumen-settings-host" and item["visible"] and item["width"] > 100 for item in json.loads(bounds_path.read_text()))
                except (OSError, ValueError, KeyError):
                    return False
            wait_for(settings_visible, "Settings panel")
            time.sleep(0.5)
            audit.snapshot(process.pid, output / f"{label}-settings.png")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "theme", "value": "dark"}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("theme") == "dark", "dark-theme persistence")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "sidebarCollapsed", "value": True}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("sidebar_collapsed") is True, "sidebar preference persistence")
            def sidebar_width():
                try:
                    return next(item["width"] for item in json.loads(bounds_path.read_text()) if item["name"] == "lumen-sidebar-host")
                except (OSError, ValueError, KeyError, StopIteration):
                    return None
            wait_for(lambda: sidebar_width() == 36, "collapsed sidebar geometry")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "sidebarCollapsed", "value": False}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("sidebar_collapsed") is False, "expanded sidebar preference")
            wait_for(lambda: sidebar_width() == 240, "expanded sidebar geometry")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "sidebarWidth", "value": 180}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("sidebar_width") == 180, "sidebar width persistence")
            wait_for(lambda: sidebar_width() == 180, "custom sidebar geometry")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "sidebarWidth", "value": 240}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("sidebar_width") == 240, "sidebar width restore")
            command_path.write_text(json.dumps({"type": "setPreference", "key": "theme", "value": "system"}))
            wait_for(lambda: audit.state(home).get("preferences", {}).get("theme") == "system", "theme restoration")

            # Exercise pin/group metadata using persisted tab IDs.
            first_id = audit.state(home)["session"]["tabs"][0]["id"]
            audit.command(home, {"type": "togglePinned", "id": first_id})
            wait_for(lambda: audit.state(home)["session"]["tabs"][0].get("pinned") is True, "tab pin persistence")
            audit.command(home, {"type": "setTabGroup", "id": first_id, "name": "Audit"})
            wait_for(lambda: audit.state(home)["session"]["tabs"][0].get("group") == "Audit", "tab group persistence")
            audit.command(home, {"type": "importBookmarks", "items": [
                {"title": "Audit fixture", "url": fixture, "added_at": 1},
            ]})
            wait_for(lambda: any(item["url"] == fixture for item in audit.state(home).get("bookmarks", [])), "bookmark import")
            audit.command(home, {"type": "removeBookmark", "url": fixture})
            wait_for(lambda: not audit.state(home).get("bookmarks"), "bookmark removal")
            audit.command(home, {"type": "saveNamedSession", "name": "Audit"})
            wait_for(lambda: len(audit.state(home).get("named_sessions", [])) == 1, "named session save")
            audit.command(home, {"type": "deleteNamedSession", "name": "Audit"})
            wait_for(lambda: not audit.state(home).get("named_sessions"), "named session deletion")

            for count in (2, 5, 10, 20):
                print(f"{label}: building {count}-tab sample", flush=True)
                current = len(audit.state(home)["session"]["tabs"])
                while current > count:
                    tab_id = audit.state(home)["session"]["tabs"][-1]["id"]
                    audit.command(home, {"type": "closeTab", "id": tab_id})
                    current -= 1
                    audit.wait_tabs(home, current, 20)
                while current < count:
                    audit.command(home, {"type": "createTab", "url": idle_fixture})
                    current += 1
                    audit.wait_tabs(home, current, 20)
                audit.wait_tabs(home, count, 30)
                time.sleep(2)
                measurements["tabs"][str(count)] = repeated_sample(process.pid)

            last_id = audit.state(home)["session"]["tabs"][-1]["id"]
            switch_ids = [audit.state(home)["session"]["tabs"][0]["id"], last_id] * 5
            switch_samples = []
            for target_id in switch_ids:
                started = time.monotonic()
                audit.command(home, {"type": "activateTab", "id": target_id})
                wait_for(
                    lambda: (state := audit.state(home))
                    and state["session"]["tabs"][state["session"]["active"]]["id"] == target_id,
                    f"tab activation {target_id}",
                )
                switch_samples.append(round((time.monotonic() - started) * 1000, 2))
            measurements["tab_switch_persist_ms"] = switch_samples
            close_started = time.monotonic()
            audit.command(home, {"type": "closeTab", "id": last_id})
            audit.wait_tabs(home, 19)
            measurements["tab_close_persist_ms"] = round((time.monotonic() - close_started) * 1000, 2)
            time.sleep(1)
            measurements["after_close_19_tabs"] = repeated_sample(process.pid)

            # Normal window close must persist tabs and shut down this process.
            close_started = time.monotonic()
            owned_pids = process_tree(process.pid)
            audit.sway(f'[pid="{process.pid}"] kill')
            process.wait(timeout=15)
            wait_for(
                lambda: all(not Path(f"/proc/{pid}").exists() for pid in owned_pids)
                and not any(Path(f"/proc/{pid}").exists() for pid in process_tree(process.pid)),
                "WebKit child cleanup",
                15,
            )
            shutdown_seconds = time.monotonic() - close_started
            saved_count = len(audit.state(home).get("session", {}).get("tabs", []))
            assert saved_count == 19, (saved_count, audit.state(home))
            measurements["shutdown_seconds"] = round(shutdown_seconds, 3)

            # Same isolated profile verifies session restoration, then close it.
            started = time.monotonic()
            with log_path.open("a") as log:
                process = subprocess.Popen(
                    [str(binary), "--profile", "--local-fixtures", "--react-native"],
                    cwd=worktree,
                    env=env,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                )
                node = wait_for(lambda: app_window(audit.tree(), process.pid), "restored session window", 45)
                restored = audit.wait_tabs(home, 19, 30)
                measurements["restore_window_seconds"] = round(time.monotonic() - started, 3)
                assert len(restored["session"]["tabs"]) == 19
                audit.sway(f'[pid="{process.pid}"] kill')
                process.wait(timeout=15)
            if process.poll() != 0:
                raise RuntimeError(f"{label} exited {process.returncode}; see {log_path}")
            measurements["status"] = "PASS"
            measurements["sway_window"] = {"app_id": node.get("app_id"), "rect": node.get("rect")}
            succeeded = True
            return measurements
        finally:
            if process.poll() is None:
                try:
                    audit.sway(f'[pid="{process.pid}"] kill')
                    process.wait(timeout=8)
                except Exception:
                    process.terminate()
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()
            if succeeded:
                for attempt in range(5):
                    try:
                        shutil.rmtree(home)
                        break
                    except OSError:
                        if attempt == 4:
                            print(f"Could not remove harness profile after retries: {home}", flush=True)
                        else:
                            time.sleep(0.2)
            else:
                print(f"Preserved failed isolated profile: {home}", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline-worktree", type=Path, default=Path("/tmp/lumen-audit-baseline-f082143"))
    parser.add_argument("--current-worktree", type=Path, default=Path("/tmp/lumen-audit-current-a53d36d"))
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--build", action="store_true", help="build the UI and release binary in both worktrees first")
    parser.add_argument("--baseline-ref", default=BASELINE)
    parser.add_argument("--current-ref", default=CURRENT)
    parser.add_argument("--self-test", action="store_true", help="assert process and sample helpers locally")
    args = parser.parse_args()
    if args.self_test:
        assert os.getpid() in process_tree(os.getpid())
        assert sample_summary([{"pss_mib": value} for value in (1, 2, 3)], "pss_mib") == {
            "median": 2, "min": 1, "max": 3,
        }
        sample = process_sample(os.getpid(), 0.05)
        assert sample["processes"] >= 1 and sample["pss_mib"] > 0 and sample["cpu_percent"] >= 0
        print("PASS: process-tree and measurement summary self-check")
        return 0
    baseline, current = args.baseline_worktree.resolve(), args.current_worktree.resolve()
    for path, expected in ((baseline, args.baseline_ref), (current, args.current_ref)):
        actual = subprocess.check_output(["git", "-C", str(path), "rev-parse", "HEAD"], text=True).strip()
        if actual.strip() != expected:
            raise SystemExit(f"{path} is at {actual.strip()}, expected {expected}")
    for tool in ("sway", "swaymsg", "grim", "dbus-daemon"):
        if not shutil.which(tool):
            raise SystemExit(f"missing required local tool: {tool}")
    output = args.output_dir.resolve() if args.output_dir else Path(tempfile.mkdtemp(prefix="lumen-regression-results-"))
    if args.output_dir and output.exists() and any(output.iterdir()):
        raise SystemExit(f"refusing to overwrite non-empty output directory: {output}")
    output.mkdir(parents=True, exist_ok=True)
    if args.build:
        for path in (baseline, current):
            build_worktree(path)

    temp_root = Path(tempfile.mkdtemp(prefix="lumen-regression-runtime-"))
    runtime = temp_root / "runtime"
    runtime.mkdir(mode=0o700)
    config = temp_root / "sway.conf"
    config.write_text("output * resolution 1600x1200\nfont pango:Sans 10\ndefault_border none\nfocus_follows_mouse no\nfor_window [app_id=\"lumen-browser\"] floating enable\n")
    private_env = os.environ.copy()
    for name in ("WAYLAND_DISPLAY", "SWAYSOCK", "DBUS_SESSION_BUS_ADDRESS"):
        private_env.pop(name, None)
    private_env.update(XDG_RUNTIME_DIR=str(runtime), TMPDIR=str(temp_root), WLR_BACKENDS="headless", WLR_HEADLESS_OUTPUTS="1", WLR_RENDERER="pixman", SWAYSOCK=str(runtime / "sway-ipc.sock"))
    private_env["NO_AT_BRIDGE"] = "1"
    bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1"], env=private_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    sway_log = (output / "sway.log").open("w")
    sway = subprocess.Popen(["sway", "-c", str(config)], env=private_env, stdout=sway_log, stderr=subprocess.STDOUT)
    if not bus.stdout or not select.select([bus.stdout], [], [], 5)[0]:
        raise SystemExit("private D-Bus session failed to start")
    bus_address = bus.stdout.readline().strip()
    wait_for(lambda: list(runtime.glob("wayland-*")), "private Wayland socket", 15)
    sway_socket = runtime / "sway-ipc.sock"
    wait_for(lambda: sway_socket.exists(), "private Sway IPC socket", 15)
    audit = Audit(runtime, sway_socket, bus_address)
    audit.env["NO_AT_BRIDGE"] = "1"
    results = {}
    try:
        for label, path in (("baseline", baseline), ("refactored", current)):
            print(f"Running {label} ({path})", flush=True)
            results[label] = run_revision(audit, label, path, output)
            (output / "report.json").write_text(json.dumps(results, indent=2) + "\n")
        (output / "report.json").write_text(json.dumps(results, indent=2) + "\n")
        print(json.dumps(results, indent=2))
        print(f"Evidence: {output}")
        return 0
    finally:
        if sway.poll() is None:
            try:
                run(["swaymsg", "-t", "command", "exit"], env=audit.env, timeout=5)
            except Exception:
                sway.terminate()
            try:
                sway.wait(timeout=5)
            except subprocess.TimeoutExpired:
                sway.kill()
                sway.wait()
        if bus.poll() is None:
            bus.terminate()
            try:
                bus.wait(timeout=5)
            except subprocess.TimeoutExpired:
                bus.kill()
                bus.wait()
        sway_log.close()
        shutil.rmtree(temp_root, ignore_errors=True)
        print("Temporary compositor and profile state cleaned")


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, TimeoutError, subprocess.SubprocessError) as error:
        raise SystemExit(f"regression audit failed: {error}")
