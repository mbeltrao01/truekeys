#!/usr/bin/env python3
"""Puts a release together in out/release/ from what README.md's Build section made:

- truekeys-<version>-windows.zip: truekeys.exe (the app: installer and bindings editor) and
  truekeys.dll (the stand-in DLL, which the app reads from beside itself), LICENSE and THIRD-PARTY,
  and truekeys-installer.exe, the same app under its name before 0.6: Americas Launcher looks for
  that one in the zip (#197);
- truekeys: the Linux app (one file: it carries the DLL);
- <name>.truekeys.ini: the presets in config/presets, to import in the app;
- LICENSE.txt and THIRD-PARTY.txt, to publish beside the Linux installer;

With --windows-only the Linux app is left out (a build on Windows). It prints every file's SHA-256 for the release notes (the zip's contents too, so people can check
the files they extracted).
"""
import hashlib
import re
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WIN_EXE = ROOT / "installer/target/x86_64-pc-windows-msvc/release/truekeys.exe"
LINUX_EXE = ROOT / "installer/target/x86_64-unknown-linux-gnu/release/truekeys"
DLL = ROOT / "target/standin/x86_64-pc-windows-msvc/release/truekeys_runtime.dll"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    version = re.search(r'^version = "([^"]+)"', (ROOT / "installer/Cargo.toml").read_text(), re.M).group(1)
    linux = "--windows-only" not in sys.argv[1:]
    missing = [p for p in (WIN_EXE, DLL, *([LINUX_EXE] if linux else [])) if not p.is_file()]
    if missing:
        print("missing (build them first, README.md Build):", *missing, sep="\n  ", file=sys.stderr)
        return 1
    # The Windows app must have been built against this DLL (it checks the SHA-256).
    if DLL.stat().st_mtime > WIN_EXE.stat().st_mtime:
        print("the DLL is newer than the Windows app: rebuild it", file=sys.stderr)
        return 1
    out = ROOT / "out/release"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    zip_path = out / f"truekeys-{version}-windows.zip"
    folder = f"truekeys-{version}"
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        z.write(WIN_EXE, f"{folder}/truekeys.exe")
        z.write(WIN_EXE, f"{folder}/truekeys-installer.exe")
        z.write(DLL, f"{folder}/truekeys.dll")
        z.write(ROOT / "LICENSE", f"{folder}/LICENSE.txt")
        z.write(ROOT / "THIRD-PARTY.md", f"{folder}/THIRD-PARTY.txt")
    if linux:
        shutil.copy2(LINUX_EXE, out / "truekeys")
    shutil.copy2(ROOT / "LICENSE", out / "LICENSE.txt")
    shutil.copy2(ROOT / "THIRD-PARTY.md", out / "THIRD-PARTY.txt")
    # Presets on their own, for an app that doesn't have them built in (its Presets tab, Import).
    presets = [shutil.copy2(p, out / f"{p.stem}.truekeys.ini") for p in sorted((ROOT / "config/presets").glob("*.ini"))]
    print(f"out/release ({version}):\n")
    print("```")
    print(f"{sha256(zip_path)}  {zip_path.name}")
    print(f"{sha256(WIN_EXE)}  {folder}/truekeys.exe  (in the zip)")
    print(f"{sha256(DLL)}  {folder}/truekeys.dll  (in the zip)")
    if linux:
        print(f"{sha256(out / 'truekeys')}  truekeys  (Linux)")
    for p in presets:
        print(f"{sha256(p)}  {p.name}")
    print("```")
    return 0


if __name__ == "__main__":
    sys.exit(main())
