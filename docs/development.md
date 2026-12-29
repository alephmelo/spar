# Develop Spar

[package.blood](../package.blood) pins Blood 0.0.26.
[package.lock](../package.lock) pins the dependencies. For compiler commands
and language conventions, see the [Blood skill](https://github.com/anomalyco/blood/blob/v0.0.26/skills/blood/SKILL.md).

## Run tests

1. From the repository root, fetch dependencies and build the executable.
   The terminal tests use `./spar` unless you set `SPAR_TEST_BINARY`.

   ```sh
   blood pkg fetch
   blood --frozen build --dev -o ./spar
   ```

2. Run the local tests. The [terminal tests](../src/workflow_tests.blood)
   start real processes with temporary profiles and a pseudoterminal.

   ```sh
   blood --frozen test --skip-tag container
   ```

3. [Set up the container runtime](../README.md#set-up-the-runtime) and
   run the integration tests. These cover both languages, all three exercise
   modes, process isolation, cancellation, and retries. The
   [Codex fixture](../src/provider_tests.blood) runs locally.

   ```sh
   BLOOD_NO_VERDICT_CACHE=1 blood --frozen test --tag container --show-output
   ```

4. Check the package and report unused code.

   ```sh
   blood --frozen check
   blood --frozen lint --dead
   ```

[CI](../.github/workflows/ci.yml) runs on Ubuntu with Docker. The
[Apple container workflow](../.github/workflows/apple-container.yml) uses a
self-hosted Mac. The [distribution workflow](../.github/workflows/dist.yml)
builds macOS ARM64 and static Linux x86-64 archives with dependency notices
and SHA-256 checksums.

## Exercise generation

1. The [scheduler](../src/scheduler.blood) chooses a skill and mode from
   recent attempts, active drafts, and queued exercises. It revisits assisted
   skills, schedules test writing after a gap, rotates away from repeated or
   recently replaced skills and modes, and nudges mode selection toward
   incomplete stage milestones. Replacements (`too-large`, `unclear`,
   `broken`, `too-easy`) inform the next prompt without counting as failures.
2. The [topic selector](../src/topics.blood) filters by skill, duration, and
   difficulty. It samples three topics from different categories, applies
   cooldowns to recently used and rejected topics, de-weights topics already
   completed in the current stage, and favors deeper topics on Hard when time
   allows.
3. The [provider](../src/provider.blood) runs `codex exec` in a temporary
   directory with `--ephemeral`, `--sandbox read-only`, and `--ignore-user-config`.
   It passes the profile, objective (including difficulty and mode guidance,
   word budget, and recent titles), and a [JSON schema](../src/contract.blood)
   that restricts the topic to the three candidates.
4. The [converter](../src/generation.blood) checks field sizes, requirement
   IDs (`2–6`), examples (`2–3`), named checks (`2–10`), distinct mutants
   (`2–3`), example types, duplicate inputs, recent exercise families,
   distinct progressive hints, concrete TypeScript types without `any`,
   `enum`, or `namespace`, Python boolean identity assertions, clean Build
   stubs that don't leak the reference body, and non-trivial Debug bugs.
   The prose limit is 220 words for Easy 1–5 minute sessions or recent
   **Too large** feedback, 260 words for 1–5 minute Medium or Hard sessions,
   and 360 words for longer sessions.
5. The [grader](../src/grading.blood) validates the reference solution,
   starter, and each faulty implementation in separate single-implementation
   containers before queuing the exercise. It verifies reference input
   non-mutation on examples, requires Debug starters to pass Example 1 with
   zero runtime errors, and requires every Test-mode mutant to pass all
   visible examples while failing both its mapped check and reference tests
   by assertion. Crashes and timeouts disqualify the exercise.

For a retryable failure, Spar retries once with the same topic choices and
the specific, leak-free rejection reason. Authentication, quota, unsupported
model, and schema rejection errors stop generation.

The provider contract is `generation-v7`. Spar stores accepted exercises in
format v2. When changing the contract, update the schema, prompt, conversion
checks, and version together. Keep the [package reader](../src/model.blood)
compatible with v1 and v2. See the [generation review](generation-review.md)
for the original findings.

## Exercise isolation

The [runner](../src/runner.blood) starts a separate container for each
execution. Set `SPAR_RUNNER` to `apple`, `docker`, or `auto`. The default,
`auto`, selects Apple container on macOS and Docker on Linux.

| Setting | Value |
| --- | --- |
| Images | `python:3.13-alpine` and `node:24-alpine` |
| User and group IDs | `65534:65534` |
| File system | Read-only root and `/rep` snapshot, 16 MB of temporary storage in `/tmp` |
| Network | Loopback only |
| Resources | 1 CPU, 32 processes, 64 open file descriptors |
| Memory | 512 MB on Apple container, 128 MB on Docker |
| Timeout | 30 seconds per execution, including startup |

The runner drops Linux capabilities, blocks privilege escalation, and mounts
only the exercise snapshot from the host. The [harness](../src/harness.blood)
captures up to 8,192 characters of output per execution. Spar removes terminal
control sequences and omits logs from additional reference and bug checks.

These checks can't establish that a generated specification is correct.
Anyone with access to the local database can read the stored solutions.
