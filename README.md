# PreCheck — Common Core Projects

**Local testing for 42 Common Core · v0.4.1**

PreCheck is a Linux-first testing toolkit for 42 students. It checks your submission, builds a temporary copy with your own Makefile, and runs isolated C tests against the resulting library. Follow the results live in the [desktop app](#desktop-app) or your terminal.

- Libft and ft_printf subject-specific testing
- Live results, failure diagnostics, test timing and assertion counts
- Differential, exhaustive and randomized testing
- Guard pages, allocation tracking and failure injection
- No sudo or third-party Python packages required

[Desktop app](#desktop-app) · [Installation](#installation-and-updates) · [Libft](#libft) · [ft_printf](#ft_printf--test-profile) · [Live testing](#live-testing) · [Options](#command-reference) · [Self-tests](#validating-prtest-itself)

[![PreCheck Desktop with Libft selected in the Common Core project explorer and all eight check suites listed](docs/precheck-desktop.jpg)](docs/precheck-desktop.jpg)

*To see how PreCheck reports failures, select **Libft**, choose **Try example**, then click **Run checks**.*

## Supported projects

| Project | Subject | Profile | Live mode | Deep testing |
|---|---|---|---|---|
| Libft | v19.3 | `libft` | Default | `--stress --runs 3` |
| ft_printf | v12.1 | `printf` / `ft_printf` | Default | `--deep` / `--stress` |

Both profiles are implemented on the default branch. Full regression validation of the latest changes is still pending.

PreCheck is an independent learning tool, not an official 42 evaluator or a guarantee of passing.

## Desktop app

PreCheck Desktop is a native Rust/egui project explorer for Linux. Use **Ctrl K**
to find a project, select **Open folder** to link your project root, then choose
a mode and **Run checks**. The **Output** tab streams the local tester log.
Expand a suite to see individual cases and failure details.

The list follows the classic 42 Common Core ranks 00–06, including alternative
branches and exams. Your campus requirements may differ. Libft and ft_printf use
the existing Python/C tester. The other projects have manual review checklists.
**Mark complete** records your own progress independently of test results.
Folder links and checklist choices live in
`$XDG_CONFIG_HOME/precheck/workspace.json` (default `~/.config/precheck/workspace.json`).
Unlinking a folder leaves its files intact. Reports last for the current session.

**Only run trusted projects.** PreCheck executes the project's Makefile and code
on your machine. A temporary copy provides no security isolation.

### Install and open PreCheck

From the repository root in a Linux desktop session, run

```sh
make desktop
```

This command checks Cargo and rustc, builds the app, installs it for your
user and opens it. After that, search for **PreCheck** in your applications
menu. You can launch it there even after moving the checkout. Run
`make desktop` again after pulling updates.

The first build needs internet access, Python 3.8+, `cc`, `make`, `nm` and `ar`.
The app requires a graphical session with OpenGL. No sudo is needed.

- If both Rust tools are 1.90 or newer, PreCheck uses them. Compatible
  `CARGO` and `RUSTC` overrides take priority.
- If your tools are old (for example, Cargo 1.75), PreCheck looks for a
  compatible user toolchain. If necessary, it installs Rust 1.90.0 with
  rustup's minimal profile. Without rustup, it downloads the official
  installer over HTTPS, checks its SHA-256 digest and keeps a private
  toolchain under `$XDG_DATA_HOME/precheck/rust`. System Rust and shell
  startup files stay unchanged.
- The app, icon and tester live in `$XDG_DATA_HOME/precheck/app`. The menu
  entry is `$XDG_DATA_HOME/applications/precheck.desktop`. The data directory
  defaults to `~/.local/share`. Without a display, setup finishes and prints
  the launch path.

The terminal-only `prtest` command does not require Rust.

```sh
make desktop-install  # install or refresh the menu entry without opening a window
make desktop-build    # build desktop/target/release/precheck
make desktop-test     # test setup and the Libft and ft_printf runners
```

The bundled Inter fonts are distributed under the [SIL Open Font License](desktop/assets/Inter-LICENSE.txt).

## Installation and updates

```sh
git clone https://github.com/mrcholer/PreCheck-Common-Core-Projects.git
cd PreCheck-Common-Core-Projects
make
```

No sudo required. Ensure `~/.local/bin` is in your PATH, or run `./prtest` directly.

### Makefile commands

Run these targets from the PreCheck checkout, not from your student project.

| Command | Action |
|---|---|
| `make` / `make update` | Fetch, show incoming commits, pull the current branch with `--ff-only`, and install using the updated Makefile |
| `make check-updates` | Fetch and show incoming commits without modifying the working tree |
| `make desktop` | Set up Rust, install PreCheck in the app menu and open it |
| `make desktop-install` | Install the desktop app without launching it |
| `make install` | Check dependencies and install the current checkout (offline) |
| `make uninstall` | Remove only this checkout's launcher symlink |
| `make check` | Check dependencies and CLI version |
| `make test` | List printf cases and run printf and Libft live-harness smoke tests |
| `make version` | Print the checkout version |
| `make help` | List targets |

The update command does not reset local changes, force-pull, or switch branches.
A divergent branch or missing upstream must be resolved manually. The installed
launcher points at this checkout, so keep the repository in a stable location.
Use `make install PREFIX=/custom/path` to choose another installation prefix.
The legacy `install.sh` delegates to Make for compatibility.

### Updating an existing installation

From the PreCheck repository:

```sh
make
prtest --version
```

The default target checks upstream commits, displays incoming changes, pulls
with `--ff-only`, and invokes installation using the newly updated Makefile.
It never force-pulls or switches branches. If you are still using an old
feature branch, switch to `main` first:

```sh
git fetch origin
git switch main
make
```

If your shell cannot find the launcher, add the following to your shell
configuration (or execute it for the current session):

```sh
export PATH="$HOME/.local/bin:$PATH"
```

## Libft

Run these commands from your Libft project directory (not the tester checkout).

```sh
prtest libft .                      # full suite, live by default
prtest libft . -f strlen,split       # selected functions
prtest libft . -c memory             # selected category
prtest libft . --stress --runs 3     # heavy tests with multiple seeds
prtest libft . --sanitize            # ASan + UBSan
prtest libft . --valgrind            # requires Valgrind
prtest libft . --verbose             # detailed final report
prtest libft . --failed-only         # suppress passing case progress
prtest libft --list                  # list available tests
```

| Category | Scope |
|---|---|
| `ctype` | Character classification and case conversion |
| `string` | String lengths, searching, copying and comparison |
| `memory` | Memory operations and allocation |
| `convert` | Integer/string conversion |
| `alloc` | Allocating string helpers |
| `output` | File-descriptor output |
| `list` | Linked lists |
| `project` | Submission and build checks |

Libft does not use the printf-only `--deep` or `--bonus` switches. Use
`--stress` with `--runs N` for deeper Libft testing.

Default timeout is 10 s per test (`--timeout`). Requirements: Linux, `cc`, `make`, `nm`, `ar`, Python ≥ 3.8 (standard library only).
Optional: `valgrind`, `norminette`. Install: `make install` (symlink in `~/.local/bin`, no sudo).

**PreCheck does not intentionally modify your submission files.** Your repo is copied to `/tmp/prtest-XXXX`, *your* Makefile is run there,
and the resulting `libft.a` or `libftprintf.a` is what gets tested. Nothing is fixed or rewritten for you. This copy is not a security sandbox: only test projects and Makefiles you trust.

## ft_printf — test profile

The ft_printf profile targets subject v12.1. The profile includes the following checks. Runtime regression validation is pending.

| Area | Checks |
|---|---|
| Literal text and `%%` | Empty formats, adjacent percent escapes, mixed text |
| `%c` and `%s` | All byte values, embedded NUL output, empty and long strings, read-only guarded inputs |
| `%d`, `%i` | Zero, negative values, INT_MIN and INT_MAX |
| `%u`, `%x`, `%X` | UINT_MAX, hexadecimal case, digit boundaries |
| `%p` | Valid stack/heap pointers and platform-specific NULL representation |
| Variadic arguments | Mixed types, up to 64 arguments in one call, repeated calls |
| Output | Byte-for-byte libc comparison and independent return-count comparison |
| Robustness | Seeded fuzzing, allocation tracking, write errors, timeout and crash isolation |
| Submission | Makefile rules, archive at repository root, header prototype, allowed external symbols, README and Norm |

The required root archive is `libftprintf.a`. The header `ft_printf.h` declares
`int ft_printf(const char *, ...);`. The subject allows nested C/header files and
a bundled Libft. External functions are limited to `malloc`, `free`, `write`,
`va_start`, `va_arg`, `va_copy`, and `va_end` (the last four are normally macros).

### Bonus checks

Width, precision, left alignment (`-`), zero padding (`0`), alternate form (`#`),
positive signs (`+`) and space flags, including defined combinations.
Bonus testing is opt-in and gated by mandatory success. Invalid formats and
mismatched arguments must not be treated as mandatory failures; NULL strings are
a platform convention rather than an ISO C requirement.

### Usage

```sh
prtest printf .
prtest ft_printf . --bonus
prtest printf . --runs 3 --stress
prtest printf . --verbose
prtest printf . --failed-only
prtest printf . --json
prtest printf --list
prtest printf . --valgrind
```

`--sanitize` and `--opt` are not supported for printf yet; testing uses your actual built archive. `--valgrind` requires Valgrind. If Norminette is absent, printf reports a skip. Libft options remain unchanged.

### Deep testing

```sh
prtest printf . --deep                 # exhaustive tests, at least three seeded runs
prtest printf . --deep --bonus         # mandatory, then bonus
prtest printf . --stress --runs 1      # one exhaustive pass
prtest printf . --deep --runs 5 --timeout 30
prtest printf . --deep --valgrind --timeout 120
prtest printf . --deep --seed 0x1234
```

The regular suite now includes independent conversions, decimal and hexadecimal
digit transitions, bit patterns, 729 short text/percent formats, binary output,
guarded read-only strings and formats across page boundaries, randomized mixed
formats, 64 correctly typed arguments, 512 pointer offsets, and repeated calls.
Write-error tests exercise closed stdout, broken pipes and a full device, then
verify that the next call succeeds.

Stress mode adds an exhaustive 65,536-case numeric sweep (all 16-bit signed
and unsigned values, five conversions per call), split into eight isolated
shards; 1 MiB literal and string output; and allocation-failure/recovery probes.
The latter are convention warnings, since the subject does not specify an
allocation-failure policy. Each deep run repeats the exhaustive suite and changes
the random seed and allocator poison pattern. No undefined variadic argument
types or malformed formats are required to pass.

The optional bonus suite adds 3,564 signed-format combinations, 2,100
unsigned/hex-format combinations, precision-limited nonterminated guarded
strings, character/string widths, and (under stress) 70,000-column widths
and precisions. Runtime and assertion counts depend on guard passes, early
failures and selected options. Valgrind is optional and substantially slower;
source recompilation under ASan/UBSan is still unsupported for printf.

## Live testing

Both projects stream their results by default. You can see the active
category and function, planned base cases, current test, elapsed time, assertion
counts and each verdict as it becomes available.

```sh
prtest libft .
prtest printf .
prtest libft . -f strlen,split --live
prtest libft . -c memory --stress --live
prtest printf . --deep --bonus --live
```

### Example terminal session

Illustrative output, not a measured test run:

```text
== Libft tests · run 1/1 · seed 0x2f9c41aa ==
  Planned: 120 base test cases (+ conditional front-guard passes)

  -- string / ft_strlen --
  [RUN] [1/120] basic string length
  [PASS] [1/120] ft_strlen / basic string length · 8 checks · 0.01s
  [RUN] [2/120] exhaustive inputs
  [RUNNING 1.0s] ft_strlen / exhaustive inputs
  [PASS] [2/120] ft_strlen / exhaustive inputs · 100,000 checks · 1.12s
  [RUN] [2/120] exhaustive inputs [front guard]
  [PASS] [2/120] [guard] ft_strlen / exhaustive inputs [front guard]
```

Libft groups cases by category and function, preserving registration order
within each function. The denominator counts selected **base cases**; optional
front-guard passes repeat the base index, so the total number of executed
cases can exceed the planned count. Each long-running case produces a heartbeat
approximately once per second while the protocol is silent. It reports elapsed
time, not a guessed completion percentage or live assertion count.

Missing Libft symbols are displayed immediately. If the harness stops before
all planned base cases finish, the run is rejected rather than silently passing.

### Output modes

| Option | Behavior |
|---|---|
| Default / `--live` | Stream progress and print final report |
| `--no-live` | Final report only |
| `--failed-only` | Hide passing test progress and passing function summaries |
| `--verbose` | Include each case in the final report |
| `--json` | Machine-readable final output, no live progress by default |
| `--json --live` | JSON on stdout; progress on stderr |
| `--no-color` | Disable ANSI colors |

```sh
prtest libft . --json --live > libft-report.json
prtest printf . --json --live > printf-report.json
```

Live progress is flushed to stderr immediately and the final report is written
to stdout. Repeated runs display their seeds; failures display the call,
expected and actual values, and hints where available.

## Shared engine improvements

- Automatic printf detection and isolated subject profiles.
- Fail on missing mandatory symbols or incomplete harness results.
- Consistent strict-mode exit codes in JSON and terminal output.
- Bounded output and clearer crash/timeout diagnostics.
- Printf oracle/mutation smoke tests, Libft streamed-protocol tests, and live heartbeat/timeout tests. Full regression validation remains pending.

## How big is the Libft test suite?

About **440 named tests**; most are loops, so the reference library goes through **~52 million individual checks** in ~20 s
(`--runs 3` ≈ 156 million with different seeds and heap-fill patterns). Five testing layers:

1. **Behaviour tests**: the cases from the subject / man page (normal, edge, boundary).
2. **Exhaustive tests** over small input spaces: every string over `{a,b}` up to length 9 x every search value (`strchr`), every `(src, dst, n)`
   overlap (`memmove`), all 9 331 short strings over `{' ','+','-','0','5','a'}` (`atoi`), every integer in -100000..100000 (`itoa`), every
   string over `{',','a','b'}` up to length 8 (`split`), every `(nmemb, size)` in 0..24 (`calloc`), all trim/set combinations (`strtrim`), ...
3. **Randomized differential fuzzing** against libc or a reference model (fixed seed, `--seed` / `--runs`): up to 100 000 inputs per function,
   strings up to 5000 bytes, all alignments, bytes 0x80..0xFF, page-boundary sweeps.
4. **Deep tests** for the bugs that normal tests miss:
   * **Guard page BEFORE the data**: every test that uses guarded buffers is run a second time with the buffer at the *start* of its page
     (`[front guard]` variants). Catches reading/writing before the start (`s1[-1]` in `ft_strtrim("")`, backwards scans in `ft_strrchr`, ...).
   * **Read-only memory**: `const` inputs (and whole `t_list` nodes for `ft_lstsize/last/iter/map`) live in `PROT_READ` pages; any write crashes.
   * **Hidden state / re-entrancy**: 100-400 results alive at once must stay correct and distinct (no static buffers), results must not alias
     the input (input overwritten afterwards), callbacks that call the same function again (`strmapi`-in-`strmapi`, `lstclear`-in-`del`, ...),
     and `nm` flags mutable `static` variables.
   * **Huge inputs with a 1 MiB stack**: 8 MiB strings, 32 MiB blocks, 100 000-node lists. Recursive implementations crash,
     quadratic ones time out; indices on 300 000-char strings catch `unsigned short` truncation.
   * **Aliasing**: `ft_strjoin(s, s)`, `ft_strtrim(s, s)`, `ft_strncmp(s, s, n)`, `ft_memmove(p, p, n)`, ...
   * **Cascading allocation failure**: every allocating function is run with malloc #k failing, and also with #k *and every later malloc*
     failing (an error path that itself allocates crashes here).
   * **Write errors**: `put*_fd` on a closed pipe must return instead of retrying forever.
   * **Over-allocation** (`ft_substr(s, 1, 1000000)` must not malloc a megabyte), exact byte-difference results of `strncmp/memcmp` (man page).
5. **Project checks**: Makefile (relink, `-j8`, `make -C`, stale `.o` after editing a `.c` or `libft.h`, `fclean` leftovers, wildcards),
   unused files / folders, README format, libc calls in the source, hidden statics, globals, forbidden externals, header vs subject prototypes,
   norminette (or an approximate "Norm-lite" when it is not installed).

Not tested on purpose: anything that is undefined behaviour (see tiers below).

## How it works

```
prtest (Python)  →  copy repo to sandbox  →  run YOUR Makefile  →  nm / header / Makefile checks
                 →  compile C harness against project archive  →  fork tests  →  live events + report
```

* **The harness does not use your `libft.h`.** It has its own subject-derived prototypes (so a wrong
  prototype in your header can't silently make the tests pass). A separate check compiles your header
  against the subject's prototypes and reports conflicts (e.g. `ft_lstsize` must return `unsigned int` in v19.3).
* **Every test runs in its own forked process** with a timeout (`--timeout`, default 10 s), memory limit,
  and its own stdout/stderr (leftover debug prints are reported as warnings). Crashes become `CRASH`, hangs `TIMEOUT`.
* **Instrumented allocator** (linker `--wrap` of `malloc/free/calloc`, only for *your* code):
  every block sits against a `PROT_NONE` guard page (overflow = immediate fault), fresh memory is poisoned `0xA5`
  (a "calloc" that forgot to zero is caught), freed blocks become inaccessible (use-after-free faults),
  double / invalid frees are reported, and leaks are listed per test.
* **Allocation-failure injection** (`[inject]` tests): for each allocating function the test counts the mallocs,
  then re-runs with malloc #1, #2, … #N returning `NULL`. Expected: `NULL` returned, nothing leaked, no crash.
  This is where `ft_split` / `ft_lstmap` usually break.
* **Guard-page input buffers**: inputs end exactly at an unmapped page, so reading past a NUL / past `n` crashes.
  Output buffers are surrounded by canary bytes.
* **Libc isn't blindly trusted.** `ft_is*` must return exactly `1`/`0`; `strlcpy/strlcat/strnstr` use BSD semantics
  (not in glibc); comparison functions compare the *sign*; `calloc(0, x)` must return a unique freeable pointer.

### Verdict tiers

| Tier | Meaning | Result |
|---|---|---|
| spec | stated by the subject / man page | `FAIL` |
| convention | not stated, but evaluators usually expect it (e.g. `ft_lstsize(NULL) == 0`, `ft_substr` with `start > len` → `""`) | `WARN` (`--strict` → fail) |
| undefined | UB in libc too (`ft_strlen(NULL)`, overlapping `memcpy`) | never run; `--probe-ub` runs them as `INFO` |

Exit codes: `0` ok, `1` failures, `2` usage / build / detection error.

## Command reference

| Option | Projects | Purpose |
|---|---|---|
| `-f, --function NAME` | Both | Select functions; comma-separated or repeated |
| `-c, --category NAME` | Both | Select supported categories |
| `--stress` | Both | Enable heavier tests |
| `--runs N` | Both | Repeat with different seeds and heap poison |
| `--seed N` | Both | Reproduce a random run (decimal or hex) |
| `--timeout N` | Both | Per-test timeout in seconds (default 10) |
| `--no-front` | Both | Skip conditional front-guard passes |
| `--strict` | Both | Make convention warnings fail |
| `--probe-ub` | Both | Run registered undefined-behavior probes as information |
| `--valgrind` | Both | Run with Valgrind, if installed |
| `--no-norm` | Both | Disable Norm checks |
| `--list` | Both | List cases without building a submission |
| `--keep-sandbox` | Both | Retain the temporary project for investigation |
| `--sanitize` | Libft | Recompile with ASan/UBSan |
| `--opt 1\|2\|3\|s` | Libft | Test sources recompiled at selected optimization |
| `--deep` | ft_printf | Enable stress and at least three runs |
| `--bonus` | ft_printf | Build and test bonus after mandatory tests pass |

Use `prtest --help` for all options. For printf, supported function filters
are `printf` and `ft_printf`; categories are `printf` and `project`.
The bonus option cannot be combined with function/category filters.

## Validating prtest itself

From the PreCheck checkout:

```sh
make test
python3 -m unittest selftest.test_live
python3 -m unittest selftest.test_printf
prtest --selftest
```

The first three commands exercise the printf oracle, deliberately faulty
implementations, live streaming, heartbeat, timeout and Libft protocol
behavior. `prtest --selftest` runs the larger Libft validation suite.
Runs a known-good reference Libft (`selftest/golden/`, must pass, also under ASan/UBSan) and **70 mutants**
(`selftest/mutants.py`: off-by-one, missing NUL, leak-on-failure, unsigned/signed mix-ups, and bugs that only trigger for one value, for long inputs, or for a 0xFF delimiter). Every mutant must be caught.
`examples/broken_libft/` is a project with several deliberate bugs; try `prtest libft examples/broken_libft`.

> **42 note:** `selftest/golden/` is a complete reference implementation used *only* to validate the tester.
> The AI chapter of your subject asks you to build Libft yourself and be able to explain it — don't copy from it,
> and feel free to delete `selftest/golden` (and `--selftest`) from your own copy.

## Known limitations

* Linux only (`--wrap` is GNU ld). macOS needs a different interposition mechanism.
* `--valgrind` and the `norminette` integration are implemented but were **not exercised** in the environment this
  was originally built in (neither tool was installed there). Latest runtime regression validation is pending.
* Over-read detection is probabilistic by nature: aligned word-sized reads that stay inside one page can't be caught.
* Tier-"convention" cases are judgement calls; check the hint before assuming a warning is a bug.
* `--only functional|leaks|…` from the design doc is not implemented; use `--category` / `--function`.
* Your Makefile runs for real inside the sandbox; a Makefile with an unsafe `rm -rf $(UNSET)/` could still do damage.
* Libft's source-level `restrict`/C99 checks are limited; Libft v19.3 has no separate bonus profile.
* ft_printf does not yet support source recompilation with `--sanitize` or `--opt`.
* Large exhaustive suites may require a longer per-test timeout, especially under Valgrind.

## Layout

```text
PreCheck-Common-Core-Projects/
├── Makefile                 Installation, updates and smoke tests
├── prtest                   CLI launcher
├── install.sh               Legacy compatibility wrapper
├── prtest_core/
│   ├── cli.py               CLI and Libft orchestration
│   ├── printf.py            ft_printf profile
│   ├── live.py              Live progress renderer
│   ├── harness.py           C build and streamed protocol
│   ├── project.py           Libft submission checks
│   ├── spec.py              Libft subject declarations
│   └── report.py            Final report
├── harness/
│   ├── run.c                Fork-isolated runner
│   ├── alloc.c              Allocation tracking and guard buffers
│   ├── libft/               Libft C tests
│   └── printf/              Standard and deep printf C tests
├── selftest/                Oracle, mutation and streaming tests
├── examples/                Deliberately broken sample project
└── docs/DESIGN.md           Design notes
```
