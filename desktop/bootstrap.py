"""Install the official rustup binary into the private homes set by cargo.sh."""
import hashlib
import platform
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.request import urlopen


def download(url):
    with urlopen(url, timeout=90) as response:
        if not response.geturl().startswith("https://"):
            raise SystemExit("Refusing an insecure Rust download.")
        return response.read()


def bootstrap(version):
    arch = platform.machine()
    if platform.system() != "Linux" or arch not in ("x86_64", "aarch64", "i686", "riscv64"):
        raise SystemExit("Install rustup from https://rustup.rs/ for this platform.")
    url = f"https://static.rust-lang.org/rustup/dist/{arch}-unknown-linux-gnu/rustup-init"
    digest = download(url + ".sha256").split()[0].decode("ascii")
    data = download(url)
    if hashlib.sha256(data).hexdigest() != digest:
        raise SystemExit("Rust installer checksum mismatch. No installer was run.")

    home = Path.home()
    with tempfile.TemporaryDirectory(dir=home) as temp:
        installer = Path(temp) / "rustup-init"
        installer.write_bytes(data)
        installer.chmod(0o700)
        subprocess.run([str(installer), "-y", "--no-modify-path", "--profile", "minimal",
                        "--default-toolchain", version], check=True)


if __name__ == "__main__":
    try:
        bootstrap(sys.argv[1])
    except (OSError, subprocess.CalledProcessError) as exc:
        sys.exit(f"Rust setup failed. Check access to static.rust-lang.org and retry. {exc}")
