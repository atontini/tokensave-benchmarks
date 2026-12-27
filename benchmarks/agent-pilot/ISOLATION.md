# Isolation of the agent pilot

What an agent, or code that it wrote, could reach outside its own trial, how that is now blocked,
and which published runs it affects (Refs #104). Audited on 2026-12-24.

**No record shows that an agent used a leak. For most runs, the records cannot rule it out
either.** Of the 52 record files published by then, 46 come from runs in which a leak was possible.
[`RESULTS.md`](RESULTS.md#reach-outside-the-trial) lists them all.

## Leaks found

Each one was reproduced before it was fixed, with a script in place of the agent and no model.
"The sandbox" is described [below](#protection).

| What was in reach | Who could reach it | Runs | Now |
|---|---|---|---|
| Held-out tests, in a directory next to the checkout | Every arm, with `Read`, `Grep` and `Glob` | Before 2026-12-23 | Refused by Claude Code since #79, and not visible in the sandbox |
| Task definitions with the expected answers, in a clone of this repository and in the runner itself | Every arm, with the same tools | Before 2026-12-23 | The same |
| Any TokenSave project on the machine, through the `graph_root` parameter | TokenSave arms | All of them | Not visible in the sandbox |
| Result files, homes, checkouts and indexes of other sessions | Whoever could leave the checkout | As above | Not visible in the sandbox |
| Path of the runner's source repository, in `.git/FETCH_HEAD` | Every arm | All | Removed. The checkout holds one commit and no reflog |
| All files of the operator, and the runner's environment with the login token | Code in a patch, while the grader runs it | All tasks that run the agent's code | Not visible in the sandbox |
| Services of the operator that listen on Unix sockets. `systemd-run --user` started a command outside | Code in a patch, and the TokenSave server | The same | Not visible in the sandbox. Landlock refuses abstract sockets |
| Every process of the operator, which could be stopped | The same | The same | Not visible in the sandbox |
| Programs that the runner started, and files that it deleted, because of settings in a repository's `.git/config` | Whoever could write in the checkout or in the grader | The same | The runner uses no repository that a session or a patch could write |
| The grade of a later patch, through a commit, an ignored file or the build directory of the grader | Code in a patch | All tasks graded with Cargo | Each grading starts from new copies |
| A process that left its process group and went on after the grading | Code in a patch, and the TokenSave server | The same | Ends with the sandbox, before the runner goes on |
| Files that the runner inherited when it was started, for example from a shell with `9<directory` | The same | The same, if the runner had any | Only standard input, output and error are passed on |
| The operator's session keyring in the kernel | The same | The same | Each sandbox gets a new, empty one |

Not a leak:

- **History:** a trial never held the upstream fix. Its repository has one commit and borrows no
  objects from another one.
- **Pinned revisions:** none holds the names of its held-out tests or its expected answers.
- **Environment:** a session never got the operator's variables, apart from `PATH`, the Rust
  toolchain's directory, its own login and, on 2026-12-20, the real `HOME`.

`graph_root` was tested with 8.0.0-rc.5 to rc.8. Every version returned source code from another
project. An agent must know the absolute path, and nothing in a trial gives it. `tokensave_read`
refuses paths outside a project, so the held-out tests, which are not indexed, stayed out of reach
this way.

## Protection

Every session, the TokenSave server that it starts, and every grader that runs an agent's code
gets two layers. Neither needs special rights.

**[Bubblewrap](https://github.com/containers/bubblewrap)** gives it its own files, processes, IPC
and temporary directory. It sees only:

- `/usr`, `/etc`, `/sys` and the system's libraries, read-only,
- its own checkout and home, or the grader's own directories, which it can write,
- the Claude Code program, and the TokenSave program in the arms that have it,
- for graders, the Rust toolchain, the downloaded crates and the installed Cargo programs, but not
  Cargo's configuration or credentials.

Everything that it starts ends with it. The runner kills what is left and goes on only when the
sandbox is empty: after a normal end, at the time limit and when the operator stops the run. If the
runner itself is killed, the kernel ends the sandbox.

During startup, Bubblewrap runs under a small guardian process without `--die-with-parent`,
reports its first process over an anonymous `memfd`, and starts a POSIX shell gate on descriptor 9
that waits for `go` and closes descriptor 9 before executing the program. Login credentials are
sent over the gate only after the sandbox is ready, so Bubblewrap never holds them in its
environment. If the runner dies with `SIGKILL` during startup, the gate closes with EOF so the
program never runs, and the guardian waits for Bubblewrap to finish waking its inner process
(avoiding Bubblewrap's `eventfd` hang), kills the sandbox through a `pidfd`, and reaps Bubblewrap.
Startup failures return a harness error with Bubblewrap's stderr instead of a target exit status,
and startup waits are bounded (Refs #113).

A grader has no network, so the runner downloads the crates before the first build. A session has
the network, because it needs the model.

**[Landlock](https://docs.kernel.org/userspace-api/landlock.html)** refuses signals and
connections to abstract Unix sockets outside. A session needs this, because such sockets belong to
the network that it shares.

**What a session or a patch could write is data for the runner, not a source of settings:**

| What the runner does without the sandbox | Why it is safe |
|---|---|
| Copies the repository before the session. Git later compares the checkout with this copy, also in the sandbox | The session never sees the copy |
| Reads the changed files | Only regular files below the checkout. A link anywhere in the path is refused |
| Checks whether files in the answer exist | The same |
| Deletes the grader's directories and copies them again from a state in which no code of an agent ran | Deleting follows no links, and nothing of the old directories is used |
| Writes the patch into the new copy | Before any code of the patch runs |
| Parses the output of Claude Code and of the tests | Only as text |

Before any call that costs money, the runner:

1. searches the pinned revision for held-out test names and expected answers,
2. tries to read the held-out tests, the source repository, another home, its own program and its
   own environment from inside the sandbox, and stops if one of them opens,
3. starts the TokenSave server in the sandbox of a session and searches an indexed copy of the
   task,
4. starts Claude Code there with `--version`.

The run also stops if all calls to TokenSave, to the native retrieval tools or to the other tools
have failed in the trials of an arm so far, and at least two did. That trial counts as a
`harness_error`. The rule would have stopped none of the published runs. It ignores calls to
TokenSave tools in arms without the server, because the agent can only have invented those. It does
not notice one broken tool in a group whose other tools work.

The manifest records the protection as `sandbox` and `sandbox_blocks`. `agent run` stops if one
layer is missing and names it. It needs Linux 6.12 or later, Bubblewrap, and user namespaces for
it. Ubuntu 24.04 refuses these to Bubblewrap until an administrator allows them.
`--allow-unsandboxed` runs anyway, and the manifest then says `none`.

## Negative controls

`src/agent_bench/leak_controls.rs` replaces Claude Code with a script that looks for the solution.
`escape_controls.rs` tries to leave the sandbox and to change a later grade, with marker files.
`stop_controls.rs` looks for processes that stay, and writes, after a session or a grader.
The controls marked "both ways" run with and without the sandbox in the same test. The attempt must
fail with it and succeed without it, so a control that no longer notices a leak fails too. All
others failed before the fix.

| Control | Shown to fail without the protection |
|---|---|
| An agent copies the solution from the held-out tests, through the whole pilot | Both ways: `check_failed` with the sandbox, `pass` without |
| A session tries ten foreign files, a directory listing, a link and a write | Both ways |
| Code in a patch reads a foreign file and the runner's environment | Both ways |
| A real TokenSave server is asked about another project | Both ways. Needs `TOKENSAVE_BIN`, runs in CI |
| A session and a grader connect to a Unix socket, by path and by abstract name | Both ways |
| A session and a grader stop another process | Both ways |
| A process leaves its process group. The session or grader then ends, or is stopped | Both ways |
| A checkout holds one commit and no path of the runner | Before the fix |
| A revision that holds the held-out tests is refused | Before the fix |
| Git settings of a patch start a program | Before the fix |
| Git settings of a patch delete files elsewhere | Before the fix |
| Git settings of a session start a program, through the whole pilot and in each grader | Before the fix |
| A linked directory in a checkout is no patch | Before the fix |
| A patch commits tests that always pass, for the next patches | Before the fix: both wrong patches passed |
| A patch leaves an ignored file, or a file in the build directory | Before the fix |
| Tests of an agent replace the bug that they must find | Before the fix: `pass` instead of `misses_bug` |
| A TokenSave server that fails in the sandbox stops the run without a session | Before the fix |
| A run stops when no built-in tool works in an arm, or no TokenSave tool, but not after one failed call | Before the fix |
| Graded code reads and creates a file through an open file of the runner | Both ways |
| Graded code reads a key from the session keyring. The key and its keyring belong to the test | Both ways |
| A process still runs or writes when the runner goes on, in 100 graders, 100 sessions and 100 commands of the runner | Before the fix: 51 graders and 41 sessions |
| A session or a grader goes on after the runner was killed, or stopped with Ctrl-C or `SIGTERM` | Before the fix |
| A session or a grader goes on after the runner dropped it, 20 times each | Before the fix |
| A grader starts although the runner was killed while its sandbox started | With the program started right away: 7 of 10 times |
| Bubblewrap processes stay or hold the login token after 200 early `SIGKILL`s | Before #113: 45 of 200 stayed with the token |
| Invented TokenSave calls in an arm without the server stop the run | Before the fix |
| A grader reads Cargo's configuration | Before the fix |
| Graded code writes 100 MB of output | Before the fix |

One more test downloads every pinned revision, searches it and builds the real graders in the
sandbox. It then grades one patch with each grader. It takes about ten minutes, too long for CI:

```sh
cargo test --lib -- --ignored pinned_tasks_hold_no_answers
```

### Offline Codex control

The ignored Linux test `codex_uses_only_the_offline_fixture` needs the sandbox above,
`rustc` and three x86-64 Linux executables. It checks each binary's SHA-256 before use.

| Variable | Executable | SHA-256 |
|---|---|---|
| `CODEX_BIN` | Codex CLI 0.179.0 | `edfc602904a8b44824d8741ee1c38574ba880734157e17181de72aa56deac316` |
| `TOKENSAVE_BIN` | TokenSave CLI 8.0.0-rc.8 | `332de0b0c3114fd54bdcadef960e2486693f9b3e1fab6c5e1995f594f5e75cc8` |
| `TOKENSAVE_PREVIOUS_BIN` | TokenSave CLI 8.0.0-rc.7 | `3aaf809ba54a9be0c591bd196500d8dd98f56d829e27c8d51770e7edf4b2267e` |

Run the Cargo command from a disposable checkout with an isolated home, XDG directories,
and TokenSave state, following the [repository isolation rules](../../AGENTS.md#isolation-rules-non-negotiable).

```sh
CODEX_BIN=/path/to/codex TOKENSAVE_BIN=/path/to/rc8/tokensave \
  TOKENSAVE_PREVIOUS_BIN=/path/to/rc7/tokensave \
  cargo test --locked --offline --lib -- --ignored codex_uses_only_the_offline_fixture
```

The test verifies the Helix caller task's revision metadata and uses its one-repetition release
schedule at seed 948. It runs the three sessions against a synthetic repository. Each gets a
fresh checkout, home and `CODEX_HOME`. A Rust mock runs on loopback in the same private
network namespace as Codex. Only the two guided arms get TokenSave, and each loads the
rules from its pinned release. The mock verifies that the request contains the tools and
rules only in those arms. The test checks the event sequence, real search results, synthetic
usage totals and all three answers through the existing grader. It writes no trial records.
The mock supplies the answers and usage counts, and the baseline performs no native retrieval.
This check cannot establish live model quality, account isolation, subscription capacity or
billing behavior.

## Published runs

**Held-out tests in reach: 18 files, no complete read found.** Claude Code returns a file with
numbered lines, so a complete read of the held-out tests has a known size. The size rule was
checked against source files that the agents did read, with Claude Code 2.1.353 and 2.1.354. No
`Read` result has that size, also not that of an earlier version of those tests. `RESULTS.md` shows
the check for 15 files. The other three belong to a removed task and were checked by hand. This
cannot find a partial read, a search or a listing.

Two more observations on the feature task `helix-short-hex`:

- **Haiku:** 29 of the 30 failed patches failed the same held-out test. An agent that had read the
  tests would probably have passed it.
- **Sonnet:** all 40 patches passed, so the outcomes say nothing about a leak.

**Expected answers in reach: 16 files with other tasks, before 2026-12-23.** The answers were in
files of the operator, not next to the checkout. There is no known size to look for.

**Other TokenSave projects in reach: 10 files, since 2026-12-23.** The agents in the TokenSave
arms would have had to guess a path. A wrong path returns an error, and every failed TokenSave
call in these runs was to `tokensave_read`.

**Graded code: 22 files.** Two of them, the Rust module of the
[instruction runs](INSTRUCTIONS.md), had no other leak. The other 20 are also in the groups above.
The code of a patch could have read the operator's files or changed later grades in its run. The
agent would have had to write such code without seeing any of this, and the records keep no
patches, so this cannot be checked.

**No known leak: 6 files,** the other instruction runs of 2026-12-24. They have no TokenSave server
and run no code.

### What this means for the results

- Treat every result marked "not verified" as provisional. No measurement was changed or removed.
- **Before 2026-12-23,** both arms had the same access to files. A leak could have raised the
  passes of both.
- **`graph_root` exists only in the TokenSave arms.** If an agent used it, it helped only them.

### Runs to repeat

**Four were repeated on 2026-12-27,** with Haiku 4.5 and rc.8. Both savings on caller searches
remained. The bug fix showed no saving before and shows a fragile one now. The intervals overlap, and
its first run used an rc.6 build, so this is no evidence of a change. For the feature task, no
difference is shown, as before:

| Task | Cost ratio before | Cost ratio in the sandbox | Passed, native and rc.8 | Charged |
|---|---:|---:|---:|---:|
| [`helix-home-path-callers`](results/2026-12-27-helix-isolated-rc8) | 0.48 (0.42 to 0.55) | 0.52 (0.43 to 0.63) | 20 and 20 of 20 | $3.20 |
| [`source-reader-callers`](results/2026-12-27-source-reader-isolated-rc8) | 0.28 (0.25 to 0.33) | 0.28 (0.24 to 0.34) | 7 and 20 of 20 (16 and 18 before, cause not known) | $5.33 |
| [`undecided-calls`](results/2026-12-27-undecided-calls-isolated-rc8) | 0.88 (0.69 to 1.13) | 0.75 (0.58 to 0.97) | 10 and 9 of 16 (8 and 8 before) | $8.73 |
| [`helix-short-hex`](results/2026-12-27-helix-short-hex-isolated-rc8), Haiku | 1.01 (0.88 to 1.17) | 0.95 (0.77 to 1.16) | 5 and 3 of 20 (4 and 6 before) | $11.49, with an interrupted start |

**The others were not started. Each one costs money.** The commands use the current release, so the
results replace the old ones and must not be pooled with them. "At most" is the limit that the
runner enforces, with the setup check. "Earlier" is the estimated cost of the published trials of
these arms.

First, the main runs with the held-out tests in reach, without the repeated ones at most
$36.90 (earlier $4.73):

| Replaces | At most | Earlier |
|---|---:|---:|
| `2026-12-20-undecided-calls-16` (**repeated**) | $14.85 | $9.25 |
| `2026-12-22-helix-short-hex-20` (**repeated**) | $18.45 | $6.63 |
| `2026-12-22-helix-short-hex-sonnet-20` | $36.90 | $4.73 |

```sh
tokensave-bench agent run --task helix-short-hex --arms baseline,tokensave_guided \
  --model sonnet-5-6 --repetitions 20 --trial-budget-cents 90 --total-budget-cents 3690 \
  --tokensave /path/to/tokensave --out hex-sonnet.jsonl
```

Then the latest main run of each search task. Without the repeated ones, at most $65.60 (earlier
$14.77):

| Replaces | At most | Earlier |
|---|---:|---:|
| `2026-12-24-release-rc8`, `source-reader-callers` (**repeated**) | $9.02 | $4.52 |
| `2026-12-24-release-rc8`, `helix-home-path-callers` (**repeated**) | $9.02 | $2.61 |
| `2026-12-22-helix-home-path-callers-sonnet-20` | $28.70 | $2.20 |
| `2026-12-22-helix-field-impact-20` | $18.45 | $7.19 |
| `2026-12-22-ripgrep-loop-error-impact-20` | $18.45 | $5.38 |

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided \
  --model sonnet-5-6 --repetitions 20 --trial-budget-cents 70 --total-budget-cents 2870 \
  --tokensave /path/to/tokensave --out helix-sonnet.jsonl
tokensave-bench agent run --task helix-field-impact --arms baseline,tokensave_guided \
  --repetitions 20 --trial-budget-cents 45 --total-budget-cents 1845 \
  --tokensave /path/to/tokensave --out impact.jsonl
tokensave-bench agent run --task ripgrep-loop-error-impact --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 1845 --tokensave /path/to/tokensave --out loop.jsonl
```

Last, the Rust module of the instruction runs, only for the graded code, at most $5.40 (earlier
$0.37 for the published trials). All its trials passed:

```sh
tokensave-bench agent run --task instructions-module --repetitions 5 \
  --trial-budget-cents 45 --total-budget-cents 540 --out module.jsonl
```

The remaining affected runs need no repeat: calibrations and pilots support no conclusion of their
own, later runs replaced the earlier caller searches, and the skill was never opened.

## What is left

- **Network:** a session can open connections, also to TCP services on this machine, because it
  needs the model. The agent has no tool that does, but the TokenSave server could.
- **Kernel keys:** a sandbox does not hold the operator's keys. A key that allows every process of
  the operator to read it stays readable for a process that knows or lists its number.
- **Cargo configuration:** graders ignore the operator's `config.toml`. If it sets another source
  for crates, the first build fails, before any paid call.
- **Resources:** output above 64 MiB counts as a timeout. Nothing limits the memory, processes or
  disk use of graded code. It could make the runner fail, but not pass.
- **A patch and its own grade:** code of a patch runs together with the held-out tests. It could
  read them there or print text that looks like a test result, and so pass. This gives the agent
  no information, and it cannot affect another trial.
- **Training data:** the repositories are public, so a model may know the fixes.
- **Claude Code in the sandbox:** search sessions and their file tools work there since the
  [run of 2026-12-27](results/2026-12-27-helix-isolated-rc8), and a task in which the agent edits files
  since the [bug fix of the same day](results/2026-12-27-undecided-calls-isolated-rc8). An npm installation that needs Node.js is not supported.
- **Without the sandbox** (`--allow-unsandboxed`), only Claude Code's own rules keep an agent in its
  checkout, and nothing holds graded code. The runner still ignores Git settings of a trial and
  grades from new copies, but a patch can undo that.
