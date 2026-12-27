# Experiments

Read the area you are about to work in before you propose or run an experiment: an entry says what was
tried, how it came out, and what has to change before it is worth trying again.

Every experiment gets an entry when it ends, whatever the outcome, in the same PR or a docs PR. One that
is still running is `open`, and is updated when it ends. Keep it short: numbers, PR numbers and paths;
the detail stays in the source that the entry names. This file is as public as its repository, so
nothing private goes in.

Verdicts: `shipped` (in use), `dropped` (measured, not worth it), `parked` (not in use, code or branch
kept), `fact` (how something behaves, nothing to decide), `open` (running or undecided).

An entry, under the heading of its area:

```markdown
- **<The question, or what was tried>** (#<issue or PR>, <date>, <version of what was tested>): `<verdict>`. <The answer in one sentence.>
  - Run: <what was run, how often, compared with what>.
  - Result: <the numbers, and how far they can be trusted>.
  - Try again when: <what has to change first>.
```

## Speed

- **How much faster can the parser get behind an unchanged API?** (#9, 2026-12-27, `ce0787e` on Rust 1.100.1): `shipped`. 2.3 times as fast, with the same output on every log tried.
  - Run: the `bench` command on three real logs of 60 to 81 MB (676,064 lines), one run per process on one pinned core of an i7-12700H, the builds interleaved for 11 rounds (glibc) and 9 rounds (static musl), with the machine's load at 2 to 3.5. Each step holds the ones above it.
  - Result, milliseconds summed over the three logs at the median; no build spread more than 10% on any log:

    | Step | glibc | Static musl |
    | --- | --- | --- |
    | Before | 817 | 2385 |
    | One field list per line | 692 | 812 |
    | Separators found in one pass | 589 | 698 |
    | Timestamp fields read directly | 579 | 684 |
    | Plain numbers read directly | 511 | 603 |
    | Fields trimmed on bytes | 434 | 531 |
    | Line split and timestamp read in one pass | 387 | 477 |
    | Four bytes compared before an event name | 367 | 465 |
    | Creature and player GUIDs recognised first | 360 | 460 |

    The musl build gains most from its first step, which removes allocations. That gain depends on the program: one that reads the whole log into memory first, and asks every combat event for its two GUIDs, went from 1147 to 502 ms (glibc 887 to 394). `bench` asks for few GUIDs; in that program the last step takes 405 to 394 ms on glibc.
  - Try again when: a profile shows a new largest cost.
- **Is SSE2 through `unsafe` worth it for finding separators?** (#9, 2026-12-27, Rust 1.100.1): `dropped`. No: 1.6% of a whole parse on glibc, nothing on musl.
  - Run: some twenty-five ways in safe code to find the six separator bytes against SSE2 intrinsics, each timed as a whole parse in the same way, 9 to 21 rounds.
  - Result: comparing 64 bytes in a plain loop that the compiler vectorises was 1.6% slower on glibc and equal on musl. Eight bytes at a time in a `u64` was 4 to 23% slower on glibc, a loop over single bytes 37 to 44%. Two details matter more than the instructions: calling the closure from two places cost 9%, and a loop that builds the bit mask one bit at a time became one instruction on its own, but not once inlined and not on Rust 1.88. `memchr` was not tried: it finds at most three different bytes, and a comma comes every few bytes.
  - Try again when: `std::simd` is stable.
