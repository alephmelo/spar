# Exercise generation review

This review used saved Python exercises, validation records, and attempt
history from September 2026. It didn't include new model requests or test runs.

For the current implementation, see [Exercise generation](development.md#exercise-generation).

## September 30, 2026

All three exercises had passed validation in Apple container. The learner
replaced two as too large and left one unfinished.

| Exercise | Finding |
| --- | --- |
| Expire a Cache Entry on Time | The v1 brief embedded examples in a paragraph. The editor displayed them again. |
| Fix the record size boundary | The v2 brief repeated examples and grouped several behaviors under one requirement. Checks covered ordering, duplicates, and input mutation. |
| Dispatch a Full Batch | Three requirements described one threshold. IDs such as `below` and `equal` differed from the editor's `R1` format. |

With no completed attempts, the scheduler kept selecting boundary checks in
Debug mode. The generator never received the reasons for replacements.
Changing exercise names didn't prevent repeated comparison tasks.

Version 3 separated the provider schema from the stored exercise format.
Spar started deriving assertions from structured examples, checking
requirement IDs, and sending replacement feedback with the next request.
It also began comparing Python JSON types explicitly so that `True` wouldn't
match `1`.

## October 1, 2026

All five saved exercises still targeted boundaries. In *Validation Batches*,
the scenario changed but the operation remained batching. In *Event Tags*,
numbered checks hid which cases they covered. The brief mixed input
guarantees with rules for rejecting invalid input.

Version 4 introduced a catalog of 33 topics in 10 categories. Spar started
sampling topics from different categories and tracking recent selections.
Version 5 added named checks and separated input guarantees from expected
behavior.

## Limits

The sample was too small to evaluate difficulty or exercise variety. It
included no TypeScript exercises. The review didn't measure the effect of
the changes.

A follow-up should cover Build, Debug, and Test in both languages. Compare
each selected topic with the actual operation, check whether hints disclose
the solution, and verify that assertions catch the intended bugs.
