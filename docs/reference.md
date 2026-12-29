# Spar reference

Run `./spar --help` to list commands. For command options, run
`./spar COMMAND --help`. Replace `COMMAND` with a command name, such as `init`.

## Profiles and history

Each profile has one language, a queue, and a practice history. Use a different
profile name for each language. Set `--minutes` to a value from 1 to 15.
To create or update a profile without prompts, supply all five options.

```sh
./spar init --language python --name morning \
  --experience Rusty --focus Backend,Testing --minutes 5
```

| Command | Result |
| --- | --- |
| `./spar profiles` | Lists profiles and marks the active profile with `●`. |
| `./spar profiles morning` | Switches to the `morning` profile. |
| `./spar history` | Lists the 100 most recent attempts and their IDs. |
| `./spar revisit` | Starts a new attempt at the most recent exercise you passed. |
| `./spar revisit ATTEMPT_ID` | Starts a new attempt using an ID from `./spar history`. |

You can revisit exercises you've passed. Finish or replace the current one first.
A revisit starts with the original code and empty tests. It preserves the
previous attempt and doesn't call Codex.

## Exercise queue

The queue holds up to five exercises per profile. To add two generated
exercises, run `./spar prepare --count 2`. To add the three bundled cache
exercises, run `./spar prepare --offline --count 3`.

Spar resumes an unfinished attempt before using the queue. If preparation
fails, run `./spar doctor`. Check the runtime and sign-in status, then press
`F6` to retry. Existing drafts and queued exercises remain available.

## Difficulty and progress

Run `./spar path` to see your progress. The stages are Foundations (easy),
Patterns (medium), and Challenges (hard). Each stage requires six distinct
exercises across at least three topics and two modes.

Only independent passes on exercises with a topic and difficulty count.
Using a hint or revealing the solution before passing marks the attempt as
assisted. Repeated passes count once. Bundled exercises have no rating.

By default, `--difficulty path` selects the first incomplete stage, then stays
on hard after you complete all three. To override it for one batch, run
`./spar prepare --difficulty medium --count 2`. The override applies only
to new exercises. Run `./spar topics` to list topics and minimum durations.

## Editor

At 100 columns or wider, **Brief** appears beside a tabbed **Code** / **Tests**
editor card. Press `Control+B` to hide **Brief** (Zen mode), `Control+T` to
switch between **Code** and **Tests**, or `Control+\` to split them. On narrower
terminals, panes appear as tabs in one card. Press `Control+K` (or click tabs
and footer actions) to run commands without function or Option keys.

Implement `solve(value)` as a synchronous function with JSON-compatible input
and output. In **Tests**, Python provides `solve`. TypeScript provides `solve`
and `assert` from `node:assert/strict`. Use
[TypeScript syntax that Node.js can strip](https://nodejs.org/docs/latest-v24.x/api/typescript.html).
For example, the runner doesn't support `enum` declarations.

**Results** lists failures first. **Output** shows diagnostics and captured
output. After an edit, **Previous run** and **Previous output** refer to the
last version you checked.

### Practice shortcuts

All primary shortcuts use `Control` (shown as `^` in the UI) so they work on
macOS without `Fn` or Option-as-Meta settings. `F1`–`F10`, `Alt`, and `Command`
(in Kitty-protocol terminals) also work.

| Key | Action |
| --- | --- |
| `Control+K` or `Control+P` | Open the fuzzy command palette. |
| `Control+R` or `F5` | Run checks on a snapshot of both files. |
| `Control+N` or `F6` | Start the next exercise after a pass or retry preparation. |
| Click `+ Hint` or `F2` | Reveal the next hint at the top of **Brief** (also `h` when reading **Brief**). |
| `Control+E` or `F3` | Open the file in `$VISUAL`, `$EDITOR`, or `vi`, in that order. |
| `Control+K` → `solution` or `F4` | Open the tabbed **Solution** modal (reference code, reference tests, explanation). Confirm the first reveal during an attempt. |
| `Control+L` or `F7` | Open the **History** table modal. |
| `Control+K` → `replace` or `F8` | Replace the exercise and record why (`too large`, `unclear`, `broken`, or `too easy`). |
| `Control+K` → `queue` or `F9` | Generate and queue one exercise with Codex. |
| `Control+/` or `F10` | Show or hide shortcuts. |
| `Esc` (or `Control+C` while busy) | Close a modal or drawer, return to the previous pane, or cancel a running job. |
| `Control+S` | Save the draft. |
| `Control+Q` | Save and quit. |

### Navigation and editing

| Key | Action |
| --- | --- |
| `Control+T` | Switch between **Code** and **Tests**. |
| `Control+B` | Show or hide **Brief** (Zen mode). |
| `Control+\` or `Alt+S` | Toggle between tabbed and split **Code** / **Tests** editors. |
| `Control+O` or `Alt+O` | Switch between **Output** and **Results**. |
| `Control+U` / `Control+D` | Scroll **Brief** up or down without moving the editor cursor. |
| `Shift+Tab` or `Control+]` | Focus the next pane. |
| `Alt+1`–`4` or `Command+1`–`4` | Focus **Brief**, **Code**, **Tests**, or **Results**. |
| `Control+F` | Find text in the active editor. Press `Enter` for the next match. |
| `Control+G` | Repeat the search. |
| `Option+Left` / `Option+Right` | Jump by word (`Option+Backspace` deletes previous word). |
| `Shift` + an arrow key | Extend the selection. |
| `Control+A` | Select all text in the current editor. |
| `Control+C`, `Control+X`, `Control+V` | Copy, cut, or paste. |
| `Control+Z` or `Control+Y` | Undo or redo in the current editor. |
| `Tab` | Insert four spaces in Python or two in TypeScript. |
| `Enter` | Start a new line with automatic indentation. |

Click to place the cursor, drag to select text, and scroll with the mouse
wheel. Clipboard shortcuts use `pbcopy` and `pbpaste` on macOS, `wl-clipboard`
on Wayland, or `xclip` on X11. You can also paste through the terminal.

Spar saves drafts every five seconds. **Unsaved** stays visible until the
save succeeds. Each file can contain up to 32,000 bytes of UTF-8 text. The
timer pauses during background jobs, while you use an external editor, and
after 60 seconds of inactivity.

## Codex settings

Run `./spar config` to see the requested model and reasoning effort. These
settings apply to future generation across all profiles in the data directory.
Codex checks model access and effort support when you generate an exercise.

```sh
./spar config --model MODEL_ID --effort high
```

Replace `MODEL_ID` with a model available to your account. Spar accepts
`none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, and `ultra` for
`--effort`. To reset both settings, run `./spar config --model default --effort default`.

## Local data

Spar stores profiles, settings, exercises, drafts, and history in `spar.sqlite3`.
Keep your data directory when you upgrade. Spar reads both v1 and v2 exercises.

| System | Default directory |
| --- | --- |
| macOS | `~/Library/Application Support/dev.spar.spar` |
| Linux | `$XDG_DATA_HOME/spar` or `~/.local/share/spar` |

Use `--data-dir PATH` to override `SPAR_HOME` and the platform default.
Run `./spar doctor` to see the resolved path. The external editor uses
`workspaces/ATTEMPT_ID/` under this directory. Run output stays in memory.
