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
        self.active = None
        self.total = None
        self.base_done = 0
        self.guard_done = 0
        self.group = None
        self.statuses = {}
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

    def plan(self, total):
        self.total = total
        self.base_done = self.guard_done = 0
        self.group = None
        self.write("  Planned: %d base test cases (+ conditional front-guard passes)" % total)

    def begin(self, func, name, category=""):
        self.started = time.monotonic()
        self.active = (func, name)
        if not self.failed_only:
            group = (category, func)
            if group != self.group:
                self.group = group
                self.write("\n  -- %s / %s --" % group)
            guard = name.endswith(" [front guard]")
            index = self.base_done if guard else self.base_done + 1
            prefix = "[%d/%d] " % (index, self.total) if self.total is not None else ""
            self.write("  [RUN] %s%s" % (prefix, name))

    def heartbeat(self):
        if self.active and self.started is not None and not self.failed_only:
            self.write("  [RUNNING %.1fs] %s / %s" % (
                time.monotonic() - self.started, *self.active))

    def result(self, row, test=False):
        if not self.enabled:
            return
        elapsed = time.monotonic() - self.started if test and self.started is not None else None
        if test:
            self.started = None
            self.active = None
            self.completed += 1
            if row.name.endswith(" [front guard]"):
                self.guard_done += 1
            else:
                self.base_done += 1
            self.statuses[row.status] = self.statuses.get(row.status, 0) + 1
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
        prefix = ""
        if test:
            prefix = "[%d/%d] " % (self.base_done, self.total) if self.total is not None else "#%03d " % self.completed
            if row.name.endswith(" [front guard]"):
                prefix += "[guard] "
        self.write("  [%s] %s%s%s" % (status, prefix, label, detail))
        if row.status not in ("PASS", "INFO", "SKIP"):
            for key in ("call", "expected", "actual", "hint"):
                value = getattr(row, key, "")
                if value:
                    self.write("       %s: %s" % (key, value.replace("\n", "\n       ")))

    def finish(self):
        self.stage("Finished in %.2fs · %d executed test cases" % (
            time.monotonic() - self.start, self.completed))
        if self.statuses:
            self.write("  " + " · ".join("%s %d" % (key, self.statuses[key])
                                        for key in sorted(self.statuses)))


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
