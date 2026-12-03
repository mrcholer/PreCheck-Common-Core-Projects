"""ft_printf v12.1 profile; uses the shared fork runner and allocator."""
import json
import re
import shutil
import sys
import tempfile
import time
from pathlib import Path

from . import __version__, harness, project, report, spec, live
from .results import Result, project_result as PR
from .util import run, tail

ARCHIVE = "libftprintf.a"
HEADER = "ft_printf.h"


def matches(target):
    if target and target[0] in ("printf", "ft_printf"):
        return True
    if target and target[0] == "libft":
        return False
    p = Path(target[0] if target else ".")
    return locate(p) is not None


def locate(p):
    for root in (p, p / "ft_printf", p / "printf"):
        mk = root / "Makefile"
        if mk.is_file() and (ARCHIVE in mk.read_text(errors="replace")
                             or any(root.rglob(HEADER))):
            return root.resolve()
    return None


def check(results, name, ok, expected="", actual="", status="FAIL"):
    results.append(PR(name, "PASS" if ok else status, expected, "" if ok else actual))


def build(root, proj=None):
    gen = root / "printf-gen"
    gen.mkdir(exist_ok=True)
    (gen / "proto.h").write_text(
        '#include <string.h>\nextern int ft_printf(const char *, ...) __attribute__((weak));\n'
        'static inline int pt_fn_present(const char *name) { (void)name; return ft_printf != 0; }\n')
    hd = harness.HARNESS_DIR
    binary = root / "printf_harness"
    cmd = ["cc", "-O0", "-g", "-D_GNU_SOURCE", "-Wall", "-Wno-unused-function",
           "-I", str(hd), "-I", str(gen)]
    cmd += [str(p) for p in sorted(hd.glob("*.c"))]
    cmd += [str(p) for p in sorted((hd / "printf").glob("*.c"))]
    cmd += ["-o", str(binary), "-Wl,--wrap=malloc", "-Wl,--wrap=free", "-Wl,--wrap=calloc"]
    if proj is not None:
        cmd += ["-Wl,-u,ft_printf", str(proj / ARCHIVE)]
    rc, log = run(cmd, cwd=root, timeout=240)
    return (binary if rc == 0 else None), log


def make_checks(proj, results):
    lib = proj / ARCHIVE
    initial = project.initial_files(proj)
    def make(*args):
        return run(["make", *args], cwd=proj, timeout=240)
    rc, out = make("fclean")
    check(results, "make fclean", rc == 0, "exit 0", tail(out))
    rc, dry = make("-n")
    mk = (proj / "Makefile").read_text(errors="replace")
    lines = [l for l in dry.splitlines() if re.search(r"(^|\s)(cc|gcc|clang)\s", l) and ".c" in l]
    if lines:
        missing = [f for f in ("-Wall", "-Wextra", "-Werror") if any(f not in l.split() for l in lines)]
        check(results, "required compiler flags", not missing, "-Wall -Wextra -Werror", ", ".join(missing))
        check(results, "compiler is cc", all(re.search(r"(^|\s)cc\s", l) for l in lines), "cc", "other compiler", "WARN")
    else:
        results.append(PR("required compiler flags", "SKIP", "", "compile commands not visible"))
    check(results, "archive uses ar, not libtool", not re.search(r"\blibtool\b", dry + mk), "no libtool", "libtool found")
    rc, out = make()
    check(results, "make builds root libftprintf.a", rc == 0 and lib.is_file(), ARCHIVE, tail(out))
    if rc != 0 or not lib.is_file():
        return False
    rc, out = run(["ar", "t", str(lib)])
    check(results, "valid static archive", rc == 0 and bool(out.strip()), "nonempty ar archive", tail(out))
    before = {str(p): p.stat().st_mtime_ns for p in [lib, *proj.rglob("*.o")]}
    rc, out = make()
    after = {str(p): p.stat().st_mtime_ns for p in [lib, *proj.rglob("*.o")] if p.is_file()}
    check(results, "second make does not relink", rc == 0 and before == after, "unchanged objects and archive", tail(out))
    rc, out = make("clean")
    check(results, "make clean removes objects", rc == 0 and lib.is_file() and not list(proj.rglob("*.o")), "archive kept; no objects", tail(out))
    rc, out = make("fclean")
    extra = project.initial_files(proj) - initial
    check(results, "make fclean removes build artifacts", rc == 0 and not lib.exists() and not extra, "original file tree", ", ".join(sorted(extra)[:8]))
    rc, out = make("re")
    check(results, "make re", rc == 0 and lib.is_file(), ARCHIVE, tail(out))
    rc, out = make("all")
    check(results, "make all", rc == 0 and lib.is_file(), ARCHIVE, tail(out))
    make("fclean")
    rc, out = make("-j8")
    check(results, "parallel make -j8", rc == 0 and lib.is_file(), ARCHIVE, tail(out))
    return rc == 0 and lib.is_file()


def static_checks(proj, results):
    rc, out = run(["nm", "-A", str(proj / ARCHIVE)])
    if rc:
        check(results, "archive symbol analysis", False, "nm succeeds", tail(out))
        return False
    defined, undefined = set(), set()
    for line in out.splitlines():
        m = project._NM.match(line)
        if not m:
            continue
        kind, symbol = m["t"], m["sym"]
        if kind == "U":
            undefined.add(symbol)
        elif kind.isupper():
            defined.add(symbol)
    check(results, "ft_printf exported", "ft_printf" in defined, "ft_printf", "missing")
    check(results, "no main in archive", "main" not in defined, "no main", "main found")
    allowed = {"malloc", "free", "write"} | spec.ALLOWED_RUNTIME
    bad = sorted(s for s in undefined - defined - allowed if not s.startswith(("__asan", "__ubsan", "_ITM_")))
    check(results, "allowed external functions", not bad, "malloc, free, write; archive-defined helpers", ", ".join(bad))
    return "ft_printf" in defined and "main" not in defined


def submission_checks(proj, root, results, no_norm):
    headers = [p for p in proj.rglob(HEADER) if "libft" not in p.relative_to(proj).parts[:-1]]
    check(results, "ft_printf.h exists", len(headers) == 1, "one ft_printf.h", "%d found" % len(headers))
    if len(headers) == 1:
        hdr = headers[0]
        source = root / "header_check.c"
        source.write_text('#include "ft_printf.h"\n#include "ft_printf.h"\n'
                          'int (*check_proto)(const char *, ...) = ft_printf;\n'
                          'extern int ft_printf(const char *, ...);\n')
        rc, out = run(["cc", "-Wall", "-Wextra", "-Werror", "-fsyntax-only",
                       "-I", str(hdr.parent), "-I", str(proj), str(source)])
        check(results, "header and exact variadic prototype", rc == 0, "int ft_printf(const char *, ...)", tail(out))
    rd = proj / "README.md"
    if not rd.is_file():
        check(results, "README.md present", False, "README.md", "missing")
    else:
        t = rd.read_text(errors="replace")
        missing = []
        if not re.fullmatch(r"[*_]This project has been created as part of the 42 curriculum by .+[*_]\.?", t.splitlines()[0].strip() if t else ""):
            missing.append("italic first line")
        for sec in ("Description", "Instructions", "Resources"):
            if not re.search(r"^#+\s*%s\b" % sec, t, re.I | re.M):
                missing.append(sec)
        if not re.search(r"\bAI\b", t, re.I):
            missing.append("AI disclosure")
        if not re.search(r"algorithm|data structure|technical choices", t, re.I):
            missing.append("design explanation (manual review)")
        check(results, "README subject content", not missing, "v12.1 sections", ", ".join(missing), "WARN")
    if (proj / "libft").is_dir():
        check(results, "bundled libft Makefile", (proj / "libft" / "Makefile").is_file(), "libft/Makefile", "missing")
    if not no_norm:
        if shutil.which("norminette"):
            project.norm_check(proj, results)
        else:
            results.append(PR("Norminette", "SKIP", "", "not installed"))


def main(o, start, progress=None):
    progress = progress or live.Progress(o)
    from .cli import die
    if o.deep:
        o.stress = True
        o.runs = max(3, o.runs)
    names = o.target[:]
    explicit = names and names[0] in ("printf", "ft_printf")
    if explicit:
        names.pop(0)
    if len(names) > 1:
        return die("too many arguments")
    path = locate(Path(names[0] if names else "."))
    if not o.list and path is None:
        return die("ft_printf project not found (Makefile and ft_printf.h / libftprintf.a expected)")
    if o.sanitize or o.opt:
        return die("printf does not yet support source recompilation (--sanitize/--opt); use the archive or --valgrind")
    filters = {x.strip() for group in o.function for x in group.split(",") if x.strip()}
    cats = {x.strip() for group in o.category for x in group.split(",") if x.strip()}
    if filters - {"printf", "ft_printf"} or cats - {"printf", "project"}:
        return die("printf accepts -f ft_printf and -c printf|project")
    if o.bonus and (filters or cats):
        return die("--bonus requires the complete mandatory suite")
    if not shutil.which("cc"):
        return die("no C compiler cc found")
    if o.valgrind and not shutil.which("valgrind"):
        return die("valgrind is not installed")
    if o.list:
        with tempfile.TemporaryDirectory(prefix="prtest-printf-list-") as tmp:
            binary, log = build(Path(tmp))
            if not binary:
                return die(tail(log))
            rows, err = harness.run_harness(binary, tmp, categories=["printf", "bonus"] if o.bonus else ["printf"], stress=True, list_only=True)
            if not rows:
                return die(err or "no tests listed")
            for row in rows:
                print("%-16s %-8s %s" % (row.func, row.cat, row.name))
            print("\n%d tests" % len(rows))
            return 0
    progress.stage("ft_printf · preparing isolated project copy")
    if o.deep:
        progress.write("  Deep mode: exhaustive cases, %d seeds and heap poison patterns" % o.runs)
    root, proj = project.make_sandbox(path)
    results = live.ResultList(progress)
    build_failed = False
    try:
        check(results, "detected as ft_printf", True)
        progress.stage("Header, README and Norm")
        submission_checks(proj, root, results, o.no_norm)
        progress.stage("Makefile and archive checks")
        if not make_checks(proj, results):
            build_failed = True
        elif not static_checks(proj, results):
            build_failed = True
        elif cats != {"project"}:
            def suite(categories):
                progress.stage("Compiling %s test harness" % ("bonus" if "bonus" in categories else "mandatory"))
                binary, log = build(root, proj)
                if not binary:
                    results.append(PR("harness compilation", "FAIL", "linked harness", tail(log)))
                    return False
                merged = {}
                rank = {"PASS": 0, "INFO": 1, "WARN": 2, "FAIL": 3, "LEAK": 4, "MEMORY": 4, "TIMEOUT": 5, "CRASH": 5}
                for i in range(o.runs):
                    seed = (o.seed + i * 0x9E3779B9) & 0xffffffff
                    progress.stage("%s · run %d/%d · seed 0x%x" % ("Bonus" if "bonus" in categories else "Mandatory", i + 1, o.runs, seed))
                    rows, err = harness.run_harness(binary, root, ["ft_printf"], categories, o.probe_ub,
                        o.stress, seed, o.timeout, valgrind=o.valgrind,
                        poison=[0xA5,0xFF,0x01,0x7F,0x5A,0xC3][i % 6], front=not o.no_front, progress=progress)
                    if not rows:
                        results.append(PR("harness execution", "FAIL", "test results", err or "no results"))
                        return False
                    for row in rows:
                        if len(categories) > 1 and row.cat == "printf":
                            row.cat = "bonus"
                            row.name = "mandatory regression: " + row.name
                        key = (row.cat, row.name)
                        old = merged.get(key)
                        if row.status not in ("PASS", "INFO"):
                            row.hint += " [seed 0x%x]" % seed
                        if old:
                            row.checks += old.checks
                            if rank.get(row.status, 3) < rank.get(old.status, 3):
                                old.checks = row.checks
                                continue
                        merged[key] = row
                results.extend(merged.values())
                return True
            if not suite(["printf"]):
                build_failed = True
            if o.bonus:
                if report.failed(results, o) or build_failed:
                    results.append(PR("bonus", "SKIP", "mandatory passed", "mandatory failed"))
                else:
                    rc, log = run(["make", "bonus"], cwd=proj, timeout=240)
                    check(results, "make bonus", rc == 0, "exit 0", tail(log))
                    if rc == 0 and static_checks(proj, results):
                        if not suite(["printf", "bonus"]):
                            build_failed = True
        _, cc = run(["cc", "--version"])
        meta = dict(version=__version__, path=str(path), sandbox=str(root), cc=cc.splitlines()[0] if cc else "cc",
                    seed=o.seed, project="ft_printf", subject="12.1", archive=ARCHIVE, categories=["printf", "bonus"])
        progress.finish()
        if o.json:
            print(json.dumps({"meta": meta, "results": [x.to_dict() for x in results], "summary": report.counts(results)}, indent=1))
        else:
            print(report.render(results, o, meta, time.time() - start)[0])
        return 2 if build_failed else int(report.failed(results, o))
    finally:
        if o.keep_sandbox:
            sys.stderr.write("sandbox kept: %s\n" % root)
        else:
            shutil.rmtree(root, ignore_errors=True)
