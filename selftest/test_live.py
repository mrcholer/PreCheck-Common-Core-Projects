import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from prtest_core.harness import stream_lines


class LiveStreamTest(unittest.TestCase):
    def test_delivers_before_process_exits(self):
        with tempfile.TemporaryDirectory() as tmp:
            ack = Path(tmp) / "ack"
            script = ("import pathlib,sys,time; "
                      "print('B\\tft_printf\\tprintf\\tfirst',flush=True); "
                      "p=pathlib.Path(sys.argv[1]); "
                      "exec('for i in range(100):\\n if p.exists(): break\\n time.sleep(.02)'); "
                      "sys.exit(7) if not p.exists() else print('T\\tPASS',flush=True)")
            seen = []
            def consume(line):
                seen.append(line)
                if line.startswith("B"):
                    ack.touch()
            rc, err = stream_lines([sys.executable, "-c", script, str(ack)], tmp, os.environ, consume, 5)
            self.assertEqual(rc, 0, err)
            self.assertEqual(seen, ["B\tft_printf\tprintf\tfirst", "T\tPASS"])

    def test_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(subprocess.TimeoutExpired):
                stream_lines([sys.executable, "-c", "import time; time.sleep(5)"],
                             tmp, os.environ, lambda line: None, 0.1)


if __name__ == "__main__":
    unittest.main()
