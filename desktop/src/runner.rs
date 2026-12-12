//! prtest emits human-readable progress on stderr and a final JSON report on stdout.
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use serde::Deserialize;
use std::{
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

pub fn root() -> &'static Path {
    // A distributable places the binary alongside prtest. Cargo builds use the source tree.
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_owned))
            .filter(|dir| dir.join("prtest").is_file())
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .unwrap()
                    .to_owned()
            })
    })
}

#[derive(Deserialize, Debug)]
pub struct Row {
    pub func: String,
    pub cat: String,
    pub name: String,
    pub status: String,
    pub call: String,
    pub expected: String,
    pub actual: String,
    pub hint: String,
}

impl Row {
    pub fn failed(&self) -> bool {
        matches!(
            self.status.as_str(),
            "FAIL" | "CRASH" | "TIMEOUT" | "LEAK" | "MEMORY" | "MISSING"
        )
    }
}

#[derive(Deserialize, Debug)]
pub struct Report {
    pub results: Vec<Row>,
}

fn parse(bytes: &[u8], code: Option<i32>) -> Result<Report, String> {
    let mut report: Report = serde_json::from_slice(bytes).map_err(|_| {
        let msg = String::from_utf8_lossy(bytes);
        if msg.trim().is_empty() {
            String::from("No report returned. Check the output for details.")
        } else {
            msg.into_owned()
        }
    })?;
    // Exit 1 is an ordinary failing suite. printf also emits JSON on build failure (2).
    if report.results.is_empty()
        || !matches!(code, Some(0..=2))
        || (code != Some(0) && !report.results.iter().any(Row::failed))
    {
        return Err(format!("Incomplete check run (exit {code:?})."));
    }
    report.results.sort_by_key(|r| !r.failed());
    Ok(report)
}

enum Event {
    Line(String),
    Finished(Result<Report, String>),
}

pub struct Run {
    pub mode: &'static str,
    pub log: Vec<String>,
    pub outcome: Option<Result<Report, String>>,
    pub duration: Duration,
    pub stopping: bool,
    start: Instant,
    events: Receiver<Event>,
    stop: Sender<()>,
}

impl Run {
    pub fn start(
        profile: &'static str,
        path: PathBuf,
        (mode, flag): (&'static str, &'static str),
    ) -> Self {
        let (tx, events) = mpsc::channel();
        let (stop, cancel) = mpsc::channel();
        thread::spawn(move || {
            let result = execute(profile, &path, flag, &tx, cancel)
                .unwrap_or_else(|err| Err(format!("Could not run prtest: {err}")));
            let _ = tx.send(Event::Finished(result));
        });
        Self {
            mode,
            log: vec![],
            outcome: None,
            start: Instant::now(),
            duration: Duration::ZERO,
            stopping: false,
            events,
            stop,
        }
    }

    pub fn stop(&mut self) {
        let _ = self.stop.send(());
        self.stopping = true;
    }

    pub fn poll(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        self.duration = self.start.elapsed();
        loop {
            match self.events.try_recv() {
                Ok(Event::Line(line)) => self.log.push(line),
                Ok(Event::Finished(result)) => {
                    if let Err(message) = &result {
                        self.log.extend(message.lines().map(str::to_owned));
                    }
                    self.outcome = Some(result);
                    return;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.outcome = Some(Err("Runner stopped unexpectedly.".into()));
                    return;
                }
                Err(mpsc::TryRecvError::Empty) => return,
            }
        }
    }
}

fn execute(
    profile: &str,
    path: &Path,
    flag: &str,
    tx: &Sender<Event>,
    cancel: Receiver<()>,
) -> io::Result<Result<Report, String>> {
    let mut cmd = Command::new(root().join("prtest"));
    cmd.current_dir(root())
        .arg(profile)
        .arg(path)
        .args(["--json", "--live", "--no-color"]);
    if !flag.is_empty() {
        cmd.arg(flag);
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stderr = child.stderr.take().unwrap();
    let progress = tx.clone();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stderr).split(b'\n').map_while(Result::ok) {
            let _ = progress.send(Event::Line(String::from_utf8_lossy(&line).into_owned()));
        }
    });
    let mut stdout = child.stdout.take().unwrap();
    let json = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let mut stopped = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if !stopped && !matches!(cancel.try_recv(), Err(mpsc::TryRecvError::Empty)) {
            // Let the Python runner clean up its isolated harness and temporary directory.
            kill(Pid::from_raw(child.id() as i32), Signal::SIGINT).ok();
            stopped = true;
        }
        thread::sleep(Duration::from_millis(60));
    };
    reader
        .join()
        .map_err(|_| io::Error::other("progress reader failed"))?;
    let bytes = json
        .join()
        .map_err(|_| io::Error::other("report reader failed"))??;
    if stopped {
        return Ok(Err("Checks stopped.".into()));
    }
    Ok(parse(&bytes, status.code()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_reports_never_pass() {
        assert!(parse(br#"{"results":[]}"#, Some(0)).is_err());
        assert!(parse(b"make failed", Some(2)).is_err());
        let report = br#"{"results":[{"func":"ft_strlen","cat":"string","name":"test","status":"PASS","call":"","expected":"","actual":"","hint":""}]}"#;
        assert!(parse(report, Some(0)).is_ok());
        assert!(parse(report, Some(1)).is_err());
        assert!(parse(report, None).is_err());
    }

    #[test]
    #[ignore = "requires the Linux prtest toolchain"]
    fn real_printf_failure() {
        let dir = std::env::temp_dir().join(format!("precheck printf {}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("ft_printf.h"),
            "int ft_printf(const char *, ...);\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("stub.c"),
            "int ft_printf(const char *fmt, ...) { (void)fmt; return 0; }\n",
        )
        .unwrap();
        let makefile = "all: libftprintf.a\nlibftprintf.a: stub.c\n\tcc -Wall -Wextra -Werror -c stub.c\n\tar rcs $@ stub.o\nclean:\n\trm -f stub.o\nfclean: clean\n\trm -f libftprintf.a\nre: fclean all\n";
        std::fs::write(dir.join("Makefile"), makefile).unwrap();
        let mut run = Run::start("printf", dir.clone(), ("Standard", ""));
        while run.outcome.is_none() {
            thread::sleep(Duration::from_millis(100));
            run.poll();
        }
        std::fs::remove_dir_all(dir).unwrap();
        let rows = run.outcome.unwrap().unwrap().results;
        assert!(rows.iter().any(|r| r.failed() && r.cat == "printf"));
    }

    #[test]
    #[ignore = "requires the Linux prtest toolchain"]
    fn real_libft_reports() {
        for (folder, fails) in [("examples/broken_libft", true), ("selftest/golden", false)] {
            let mut run = Run::start("libft", root().join(folder), ("Standard", ""));
            while run.outcome.is_none() {
                thread::sleep(Duration::from_millis(100));
                run.poll();
            }
            assert!(run.log.iter().any(|line| line.contains("[RUN]")));
            let rows = run.outcome.unwrap().unwrap().results;
            assert!(rows.len() > 400);
            assert_eq!(rows.iter().any(Row::failed), fails);
        }
    }
}
