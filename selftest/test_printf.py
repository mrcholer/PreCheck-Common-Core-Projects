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
            original = source.read_text()
            mutations = {
                "oracle": original,
                "wrong_count": original.replace("return n;", "return n + 1;"),
                "drop_output": original.replace("int n=vprintf(f,a);", "int n=vsnprintf(NULL,0,f,a);"),
                "wrong_hex": original.replace("int n=vprintf(f,a);", "int n=vprintf(f,a); if (f[0]=='%' && f[1]=='X') { fputc('!',stdout); n++; }"),
            }
            for name, code in mutations.items():
                source.write_text(code)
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
                if name == "oracle":
                    self.assertFalse(bad, [(x.name, x.actual) for x in bad])
                    self.assertTrue(any(row.name.startswith("deep:") for row in rows))
                elif name == "wrong_count":
                    self.assertTrue(any(row.status == "FAIL" and "return value" in row.call for row in bad), name)
                else:
                    self.assertTrue(any(row.status == "FAIL" for row in bad), name)


if __name__ == "__main__":
    unittest.main()
