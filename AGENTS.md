# Working on Spar

Spar is a Blood package. Read the [Blood skill for the pinned compiler](https://github.com/anomalyco/blood/blob/v0.0.26/skills/blood/SKILL.md) or its installed copy at `~/.blood/toolchains/v0.0.26/share/skill/SKILL.md`. Use `blood guide`, `blood map --sig`, and `blood show` to check APIs against this toolchain.

## Testing

Favor end-to-end tests that exercise real user workflows and integrations over narrow, implementation-specific unit tests. Add focused unit tests only when they cover important behavior that end-to-end tests cannot reasonably verify.

- Run `blood pkg fetch` on a new checkout. Keep `package.lock` in sync with `package.blood`.
- Rebuild with `blood --frozen build --dev -o ./spar` before the CLI and terminal workflows. The tests drive that binary or the path in `SPAR_TEST_BINARY`.
- Use `blood --frozen test --skip-tag container` for the local suite. Run `blood --frozen check` and `blood --frozen lint --dead` before finishing.
- After `./spar setup`, run `BLOOD_NO_VERDICT_CACHE=1 blood --frozen test --tag container` to check admission, grading, isolation, and cancellation against real runners.
- Use temporary data directories and a local Codex fixture for automated tests. Keep learner and provider code inside the fixed, isolated exercise runner.

## Compatibility

Preserve saved profiles, attempts, generation settings, and v1/v2 exercise packages. Provider output has a separate strict contract. Changes to the generated format should update its schema, conversion checks, prompt, and provenance together.
