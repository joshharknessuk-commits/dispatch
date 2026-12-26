# Dispatch · Lesson 002, part 2
## Account for one worker’s time

**Week 1 · DIS-002 · 30–45 minutes · [src/main.rs](../src/main.rs)**

A worker has 15 seconds available. Its only job needs 10. The job finishes, but how much of the worker’s time did it use?

By the end of this lesson your terminal should answer both questions independently. Simulate **one processing step** and exit, even if the job is unfinished. Keep everything in `main()`. Save loops and reallocating spare time for later.

## Your starting point

Your existing branches correctly avoid unsigned underflow. With 10 seconds of work and 3 seconds available, you consume 3, leave 7 remaining and have 0 unused. You also read the old remaining duration before setting it to zero in the shorter-job case. That preserves the information you need.

Two things to improve:

- Both branches do the same bookkeeping. Make the branch decide just one thing — how much work the worker can do.
- `completed` starts as `false` and never changes. Try 10 seconds of work with 15 available. What should the final status be? What if the job starts with zero work?

## 1. Simplify the decision · 10 minutes

- [ ] Run `cargo run --offline` and note the current results for 10/3 and 10/15.
- [ ] Rename `processing_time` to `available_time` so the input is clearly distinct from `time_consumed`.
- [ ] Group the job properties, changing state and worker input together by purpose. Declare results where you calculate them.
- [ ] Use an `if` expression to initialise `time_consumed` once. Which of the two inputs limits the work?
- [ ] After the expression, calculate unused time and subtract the consumed time from the remaining duration. Do each operation once.
- [ ] Recheck both examples. A refactor should preserve the results.

**Syntax hint.** The final expression in each branch supplies a value. A semicolon inside the branch would discard that value. The semicolon after the closing brace ends the whole declaration.

```rust
let label = if priority > 5 {
    "urgent"
} else {
    "normal"
};
```

Check these relationships with your numbers, including when one input is zero.

- Time consumed + unused time = time available.
- Time consumed + remaining work after the step = remaining work before the step.

## 2. Derive completion and progress · 10 minutes

- [ ] Determine completion from the remaining work. Use the same rule before and after processing. A comparison produces a `bool`, so you can shadow an immutable binding when you recalculate it.
- [ ] Calculate how much of the **job** is complete.
- [ ] Calculate how much of the **worker’s available time** was used.

| Measure | Numerator | Denominator |
| --- | --- | --- |
| Job progress | Estimated duration − remaining duration | Estimated duration |
| Worker utilisation | Time consumed this step | Available time this step |

Divide the numerator by the denominator, then multiply by 100. In this simulation the initial estimate is the exact amount of work required.

**Precision hint.** Convert both operands to `f64` before dividing. Try `1 / 3` and `1.0 / 3.0` to see why. Keep time values in whole seconds and round only for display.

**Zero inputs.** Check each denominator separately before dividing.

- A job with zero duration is complete from the start. Report 100% progress.
- A worker with zero time available has no measurable utilisation. Print `N/A`. Both branches of a Rust `if` expression must produce compatible types. An easy option is to print in each branch so you never need one variable to hold both text and a number.

## 3. Make the output useful · 5 minutes

Keep the initial job details. Label the final values and include units. Use `println!("Progress: {progress:.2}%");` for two decimal places when `progress` already holds a percentage.

For 10 seconds of work and 15 seconds available, aim for this summary.

```text
Available time:     15 seconds
Time consumed:      10 seconds
Unused capacity:     5 seconds
Remaining duration:  0 seconds
Completed:           true
Job progress:        100.00%
Worker utilisation:   66.67%
```

## 4. Test the boundaries · 10 minutes

Change only the initial duration and available time for each run. Predict the result before running it. Each row begins with a fresh job.

| Duration (s) | Available (s) | Consumed (s) | Unused (s) | Left (s) | Progress | Utilisation | Complete |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| 10 | 3 | 3 | 0 | 7 | 30% | 100% | false |
| 10 | 5 | 5 | 0 | 5 | 50% | 100% | false |
| 10 | 10 | 10 | 0 | 0 | 100% | 100% | true |
| 10 | 15 | 10 | 5 | 0 | 100% | 66.67% | true |
| 10 | 0 | 0 | 0 | 10 | 0% | N/A | false |
| 60 | 15 | 15 | 0 | 45 | 25% | 100% | false |
| 3 | 1 | 1 | 0 | 2 | 33.33% | 100% | false |
| 0 | 10 | 0 | 10 | 0 | 100% | 0% | true |
| 0 | 0 | 0 | 0 | 0 | 100% | N/A | true |

Restore the original 10/3 inputs. Run these from the repository root with Rust, rustfmt and Clippy installed.

```sh
cargo fmt
cargo clippy --offline
cargo run --offline
```

If Clippy suggests replacing the conditional with a standard method, explain why the two versions agree. Keep the `if` expression for this exercise.

## Ready for review?

- [ ] All nine rows match and no run prints `NaN` or infinity.
- [ ] Explain why neither subtraction can underflow.
- [ ] Explain how a worker can be 100% utilised while a job is only 30% complete.
- [ ] Identify which values you store and which you recalculate.

Bring your revised `main.rs`, the 10/15 output and any warnings to the next review.

**Lesson 3 preview.** With 10 seconds of work and 3 seconds available per step, how many steps will you need? Predict the unused time on the final step before adding a loop.
