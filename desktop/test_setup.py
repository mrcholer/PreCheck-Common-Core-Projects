"""Offline regression checks for the Linux installer and Rust selection."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import bootstrap
import install


class SetupTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name)
        self.data = self.home / "local data"

    def test_launcher_is_reusable_and_independent_of_checkout(self):
        root = self.home / "source"
        for path in ("desktop/target/release/precheck", "desktop/assets/precheck.png",
                     "prtest", "prtest_core/cli.py", "harness/libft/t_string.c",
                     "examples/broken_libft/Makefile"):
            file = root / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.touch(mode=0o755)
        with patch.object(install, "ROOT", root):
            install.install(self.data)
            (root / "desktop/target/release/precheck").write_bytes(b"update")
            install.install(self.data)
        launcher = self.data / "applications/precheck.desktop"
        app = self.data / "precheck/app"
        self.assertIn(f'Exec="{app}/precheck"', launcher.read_text())
        self.assertIn(f"Icon={app}/precheck.png", launcher.read_text())
        self.assertTrue((app / "precheck.png").is_file())
        self.assertTrue((app / "harness/libft/t_string.c").is_file())
        self.assertEqual((app / "precheck").read_bytes(), b"update")
        if shutil.which("desktop-file-validate"):
            subprocess.run(["desktop-file-validate", launcher], check=True)
        with patch.dict(os.environ, DISPLAY=":0"), patch.object(os, "execv") as launch:
            install.launch(self.data)
            launch.assert_called_once_with(app / "precheck", [str(app / "precheck")])

    def test_protects_existing_launcher(self):
        launcher = self.data / "applications/precheck.desktop"
        launcher.parent.mkdir(parents=True)
        launcher.write_text("Unrelated")
        with self.assertRaises(FileExistsError):
            install.install(self.data)
        self.assertEqual(launcher.read_text(), "Unrelated")

    def test_no_execution_on_checksum_mismatch(self):
        with patch.object(bootstrap.platform, "machine", return_value="x86_64"), \
             patch.object(bootstrap, "download", side_effect=[b"123", b"bad"]), \
             patch.object(subprocess, "run") as run:
            with self.assertRaisesRegex(SystemExit, "checksum"):
                bootstrap.bootstrap("1.90.0")
            run.assert_not_called()

    def test_old_cargo_installs_once_then_reuses(self):
        tools = self.home / "bin"
        tools.mkdir()
        for name in ("cargo", "rustc"):
            tool = tools / name
            tool.write_text(f"#!/bin/sh\necho {name} 1.75.0\n")
            tool.chmod(0o755)
        rustup = tools / "rustup"
        rustup.write_text("""#!/bin/sh
set -eu
case "$1" in
    which) test -x "$HOME/new/cargo" && echo "$HOME/new/cargo" ;;
    toolchain)
        echo "$@" >> "$HOME/installs"
        mkdir "$HOME/new"
        for name in cargo rustc; do
            printf '#!/bin/sh\\necho %s 1.90.0\\n' "$name" > "$HOME/new/$name"
            chmod +x "$HOME/new/$name"
        done ;;
esac
""")
        rustup.chmod(0o755)
        env = {"HOME": str(self.home), "PATH": f"{tools}:/usr/bin:/bin"}
        for _ in range(2):
            result = subprocess.check_output(["sh", install.ROOT / "desktop/cargo.sh",
                                              "--version"], env=env, text=True)
            self.assertEqual(result.strip(), "cargo 1.90.0")
        self.assertEqual((self.home / "installs").read_text().splitlines(),
                         ["toolchain install 1.90.0 --profile minimal --no-self-update"])


if __name__ == "__main__":
    unittest.main()
