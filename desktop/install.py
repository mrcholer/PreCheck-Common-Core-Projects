"""Install a standalone copy of PreCheck and its Linux application launcher."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
MARKER = "X-PreCheck-Managed=true"


def data_home():
    path = Path(os.environ.get("XDG_DATA_HOME", ""))
    return path if path.is_absolute() else Path.home() / ".local/share"


def entry(app):
    # Desktop Entry strings are unescaped once before Exec quoting is processed.
    binary = str(app / "precheck")
    if any(ch in binary for ch in "\n\r\t"):
        raise ValueError("Unsupported control character in the installation path")
    for char in ('\\', '"', '`', '$'):
        binary = binary.replace(char, '\\' + char)
    binary = binary.replace('\\', '\\\\').replace('%', '%%')
    icon = str(app / "precheck.png").replace('\\', '\\\\')
    return f"""[Desktop Entry]
Type=Application
Name=PreCheck
GenericName=42 Common Core project checker
Comment=Browse 42 projects and run Libft and ft_printf checks
Exec="{binary}"
Icon={icon}
Terminal=false
Categories=Development;
Keywords=42;Common Core;Libft;printf;C;Testing;
StartupWMClass=precheck
{MARKER}
"""


def install(data):
    app = data / "precheck/app"
    launcher = data / "applications/precheck.desktop"
    if launcher.is_symlink() or (launcher.exists() and MARKER not in launcher.read_text().splitlines()):
        raise FileExistsError(f"Refusing to replace an unrelated launcher at {launcher}")
    if app.is_symlink() or (app.exists() and not (app / ".precheck-install").is_file()):
        raise FileExistsError(f"Refusing to replace an unrelated directory at {app}")

    desktop = entry(app)
    app.parent.mkdir(parents=True, exist_ok=True)
    launcher.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=app.parent) as tmp:
        # Stage the whole runtime before replacing an older build, even if it's open.
        stage = Path(tmp) / "app"
        stage.mkdir()
        shutil.copy2(ROOT / "desktop/target/release/precheck", stage / "precheck")
        shutil.copy2(ROOT / "desktop/assets/precheck.png", stage / "precheck.png")
        shutil.copy2(ROOT / "prtest", stage / "prtest")
        for folder, patterns in [("prtest_core", ("*.py",)), ("harness", ("*.c", "*.h")),
                                 ("examples/broken_libft", ("Makefile", "*.c", "*.h"))]:
            for pattern in patterns:
                for src in (ROOT / folder).rglob(pattern):
                    dst = stage / src.relative_to(ROOT)
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(src, dst)
        (stage / ".precheck-install").touch()
        old = Path(tmp) / "previous"
        if app.exists():
            app.rename(old)
        try:
            stage.rename(app)
        except OSError:
            if old.exists():
                old.rename(app)
            raise

    with TemporaryDirectory(dir=launcher.parent) as tmp:
        candidate = Path(tmp) / launcher.name
        candidate.write_text(desktop, encoding="utf-8")
        candidate.chmod(0o644)
        candidate.replace(launcher)
    if shutil.which("update-desktop-database"):
        subprocess.run(["update-desktop-database", str(launcher.parent)], check=False)
    print(f"Installed {launcher}. Search your applications for PreCheck.")


def launch(data):
    binary = data / "precheck/app/precheck"
    if not any(os.environ.get(k) for k in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET")):
        print(f"No graphical session detected. Open PreCheck from the app menu or run {binary}.")
        return
    os.execv(binary, [str(binary)])


if __name__ == "__main__":
    try:
        {"install": install, "launch": launch}[sys.argv[1]](data_home())
    except (OSError, ValueError) as error:
        sys.exit(f"PreCheck Desktop: {error}")
