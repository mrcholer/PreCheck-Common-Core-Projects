import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from prtest_core.harness import stream_lines, run_harness, build
from prtest_core import project
from prtest_core.util import run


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

    def test_heartbeat_during_silent_process(self):
        with tempfile.TemporaryDirectory() as tmp:
            beats = []
            rc, _ = stream_lines([sys.executable, "-c", "import time; time.sleep(.25)"],
                                 tmp, os.environ, lambda line: None, 5,
                                 heartbeat=lambda: beats.append(1), interval=.05)
            self.assertEqual(rc, 0)
            self.assertGreaterEqual(len(beats), 1)

    def test_libft_streamed_protocol(self):
        golden = Path(__file__).resolve().parent / "golden"
        root, proj = project.make_sandbox(golden)
        try:
            rc, log = run(["make"], cwd=proj)
            self.assertEqual(rc, 0, log)
            binary, log = build(root, proj, ["ft_strlen", "ft_isalpha"])
            self.assertIsNotNone(binary, log)
            class Capture:
                enabled = True
                def __init__(self):
                    self.total = None
                    self.events = []
                def plan(self, total):
                    self.total = total
                def begin(self, func, name, cat):
                    self.events.append(("begin", func, name))
                def result(self, row, test=False):
                    self.events.append(("result", row.func, row.name))
                def heartbeat(self):
                    pass
            capture = Capture()
            rows, err = run_harness(binary, root, ["ft_strlen", "ft_isalpha"],
                                    front=False, group_functions=True, progress=capture, timeout=30)
            self.assertTrue(rows, err)
            self.assertEqual(capture.total, len(rows))
            self.assertEqual(len(capture.events), 2 * len(rows))
            self.assertEqual([r.func for r in rows], sorted([r.func for r in rows]))
            for a, b in zip(capture.events[::2], capture.events[1::2]):
                self.assertEqual(a[0], "begin")
                self.assertEqual(b[0], "result")
                self.assertEqual(a[1:], b[1:])
        finally:
            import shutil
            shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
