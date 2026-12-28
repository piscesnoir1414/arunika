"""Add the Windows icon and prepare the portable player distribution."""

import ctypes as c
from ctypes import wintypes as w
import hashlib, shutil, struct, zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
out = root / "Arunika.exe"
shutil.copy2(root / "target" / "release" / "Arunika.exe", out)


def add_icon():
    dll = c.WinDLL("kernel32", use_last_error=True)
    dll.BeginUpdateResourceW.argtypes = [w.LPCWSTR, w.BOOL]
    dll.BeginUpdateResourceW.restype = w.HANDLE
    dll.UpdateResourceW.argtypes = [
        w.HANDLE,
        c.c_void_p,
        c.c_void_p,
        w.WORD,
        c.c_void_p,
        w.DWORD,
    ]
    dll.EndUpdateResourceW.argtypes = [w.HANDLE, w.BOOL]
    h = dll.BeginUpdateResourceW(str(out), False)
    if not h:
        raise c.WinError(c.get_last_error())

    def put(t, i, b):
        if not dll.UpdateResourceW(h, t, i, 0, b, len(b)):
            raise c.WinError(c.get_last_error())

    ico = (assets / "arunika.ico").read_bytes()
    group = ico[:6]
    count = struct.unpack_from("<H", group, 4)[0]
    for i in range(count):
        pos = 6 + i * 16
        size, offset = struct.unpack_from("<II", ico, pos + 8)
        put(3, i + 1, ico[offset : offset + size])
        group += ico[pos : pos + 12] + struct.pack("<H", i + 1)
    put(14, 1, group)
    if not dll.EndUpdateResourceW(h, False):
        raise c.WinError(c.get_last_error())


add_icon()
dist = root / "dist"
dist.mkdir(exist_ok=True)
archive = dist / "Arunika-English-Windows-x64.zip"
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for name in ("Arunika.exe", "GUIDE.md", "THIRD_PARTY_NOTICES.txt"):
        z.write(root / name, "Arunika/" + name)
with zipfile.ZipFile(archive) as z:
    if z.testzip() or z.read("Arunika/Arunika.exe") != out.read_bytes():
        raise RuntimeError("Archive verification failed")
digest = hashlib.sha256(archive.read_bytes()).hexdigest()
(dist / "SHA256SUMS.txt").write_bytes(f"{digest}  {archive.name}\n".encode("ascii"))
print(f"{archive} ({archive.stat().st_size:,} bytes)\nSHA-256: {digest}")
