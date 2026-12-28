"""Exercise the shipping Windows executable with a private, disposable save folder."""

import ctypes as c
from ctypes import wintypes as w
import json, os, subprocess, sys, tempfile, time, shutil
from pathlib import Path

user = c.windll.user32
user.SetProcessDPIAware()
root = Path(__file__).resolve().parents[1]
exe = (
    Path(sys.argv[1]).resolve()
    if len(sys.argv) > 1
    else root / "target" / "release" / "Arunika.exe"
)


def game(folder, run):
    p = subprocess.Popen([exe], cwd=folder, env=dict(os.environ, LOCALAPPDATA=folder))
    hwnd = None

    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def find(h, _):
        nonlocal hwnd
        pid = w.DWORD()
        user.GetWindowThreadProcessId(h, c.byref(pid))
        if pid.value == p.pid and user.IsWindowVisible(h):
            hwnd = h
            return False
        return True

    try:
        user.WaitForInputIdle(int(p._handle), 5000)
        time.sleep(1.3)
        user.EnumWindows(find, 0)
        assert hwnd, "game window not open"
        size = w.RECT()
        user.GetClientRect(hwnd, c.byref(size))
        print("Client size:", size.right, size.bottom)
        if run == 2:
            user.SetWindowPos(hwnd, 0, 0, 0, 1032, 694, 0x0006)
            time.sleep(0.3)
            user.GetClientRect(hwnd, c.byref(size))

        def click(x, y):
            scale = min(size.right / 1280, size.bottom / 720)
            pos = round((x - 640) * scale + size.right / 2) + (
                round((y - 360) * scale + size.bottom / 2) << 16
            )
            for msg, held in [(0x200, 0), (0x201, 1), (0x202, 0)]:
                user.PostMessageW(hwnd, msg, held, pos)
            time.sleep(0.18)

        def slot():
            return json.loads(
                (Path(folder) / "Arunika-English" / "kingdom0.json").read_text(
                    encoding="utf8"
                )
            )

        click(311, 365)
        if run == 0:
            for ch in "Kediri":
                user.PostMessageW(hwnd, 0x102, ord(ch), 0)
            time.sleep(0.21)
            click(930, 416)
            click(640, 603)
            click(645, 606)
            g = slot()
            assert g["city"] == "Kediri" and g["clan"] == 2, g["city"]
            click(631, 310)
            click(807, 545)
            click(1166, 119)
            click(756, 532)
            assert slot()["letters"] == 1
            click(312, 668)
            click(176, 363)
            click(956, 596)
            click(1054, 33)
            click(1054, 33)
            time.sleep(8)
            g = slot()
            assert g["stars"][0] > 0 and g["levels"][0] == 2, (g["stars"], g["levels"])
            print("Creation, construction, city event, map and first battle passed.")
            click(603, 555)
            click(1172, 673)
            click(1053, 160)
            assert slot()["claimed"][0]
        elif run == 1:
            click(596, 667)
            click(768, 582)
            g = slot()
            assert (
                g["city"] == "Kediri"
                and g["stars"][0]
                and g["heroes"][0] == 2
                and g["claimed"][0]
            )
            print("Close, reopen, save restoration and hero training passed.")
        elif run == 2:
            click(638, 481)
            click(944, 673)
            click(781, 575)
            g = slot()
            assert g["goods"][0] > 20000 and g["dragon"][2] == 2
            print(
                "Backup recovery, 8-hour offline production and resized controls passed."
            )
        elif run == 3:
            click(312, 668)
            click(1076, 318)
            click(956, 596)
            click(1054, 33)
            click(1054, 33)
            time.sleep(0.6)
            click(455, 190)
            time.sleep(6)
            g = slot()
            assert g["stars"][27] > 0 and g["pending_story"] == 4
            print("Final boss victory recorded. Closing on the result screen.")
        else:
            click(638, 481)
            click(640, 606)
            click(786, 473)
            click(122, 578)
            g = slot()
            assert g["pending_story"] is None and g["choice"][3] == 2 and g["dusk"]
            click(176, 363)
            click(956, 596)
            click(1054, 33)
            click(1054, 33)
            time.sleep(6)
            g = slot()
            assert g["trials"][0] > 0 and g["stars"][27] > 0
            print(
                "Offline report, restored ending, last council and first elite victory passed."
            )
        user.PostMessageW(hwnd, 0x10, 0, 0)
        assert p.wait(timeout=5) == 0
    finally:
        if p.poll() is None:
            if hwnd:
                user.PostMessageW(hwnd, 0x10, 0, 0)
            try:
                p.wait(timeout=3)
            except subprocess.TimeoutExpired:
                p.terminate()
                p.wait()


with tempfile.TemporaryDirectory() as folder:
    exe = Path(shutil.copy2(exe, folder))
    game(folder, 0)
    game(folder, 1)
    backup = Path(folder) / "Arunika-English" / "kingdom0.bak"
    g = json.loads(backup.read_text(encoding="utf8"))
    g["saved"] -= 12 * 3600
    backup.write_text(json.dumps(g))
    backup.with_suffix(".json").write_text("interrupted")
    game(folder, 2)
    # A late-campaign fixture lets the real window exercise the ending across two runs.
    primary = backup.with_suffix(".json")
    g = json.loads(primary.read_text(encoding="utf8"))
    g.update(
        stars=[3] * 27 + [0],
        choice=[2, 2, 2, 0],
        levels=[10] * 10,
        heroes=[32] * 9,
        dragon=[20] * 3,
        research=[10] * 6,
        gear=[10] * 3,
        units=[520] * 3,
        team=[2, 1, 0],
    )
    primary.write_text(json.dumps(g))
    game(folder, 3)
    g = json.loads(primary.read_text(encoding="utf8"))
    g["saved"] -= 120
    primary.write_text(json.dumps(g))
    game(folder, 4)
