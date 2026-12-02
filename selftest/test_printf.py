"""Validate the printf harness against a libc oracle, then a deliberately wrong count.
The oracle is only a test fixture; it is NOT a submission implementation."""
import tempfile
import unittest
from pathlib import Path

from prtest_core import harness, printf
from prtest_core.util import run


class PrintfHarnessTest(unittest.TestCase):
    def test_oracle_and_wrong_count(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "oracle.c"
            source.write_text('#include <stdio.h>\n#include <stdarg.h>\n'
                              'int ft_printf(const char *f, ...) { va_list a; va_start(a,f); '
                              'int n=vprintf(f,a); va_end(a); '
                              'if (fflush(stdout)==EOF) return -1; return n; }\n')
            for wrong in (False, True):
                if wrong:
                    source.write_text(source.read_text().replace("return n;", "return n + 1;"))
                rc, log = run(["cc", "-c", str(source), "-o", str(root / "oracle.o")])
                self.assertEqual(rc, 0, log)
                rc, log = run(["ar", "rcs", str(root / "libftprintf.a"), str(root / "oracle.o")])
                self.assertEqual(rc, 0, log)
                binary, log = printf.build(root, root)
                self.assertIsNotNone(binary, log)
                rows, err = harness.run_harness(binary, root, categories=["printf", "bonus"])
                self.assertTrue(rows, err)
                self.assertTrue(any(row.cat == "bonus" for row in rows))
                bad = [row for row in rows if row.status != "PASS"]
                if wrong:
                    self.assertTrue(any(row.status == "FAIL" and "return value" in row.call for row in bad))
                else:
                    self.assertFalse(bad, [(x.name, x.actual) for x in bad])


if __name__ == "__main__":
    unittest.main()
