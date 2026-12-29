# Spar

Spar runs Python and TypeScript exercises in your terminal. It saves drafts
in SQLite and runs checks in containers. Use the bundled exercises offline
or generate new ones with Codex CLI.

## Build from source

Use [Blood 0.0.26](https://github.com/anomalyco/blood/releases/tag/v0.0.26)
and Clang 16 or later. Run these commands from the repository root.

1. Install Blood if you don't have it.

   ```sh
   curl -fsSL https://blood-lang.org/install.sh | sh -s -- --version 0.0.26
   export PATH="$HOME/.blood/bin:$PATH"
   ```

2. Fetch the dependencies and build Spar.

   ```sh
   blood pkg fetch
   blood --frozen build --release -o ./spar
   ```

## Preview the editor

Use a terminal with at least 68 columns and 22 rows.

```sh
./spar demo --language python
```

For TypeScript, run `./spar demo`. Press `Control+K` for the command palette,
`Control+/` for shortcuts, or `Control+Q` to quit. The demo discards changes on exit.

## Set up the runtime

You need a container runtime to prepare exercises and run checks.

1. Install the runtime for your platform.

   - On a Mac with Apple silicon and macOS 26 or later, install
     [Apple container](https://github.com/apple/container#initial-install).
   - On Linux, install and start [Docker Engine](https://docs.docker.com/engine/install/).

2. Download and test the Python and Node.js images. On macOS, this command
   also starts Apple container and enables Linux kernel installation.

   ```sh
   ./spar setup
   ```

## Run a bundled exercise

1. Create a profile, queue three exercises, and open the editor.

   ```sh
   ./spar init
   ./spar prepare --offline --count 3
   ./spar
   ```

2. Read the **Brief** and edit **Code** or **Tests**.

   | Mode | Task |
   | --- | --- |
   | Build | Implement `solve(value)`. Tests are optional. |
   | Debug | Fix the bug and add a test that fails on the original code. |
   | Test | Write tests that pass on the read-only code and catch each hidden bug. |

3. Press `Control+R` (or `F5`) to run checks. To switch between **Code** and **Tests**, press `Control+T`. To inspect the output, press `Control+O`.
4. After you pass, press `Control+N` (or `F6`) to start the next exercise. Press `Control+K` at any time to search commands.

Press `Control+Q` to save and quit. Run `./spar` to resume a draft or open a
queued exercise. If neither is available, Spar tries to generate an exercise.

## Generate exercises

Generation uses your Codex allowance. Spar sends your profile, the exercise
objective, recent exercise families and titles, and replacement feedback to
Codex. Your solutions, tests, and run output stay local.

1. If you haven't created a profile, run `./spar init`.
2. Install [Codex CLI](https://learn.chatgpt.com/docs/codex/cli).
3. Run `codex login` and sign in with ChatGPT.
4. Run `./spar doctor` to check authentication and the container runtime.
5. Run `./spar prepare` to queue one exercise.

## Reference

- [Commands, shortcuts, and saved data](docs/reference.md)
- [Development, testing, and isolation](docs/development.md)
