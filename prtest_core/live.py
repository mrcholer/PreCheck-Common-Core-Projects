"""Live terminal progress. stdout remains reserved for final reports/JSON."""
import os
import sys
import time


class Progress:
    def __init__(self, opts):
        self.enabled = not opts.list and not opts.selftest and (
            opts.live is True or (opts.live is None and not opts.json))
        self.failed_only = opts.failed_only
        self.color = not opts.no_color and not os.environ.get("NO_COLOR") and sys.stderr.isatty()
        self.start = time.monotonic()
        self.completed = 0
        self.started = None
        self.stream = sys.stderr

    def write(self, text):
        if self.enabled:
            print(text, file=self.stream, flush=True)

    def stage(self, text):
        self.write("\n== %s ==" % text)

    def command(self, cmd):
        if not self.enabled:
            return
        args = [str(x) for x in cmd]
        if os.path.basename(args[0]) in ("cc", "gcc", "clang") and len(args) > 5:
            args = args[:5] + ["..."]
        self.write("  [RUN] " + " ".join(args))

    def begin(self, func, name):
        self.started = time.monotonic()
        if not self.failed_only:
            self.write("  ... %s / %s" % (func, name))

    def result(self, row, test=False):
        if not self.enabled:
            return
        elapsed = time.monotonic() - self.started if test and self.started is not None else None
        if test:
            self.started = None
            self.completed += 1
        if self.failed_only and row.status in ("PASS", "INFO", "SKIP"):
            return
        status = row.status
        if self.color:
            code = "32" if status == "PASS" else "33" if status in ("WARN", "INFO", "SKIP") else "31"
            status = "\033[%sm%s\033[0m" % (code, status)
        label = row.name if row.cat == "project" else "%s / %s" % (row.func, row.name)
        detail = " · %s checks" % format(row.checks, ",") if row.checks else ""
        if elapsed is not None:
            detail += " · %.2fs" % elapsed
        prefix = "#%03d " % self.completed if test else ""
        self.write("  [%s] %s%s%s" % (status, prefix, label, detail))
        if row.status not in ("PASS", "INFO", "SKIP"):
            for key in ("call", "expected", "actual", "hint"):
                value = getattr(row, key, "")
                if value:
                    self.write("       %s: %s" % (key, value.replace("\n", "\n       ")))

    def finish(self):
        self.stage("Finished in %.2fs · %d executed test cases" % (
            time.monotonic() - self.start, self.completed))


class ResultList(list):
    """Emit a project verdict at the moment it is appended."""
    def __init__(self, progress):
        super().__init__()
        self.progress = progress

    def append(self, row):
        super().append(row)
        self.progress.result(row)


_current = None


def configure(opts):
    global _current
    _current = Progress(opts)
    return _current


def command(cmd):
    if _current:
        _current.command(cmd)
