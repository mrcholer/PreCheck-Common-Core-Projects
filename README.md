# PreCheck — Common Core Projects

A local, Linux-first testing toolkit for 42 students. PreCheck builds a copy of your project, checks submission requirements and runs isolated C tests to help you find bugs before peer evaluation.

## Supported projects

| Project | Subject version | Status |
|---|---|---|
| Libft | 19.3 | Available |
| ft_printf | 12.1 | Implemented on this branch — runtime validation pending |

PreCheck is an independent learning tool, not an official 42 evaluator or a guarantee of passing.

## Quick start

```sh
git clone https://github.com/mrcholer/PreCheck-Common-Core-Projects.git
cd PreCheck-Common-Core-Projects
make
```

No sudo required. Ensure `~/.local/bin` is in your PATH, or run `./prtest` directly.

### Installation and updates

Run these targets from the PreCheck checkout, not from your student project.

| Command | Action |
|---|---|
| `make` / `make update` | Fetch, show incoming commits, pull the current branch with `--ff-only`, and install using the updated Makefile |
| `make check-updates` | Fetch and show incoming commits without modifying the working tree |
| `make install` | Check dependencies and install the current checkout (offline) |
| `make uninstall` | Remove only this checkout's launcher symlink |
| `make check` | Check dependencies and CLI version |
| `make test` | List printf tests and run the printf harness smoke test |
| `make version` | Print the checkout version |
| `make help` | List targets |

The update command does not reset local changes, force-pull, or switch branches.
A divergent branch or missing upstream must be resolved manually. The installed
launcher points at this checkout, so keep the repository in a stable location.
Use `make install PREFIX=/custom/path` to choose another installation prefix.
The legacy `install.sh` delegates to Make for compatibility.

To install the ft_printf feature branch before it is merged:

```sh
git fetch origin
git switch feat/printf-precheck
make install
```

Afterward, run `make` (or `make update`) from that checkout. It checks for new commits, pulls all tracked updates, and then installs using the freshly updated Makefile. If there is no network connection, use `make install` to install your existing checkout.

### Libft

```
prtest libft .                      # test the Libft in the current directory
prtest libft . --function ft_strlen # or: -f strlen,split
prtest libft . --category memory    # ctype|string|memory|convert|alloc|output|list|project
prtest libft . --verbose            # list every test
prtest libft . --failed-only        # hide passing functions
```

Default timeout is 10 s per test (`--timeout`). Requirements: Linux, `cc`, `make`, `nm`, `ar`, Python ≥ 3.8 (standard library only).
Optional: `valgrind`, `norminette`. Install: `make install` (symlink in `~/.local/bin`, no sudo).

**PreCheck does not intentionally modify your submission files.** Your repo is copied to `/tmp/prtest-XXXX`, *your* Makefile is run there,
and the resulting `libft.a` is what gets tested. Nothing is fixed or rewritten for you. This copy is not a security sandbox: only test projects and Makefiles you trust.

## ft_printf — test profile

The ft_printf profile targets subject v12.1. The profile includes the following checks. Runtime regression validation is pending.

| Area | Checks |
|---|---|
| Literal text and `%%` | Empty formats, adjacent percent escapes, mixed text |
| `%c` and `%s` | All byte values, embedded NUL output, empty and long strings, read-only guarded inputs |
| `%d`, `%i` | Zero, negative values, INT_MIN and INT_MAX |
| `%u`, `%x`, `%X` | UINT_MAX, hexadecimal case, digit boundaries |
| `%p` | Valid stack/heap pointers and platform-specific NULL representation |
| Variadic arguments | Mixed types, 40+ arguments, repeated calls |
| Output | Byte-for-byte libc comparison and independent return-count comparison |
| Robustness | Seeded fuzzing, allocation tracking, write errors, timeout and crash isolation |
| Submission | Makefile rules, archive at repository root, header prototype, allowed external symbols, README and Norm |

The required archive is `libftprintf.a`, and the root header is `ft_printf.h` with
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

### Live testing

Libft and printf use the same live progress protocol. Libft cases are grouped
by category and function, preserving the original registration order within each
function. A run shows the number of selected base cases, the current case,
conditional front-guard passes (counted separately from the base total), exact
verdicts, assertion counts, timings and a running heartbeat every second while
a long case is still executing. Heartbeats report elapsed time, not fabricated
assertion progress. Missing Libft symbols are reported immediately. A truncated
harness protocol is rejected instead of reporting a false pass.

```sh
prtest libft .
prtest libft . -f strlen,split --live
prtest libft . -c memory --stress --live
prtest libft . --runs 3 --live
prtest libft . --no-live
prtest libft . --json --live
```


Progress is enabled by default for text reports. Each project check and
harness case is shown as it runs, with its real verdict, elapsed test time,
individual check count and failure details. Repeated runs show their seed.

```sh
prtest printf .                 # live by default
prtest libft . --live            # force live progress
prtest printf . --bonus --live
prtest printf . --no-live        # final report only
prtest printf . --json          # machine-readable output, no progress
prtest printf . --json --live   # JSON on stdout, progress on stderr
```

Live progress is written to stderr and flushed immediately. The final report
remains on stdout. `--failed-only` hides passing case progress.
Run `make` in the tester checkout to receive the latest version.

### Shared engine improvements

- Automatic printf detection and isolated subject profiles.
- Fail on missing mandatory symbols or incomplete harness results.
- Consistent strict-mode exit codes in JSON and terminal output.
- Bounded output and clearer crash/timeout diagnostics.
- A printf harness smoke test; broader mutation and regression validation remains pending.

## How big is the Libft test suite?

About **440 named tests**; most are loops, so the reference library goes through **~52 million individual checks** in ~20 s
(`--runs 3` ≈ 156 million with different seeds and heap-fill patterns). Four layers per function:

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
                 →  compile C harness against libft.a  →  fork one process per test  →  report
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

## Other options

`--runs N` repeats the suite with different seeds and heap-poison bytes (0xA5, 0xFF, 0x01, ...); `--opt 2|3` also tests your sources
recompiled at -O2/-O3 (finds optimizer-dependent bugs); `--no-front` skips the guard-before-data pass;
`--sanitize` recompiles your `ft_*.c` with ASan+UBSan and tests those (finds UB in *your* code on valid inputs);
`--valgrind` runs the harness under valgrind; `--stress` adds heavy tests (200 000-node lists);
`--seed N` reproduces a random run; `--json`; `--no-color`; `--no-norm`; `--list`; `--keep-sandbox`.

## Validating prtest itself

```
prtest --selftest
```
Runs a known-good reference Libft (`selftest/golden/`, must pass, also under ASan/UBSan) and **70 mutants**
(`selftest/mutants.py`: off-by-one, missing NUL, leak-on-failure, unsigned/signed mix-ups, and bugs that only trigger for one value, for long inputs, or for a 0xFF delimiter). Every mutant must be caught.
`examples/broken_libft/` is a project with several deliberate bugs; try `prtest libft examples/broken_libft`.

> **42 note:** `selftest/golden/` is a complete reference implementation used *only* to validate the tester.
> The AI chapter of your subject asks you to build Libft yourself and be able to explain it — don't copy from it,
> and feel free to delete `selftest/golden` (and `--selftest`) from your own copy.

## Known limitations

* Linux only (`--wrap` is GNU ld). macOS needs a different interposition mechanism.
* `--valgrind` and the `norminette` integration are implemented but were **not exercised** in the environment this
  was built in (neither tool was installed there). ASan/UBSan mode and everything else were run.
* Over-read detection is probabilistic by nature: aligned word-sized reads that stay inside one page can't be caught.
* Tier-"convention" cases are judgement calls; check the hint before assuming a warning is a bug.
* `--only functional|leaks|…` from the design doc is not implemented; use `--category` / `--function`.
* Your Makefile runs for real inside the sandbox; a Makefile with an unsafe `rm -rf $(UNSET)/` could still do damage.
* No `restrict`/C99 check on `.c` files beyond the header; no bonus profile (v19.3 has no bonus part).

## Layout

```
prtest                  launcher            prtest_core/   Python (cli, project checks, harness driver, report, spec)
harness/                C harness: run.c (fork runner), alloc.c (allocator/guards/injection), libft/t_*.c (tests)
selftest/               golden reference + mutants + runner   examples/   broken sample project   docs/DESIGN.md
```


