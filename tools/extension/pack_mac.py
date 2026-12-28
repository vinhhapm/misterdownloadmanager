"""The browser extensions for this fork's Mac app, without PowerShell: the folders pack.ps1 makes
(chromium, firefox, safari in target/extension, and mdm-firefox.xpi), with the app's own name in
the texts the browser shows. The sources keep the original project's name (crates/app/src/brand.rs
says why).

    python3 tools/extension/pack_mac.py
"""

import json
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "extension"
OUT = ROOT / "target" / "extension"
FILES = ["background.js", "video.js", "page.js", "popup.html", "popup.css", "popup.js", "popup-ui.js", "popup-downloads.js"]
MANIFEST = {"chromium": "manifest.json", "firefox": "manifest.firefox.json", "safari": "manifest.safari.json"}
ORIGINAL, NAME = "Mister Download Manager", "Vinh Download"


def ascii_only(text: str) -> str:
    """Safari reads scripts in the Mac's own encoding (#3700): each other character as \\uXXXX."""
    units = lambda m: "".join(f"\\u{u:04x}" for u in memoryview(m[0].encode("utf-16-le")).cast("H"))
    return re.sub(r"[^\x00-\x7f]", units, text)


def main() -> None:
    version = ROOT / "tools" / "release" / "version.py"
    forms = json.loads(subprocess.check_output([sys.executable, version, "json"]))
    for kind, manifest in MANIFEST.items():
        out = OUT / kind
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True)
        for name in FILES:
            text = (SRC / name).read_text(encoding="utf-8").replace(ORIGINAL, NAME)
            if kind == "safari" and name.endswith(".js"):
                text = ascii_only(text)
            (out / name).write_text(text, encoding="utf-8")
        shutil.copytree(SRC / "icons", out / "icons")
        shutil.copytree(SRC / "_locales", out / "_locales")
        for messages in out.glob("_locales/*/messages.json"):
            text = messages.read_text(encoding="utf-8")
            messages.write_text(text.replace(ORIGINAL, NAME), encoding="utf-8")
        # As pack.ps1: Sinhala is Firefox's alone, and Firefox looks for Norwegian as "nb".
        if kind != "firefox":
            shutil.rmtree(out / "_locales" / "si", ignore_errors=True)
        elif (out / "_locales" / "no").is_dir():
            shutil.copytree(out / "_locales" / "no", out / "_locales" / "nb")
        said = json.loads((SRC / manifest).read_text(encoding="utf-8"))
        said["version"] = forms["addon"]
        if forms.get("addon_name") and kind != "firefox":
            said["version_name"] = forms["addon_name"]
        (out / "manifest.json").write_text(json.dumps(said, indent=4, ensure_ascii=False), encoding="utf-8")
    with zipfile.ZipFile(OUT / "mdm-firefox.xpi", "w", zipfile.ZIP_DEFLATED) as xpi:
        for f in sorted((OUT / "firefox").rglob("*")):
            if f.is_file():
                xpi.write(f, f.relative_to(OUT / "firefox").as_posix())
    print(f"packed {', '.join(MANIFEST)} {forms['addon']} in {OUT}")


if __name__ == "__main__":
    main()
