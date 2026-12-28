# Spar

**Your agent sets the challenge. You write the code.**

Spar is a local-first coding practice app for the terminal, written in [Blood](https://github.com/anomalyco/blood). Practise Python or TypeScript in short sessions with a built-in editor and your existing Codex CLI login.

Spar is a working name. Package and trademark availability have not been checked.

## Try it

Build from source with [Blood 0.0.26](https://github.com/anomalyco/blood/releases/tag/v0.0.26) and Clang 16 or newer. The project pins the compiler in [package.blood](package.blood) and the first-party packages in [package.lock](package.lock).

```sh
curl -fsSL https://blood-lang.org/install.sh | sh -s -- --version 0.0.26
export PATH="$HOME/.blood/bin:$PATH"
blood pkg fetch
blood --frozen build --release -o ./spar
./spar demo
# or preview Python
./spar demo --language python
```

The preview opens a bundled rep in a temporary profile. You can edit and use hints immediately without signing in or calling a model. Running checks requires the prepared container runtime. Preview history is discarded on exit.

For regular practice, run the following from the build directory.

```sh
./spar init
./spar setup
./spar doctor
./spar
```

On Apple silicon with macOS 26 or later, install Apple container with `brew install container`. On Linux, install and start Docker. `spar setup` prepares the Python and Node images and runs an isolated check in each. On macOS it also starts the container service and enables installation of its Linux kernel. For generation, install Codex CLI and use `codex login` with a ChatGPT account. `spar doctor` checks capabilities, login mode, and cached images without generating an exercise.

The compiled executable includes the terminal UI, SQLite implementation, prompt, schema, examples, and exercise harnesses. You can move it to a directory on your `PATH` and use the shorter `spar` commands below. The compiler is only needed to build from source. Python and Node run inside the exercise containers. **Existing users can keep their data directory and launch the new binary directly.** Spar reads the existing `spar.sqlite3`, including profiles, queued reps, drafts, settings, and history.

## Your practice

`spar init` asks for language, experience, interests, and session duration. Profiles keep independent histories. You can also supply every field as a flag:

```sh
spar init --name rusty-ts --language typescript \
  --experience 'Experienced, but rusty' \
  --focus Backend,'Data processing',Testing --minutes 5
spar profiles
spar profiles rusty-ts
spar history
spar revisit                 # fresh attempt at the last completed rep, no AI call
# spar revisit ATTEMPT_ID    # IDs are shown by spar history
```

On launch, Spar resumes an unfinished attempt, takes a validated cached rep, or prepares one. Build reps ask for an implementation. Debug reps require a fix and a regression test that catches the original bug. Test reps keep the implementation read-only and evaluate your tests against the reference and every deliberately buggy implementation.

The practice workspace keeps the brief, implementation, tests, and results visible together. On wide terminals the brief sits beside the editors; below 100 columns it moves above them. The active pane has a highlighted border and the Tests editor expands when focused. The workspace uses a pure black background and high-contrast grayscale syntax in both editors: bold white keywords, bright function names and constants, softer strings and punctuation, and readable italic comments. Multiline strings and comments retain their highlighting. The TUI uses ANSI grayscale even when `NO_COLOR` is set; it does not change the environment for external editors or other commands. Run results and debug output appear below the editors without moving your focus or hiding your code; failures appear first with their related requirement. On wide terminals, the Output pane sits beside the check summary. Alt+O focuses and expands it; on smaller terminals it switches the feedback area to Output. Output remains visible after editing and is marked as belonging to the previous run until you run again. Scroll indicators show how much of the brief or feedback is visible. Minimum size: 68 × 22.

Examples live in the brief as **Input / Output / Explanation**, separate from the editable files. New attempts and revisits start with an empty Tests editor. Build reps allow optional learner tests; Debug reps require a regression test; Test reps require tests that catch the supplied bugs. When resuming an older attempt, an unchanged copy of the original example assertions is moved out of the Tests editor; edited tests are preserved. Older cached packages show their original example assertions in the brief until replaced by a newly generated rep.

The brief shares the editors' grayscale syntax theme. JSON examples gain readable spacing and expand into indented blocks when they exceed the pane width, with short records kept together. Function signatures, assertion examples, fenced code and inline backtick snippets are highlighted. Formatting adapts on resize and is cached between changes; it also applies to existing reps without regenerating them.

The header names the task (**Build: implement**, **Debug: fix a bug**, or **Test: write tests**). A Starting Point section explains why a stub, partly working implementation, or correct read-only implementation is provided. Debug starters may already pass some checks; completing a Debug rep also requires a regression test that fails the original implementation. New reps include named check coverage in the brief and the same names in results. Older reps retain their original numbered checks.

All reps use a small synchronous `solve(value)` interface with JSON-compatible arguments and results. Write executable assertions in the Tests panel: Python receives `solve`; TypeScript receives `solve` and `assert` from `node:assert/strict`. No framework or import boilerplate is needed. TypeScript runs with Node 24 native type stripping; syntax requiring TypeScript compilation, such as enums, is outside this adapter's scope.

| Key | Action |
| --- | --- |
| Shift+Tab / Alt+1…4 | Focus Brief, Code, Tests, or Results without hiding other panes |
| Click / drag / mouse wheel | Place the cursor / select text / scroll the pane under the pointer |
| Alt+O | Focus and expand debug output; press again to return to results |
| Alt+↑/↓ or Alt+PageUp/PageDown | Scroll the brief while keeping your editor cursor |
| Tab / Enter | Indent (Python: 4 spaces; TypeScript: 2) / newline with automatic indentation |
| Shift+arrows / Ctrl+A | Select text / select all in the current editor |
| Ctrl+Z / Ctrl+Y | Undo / redo, independently in each editor |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / cut / paste through the system clipboard |
| Ctrl+F / Ctrl+G | Find text in the current editor / next match (wraps around) |
| F1 | Focus the brief and scroll to its beginning |
| F2 | Reveal the next hint |
| F3 | Open the current editable file in `$VISUAL`, `$EDITOR`, or `vi` |
| F4 | Confirm and reveal reference solution and tests |
| F5 | Run isolated checks |
| F6 | Next rep after completion; retry if preparation failed |
| F7 / Alt+5 | Show local practice history in the results pane |
| F8 | Replace: too large, unclear, or broken |
| F9 | Prepare one more validated rep |
| F10 | Open the complete keyboard guide |
| Esc | Close reference/history details and save, or cancel a background operation |
| Ctrl+S / Ctrl+Q | Save / save and quit |

Both editors are visible and keep independent cursors and undo histories. Long lines wrap visually without changing the source. Test reps focus the Tests editor automatically and show a read-only implementation. Hints appear at the top of the brief without moving editor focus. The editor supports undo/redo, mouse and keyboard selection, line numbers, bracketed paste, literal search, and a white block cursor. Selected text uses black on light gray. Each file shows its save state and cursor position. Edits autosave every five seconds; an unsaved indicator stays visible until the save succeeds. Files are bounded to 32 KB, including typing and paste. Ctrl+Q saves and quits; Ctrl+C copies the selection. Clipboard shortcuts use `pbcopy` and `pbpaste` on macOS, `wl-clipboard` on Wayland, or `xclip` on X11. Terminal paste also works over SSH. Syntax definitions are embedded, so highlighting works offline with no language server or additional installation. Tests use a frozen snapshot while running. Active practice time pauses during background work and after 60 seconds without input; time in an external editor is excluded. It is an estimate, not a countdown.

The runner captures `print`, `console.log`, `console.error`, stderr, and exception details per check. Normal captured output shares an 8,192-character budget per execution; excess is marked as truncated. Terminal escape sequences are removed before rendering. Output from extra reference/mutant grading runs is not attached to the learner’s result. Syntax/import failures are shown with the runtime diagnostic instead of a generic failure message. Logs remain in memory for the current session and are not sent to the AI provider.

A passing rep records **Independent / Used hints / Viewed solution** and a short explanation. Rejected exercises record the reason locally and carry no skill-failure signal. Requirements remain fixed for the duration of an attempt.

## Offline queue and allowance

```sh
spar prepare --count 3            # uses Codex allowance; queue holds at most five
spar prepare --offline --count 3  # validate bundled Build, Debug, Test examples
```

Preparation makes at most two generation attempts per requested rep. Authentication, allowance, unsupported-model, and rejected-schema errors stop immediately with a specific message. Generation requests use a complete output schema, while the local package reader separately supports older cached formats. The offline examples are three five-minute variations of the same cache scenario, in each language; they demonstrate the loop rather than a broad curriculum. Already cached reps and test runs do not call a model. A missing provider or exhausted allowance leaves the existing queue and drafts intact. An empty queue with unavailable generation shows an actionable error and retry control.

The scheduler chooses the skill and mode before requesting generation. It revisits assisted skills, reduces recent repetition, and schedules test writing after a gap. The model receives proficiency, interests, duration, the selected objective, recent exercise-family names, and recent too-large/unclear/broken feedback. Replacements influence presentation without counting as skill failures. Five-minute sessions and recent too-large feedback select a compact reading budget. It does not invent a numerical mastery score.

### Difficulty and progress

`spar path` shows three stages. Foundations uses Easy exercises, Patterns uses Medium, and Challenges uses Hard. Each stage requires six distinct exercises passed independently across at least three topics and two modes. A revisit of the same exercise counts once. Hints, viewed solutions, replacements, and older or bundled exercises without a difficulty rating stay in history without advancing a stage.

By default, new exercises follow the first incomplete stage. After all three stages, the recommendation remains Hard. You can override the difficulty for one session or preparation batch. Cached exercises and drafts keep their original rating.

```sh
spar --difficulty medium
spar prepare --difficulty hard --count 2
spar --difficulty path
```

Easy exercises draw from the catalog's one-minute operations even in longer sessions. Medium and Hard use the full set that fits the session length. The prompt adjusts the number of interacting rules and the amount of scaffolding while preserving the time budget.

### Typed generation contract

Freshness is scheduled locally from a hard-coded catalog of **10 categories and 33 subtopics**. Run `spar topics` to see every ID, description, skill mapping and minimum session length; it needs no profile or model call.

| Category | Subtopics |
| --- | --- |
| Arrays | Partitioning, sliding windows, prefix sums, two pointers |
| Strings | Normalization, token parsing, run-length encoding |
| Maps and sets | Frequency counting, grouping, stable deduplication, lookup joins |
| Searching and sorting | Binary search, stable ranking, sorted merge |
| Stacks and queues | Delimiter matching, undo operations, queue simulation |
| Trees | Leaf traversal, depth |
| Graphs | Reachability, cycle detection |
| Dynamic programming | Rolling recurrence, grid paths, minimum cost |
| Numbers and bits | Digit operations, integer division, bit flags |
| Application logic | State transitions, configuration fallback, record validation, interval overlap, retry policy, cache expiry |

For each generation, Spar filters by the scheduled skill and session length, then randomly samples **three different categories and one subtopic from each**. Categories with many entries do not get extra chances. Subtopics used in the previous two reps are excluded, and the latest category is excluded when at least three others remain. Older use within the last 12 packages reduces sampling weight. Queued, active, completed and replaced reps all count for freshness, independently of proficiency. A narrower future catalog can relax cooldowns to keep generation available.

The model chooses exactly one shortlisted ID. The request's response schema limits the enum to those IDs, and local conversion checks membership again. The ID has one fixed category, so inconsistent category/subcategory pairs cannot be returned. Accepted packages store that selection for future scheduling. Older design metadata and family names provide conservative hints. Interests supply the scenario around the operation; “backend” no longer preferentially selects a small scenario pool. Batching is explicitly confined to partitioning. Five-minute tree/graph/recurrence reps require scaffolding; larger topics require ten-minute sessions. After two reps in the same Build/Debug mode, generation switches mode; due Test reps keep priority.

The provider response uses a dedicated `GeneratedRep` Blood type and JSON Schema, separate from the stored package format. Every object rejects unknown fields and requires its declared fields. Local conversion checks text, source, and example bounds again. The schema limits requirement IDs to `R1`–`R6` and lists the permitted input and output JSON kinds. Hints have named `concept`, `strategy`, and `solution` stages.

Briefs have separate summary, input, output and constraint fields. Constraints describe guaranteed input bounds/types; rejection rules and edge-case outcomes belong in requirements. Spar supplies headings and task instructions. Examples are rendered once and their executable assertions are derived by the app. Each generated check has a required, unique behavior name, and the prompt asks for one focused scenario per check. Names are shown before hints, so they must describe specified behavior without revealing a fix. The response cannot override the scheduled language, skill, mode or duration. Admission also checks example JSON kinds, duplicate inputs, consecutive requirement IDs, reference mappings, recent family reuse and reading limits (220 words for compact presentation, otherwise 360, including check names; example JSON and app-supplied instructions excluded). Python example comparison distinguishes booleans from numbers, including nested values.

If the first package fails validation, the bounded retry receives the rejection reason and the same shortlist. New provenance includes `generation-v6` with the difficulty-aware prompt, and accepted responses are converted to the existing format-v2 package, so cached v1/v2 reps and current attempts remain readable and keep their original requirements. See [the generation review](docs/generation-review.md) for the findings that drove this contract. Structural validation cannot prove that the code implements its declared topic or that a reference solution is correct; execution and the broken-rep action remain necessary.

## Data and execution

### Generation model and reasoning effort

```sh
spar config                             # show saved settings; no model call
spar config --model YOUR_MODEL_ID --effort high
spar config --effort medium              # change only the effort
spar config --model default --effort default  # return to Codex defaults
```

Use a model ID available in your Codex account. Settings are saved locally in SQLite and shared by all profiles in the selected data directory (`--data-dir` / `SPAR_HOME`). They apply to subsequent generation, including the TUI's prepare action; an in-progress batch keeps its starting settings. Cached reps and unfinished attempts retain their original content.

Spar passes the model via `--model` and effort via `--config model_reasoning_effort="..."`, while retaining `--ignore-user-config`. Your personal Codex config is not imported. Unset values delegate to Codex's model/default effort selection. `spar config`, `spar doctor`, and generation status show the requested settings; new rep provenance records them, marking defaults explicitly rather than claiming a resolved model. Existing history is unchanged.

Effort accepts `none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, or `ultra`. The available subset depends on the chosen model and installed CLI; Codex validates compatibility during generation. See the [official OpenAI configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference). Saving settings and running `spar doctor` do not make a generation request or prove model access.

### Storage and isolation

Data lives in `~/Library/Application Support/dev.spar.spar` on macOS or `$XDG_DATA_HOME/spar` on Linux, defaulting to `~/.local/share/spar`. `spar doctor` prints the exact location. Override it with `--data-dir PATH` or `SPAR_HOME`. SQLite stores profiles, versioned packages, generation provenance, attempts, assistance and outcomes. External-editor files are placed under `workspaces/<attempt-id>`; references and unrevealed hints stay in SQLite.

Generation uses `codex login status` and schema-constrained `codex exec`, with saved CLI authentication, `--ignore-user-config`, a read-only sandbox, an ephemeral run, and an app-owned temporary working directory. Spar never reads or copies OAuth tokens. Its child environment allowlist excludes API-key and provider-endpoint overrides. Raw Codex output is kept out of the UI. Generation is remote processing and consumes normal Codex allowance. No learner code or unrelated repository content is intentionally sent; optional AI review is not implemented.

Format v2 packages include structured examples whose expected results are checked against the reference; existing v1 packages remain readable. Every generated package is bounded and checked for required fields, supported language, requirement coverage and source size. The model cannot choose file paths, install commands or execution commands. Admission runs the reference, starter and deliberately incorrect implementations; negative evidence must be an assertion failure, not a syntax or runtime error.

Execution uses app-owned templates in **Apple container by default on macOS**, with each invocation in its own lightweight Linux VM and only a disposable exercise snapshot mounted read-only. The exercise has no network interface beyond loopback, no host home or credentials, an unprivileged user, all Linux capabilities dropped, and no privilege escalation. A BusyBox launcher sets `no_new_privs` before loading exercise code. The root filesystem is read-only; `/tmp` is a 16 MB temporary filesystem. Each VM gets 512 MB memory and one CPU, with a 32-process per-user limit and a 64-file-descriptor limit. Checks have a 30-second wall-time limit including VM startup. Cancellation stops the child process group and explicitly removes the container.

`SPAR_RUNNER=apple` selects Apple container explicitly. `SPAR_RUNNER=docker` selects the retained Docker adapter, which is also the default on Linux and uses 128 MB container memory and a 32-process cgroup limit. Selection never silently falls back to another engine after an error. `spar doctor` identifies the selected engine and checks the CLI capabilities and cached images. Running a rep checks for its cached image first. Apple container can fetch missing internal VM assets; setup warms these assets so ordinary practice uses the cache. Model-generated code has no network access regardless of any host-side image downloads.

These checks catch common broken exercises; a generated reference passing generated tests does not prove correctness. Isolation depends on the selected runtime and host configuration. This is a local practice tool, not a secure grading service against an adversarial learner. Owner-readable solutions are intentionally kept out of normal editing, not encrypted.

## Development

Start with `blood pkg fetch` on a clean checkout. Rebuild the executable before running the terminal workflows. Set `SPAR_TEST_BINARY` to use a different build.

```sh
blood --frozen check
blood --frozen lint --dead
blood --frozen build --dev -o ./spar
blood --frozen test --skip-tag container

# Prepare Apple container on macOS or Docker on Linux.
./spar setup
BLOOD_NO_VERDICT_CACHE=1 blood --frozen test --tag container --show-output
```

The first suite includes real CLI and terminal sessions, resizes, editing, restart and persistence, generation validation, and scheduling. The container suite exercises all six bundled reps, actual isolation and cancellation, and a complete failed-check, repair, pass, and revisit workflow. A local Codex fixture tests the generation command, retries, settings, allowance errors, and admission without consuming Codex allowance.

CI uses [Anomaly's setup action](https://github.com/anomalyco/blood/tree/v0.0.26/.github/actions/setup-blood) and Docker on Ubuntu. The manual Apple workflow runs on a self-hosted Apple silicon Mac with virtualization. The distribution workflow builds a native macOS ARM64 executable and a static Linux x86-64 musl executable. Each archive contains the executable and dependency notices. A SHA-256 checksum accompanies each archive.

### How the package fits together

- [main](src/main.blood) and [cli](src/cli.blood) handle commands and onboarding. [service](src/service.blood) runs cancellable preparation and grading jobs.
- [store](src/store.blood) uses Blood's `bsqlite` package. [session](src/session.blood), [scheduler](src/scheduler.blood), [path](src/path.blood), and [topics](src/topics.blood) choose and track practice.
- [contract](src/contract.blood) and [generation](src/generation.blood) define the provider format. [model](src/model.blood) defines the stored format. [provider](src/provider.blood) calls the Codex CLI.
- [terminal](src/terminal.blood), [draw](src/draw.blood), [editor](src/editor.blood), and [brief](src/brief.blood) use Blood's `terminal`, `ui.tokens`, `ui.doc`, and `syntax` packages. [Workflow tests](src/workflow_tests.blood) drive the binary with the test-only `pty` and `vt` packages.
- [runner](src/runner.blood) controls the container process. [grading](src/grading.blood) defines admission and assessment. [harness](src/harness.blood) embeds the Python and TypeScript scripts that run inside the selected container. [bundled](src/bundled.blood) supplies the six offline exercises.

See the [Blood skill](https://github.com/anomalyco/blood/blob/v0.0.26/skills/blood/SKILL.md), [Codex non-interactive execution](https://developers.openai.com/codex/noninteractive), [CLI flags](https://developers.openai.com/codex/cli/reference), [Codex authentication](https://developers.openai.com/codex/auth), and [Apple container](https://github.com/apple/container).
