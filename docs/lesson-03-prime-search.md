# Lesson 3 · How fast is one worker?

**Dispatch · Job 001 · Prime search**  
Allow 45–60 minutes. Use Rust's standard library and your existing project.

Imagine a belt carrying numbered items past one machine. The machine checks each item and stamps it prime or composite. The number 1 gets its own label because it is neither. We want two readings from this machine.

- **Correctness** — How many primes did it find?
- **Throughput** — How many candidates did it check per second?

You're building the sequential reference that every future execution strategy must match. Keep the computation separate from the terminal so a React client can eventually request the same work.

Read [Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) and [Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html) in *The Rust Programming Language*. Focus on return expressions, early returns and ranges.

## Where to work

Work inside the existing Dispatch project, in the folder containing `Cargo.toml`. Run Cargo commands from there. You need no new dependencies or project.

| File | Your change |
| --- | --- |
| `src/jobs.rs` | Create this file to declare the prime search module. |
| `src/jobs/primes.rs` | Create the folder and file. Write the two functions and their tests here. |
| `src/cli.rs` | Keep `get_job_id()` and add `get_upper_limit()` for the second prompt. |
| `src/main.rs` | Keep the welcome message and ID check. Replace the simulated job with one timed prime search. |

## 1. Predict before running · 5 min

```rust
fn divides_evenly(n: u64, divisor: u64) -> bool {
    n % divisor == 0
}

fn main() {
    for d in 2..5 {
        println!("{d} {}", divides_evenly(9, d));
    }
}
```

This is a reading exercise. Leave your existing `main()` in place. Which three lines print? What changes if you replace `2..5` with `2..=5`? Why would a semicolon after `== 0` break the function?

<details>
<summary>Check your prediction</summary>

The lines are `2 false`, `3 true` and `4 false`. The inclusive range adds `5 false`. The last expression supplies the function's return value. A trailing semicolon discards it, leaving the unit value `()` where Rust expects a boolean.

</details>

## 2. Build the machine · 15 min

Create `src/jobs.rs` with `pub mod primes;` and `src/jobs/primes.rs` for the computation. Declare `mod jobs;` once at the top of `src/main.rs`. Keep the existing `mod cli;` declaration.

Start with this signature in `primes.rs`.

```rust
pub fn is_prime(number: u64) -> bool {
    todo!()
}
```

Replace `todo!()` by hand. It compiles but panics if called.

1. Return false for numbers below 2.
2. Try possible divisors starting at 2 and stopping **before** the number itself.
3. If any divisor leaves zero remainder, return false immediately.
4. Decide where to return true. Trace 9 before you commit to an answer.

Try these calls temporarily in `main` and run `cargo run`.

```rust
use jobs::primes::is_prime;

assert!(!is_prime(0));
assert!(!is_prime(1));
assert!(is_prime(2));
assert!(!is_prime(9));
assert!(is_prime(13));
assert!(!is_prime(49));
```

**Checkpoint** — Explain why 2 passes even though the loop body never executes. If 9 passes, check whether you accepted it immediately after trying 2.

## 3. Feed the machine · 10 min

Add a second function in the same file.

```rust
pub fn count_primes(limit: u64) -> u64 {
    todo!()
}
```

Visit every candidate from 1 through the limit, inclusive. Call `is_prime` on each one. Add one to a mutable counter only when it returns true. Return the count after the loop. Keep both functions free of printing, user input and timers.

| Limit | Expected count | What it checks |
| ---: | ---: | --- |
| 0 | 0 | Empty range |
| 1 | 0 | Lower boundary |
| 2 | 1 | Smallest prime |
| 10 | 4 | 2, 3, 5 and 7 |
| 11 | 5 | Inclusive upper boundary |
| 25 | 9 | Perfect square |
| 1,000 | 168 | Larger input |
| 10,000 | 1,229 | Reference run |
| 20,000 | 2,262 | Second reference run |

Use `assert_eq!(jobs::primes::count_primes(11), 5);` as a pattern. Once the checks pass, move them into a test in `primes.rs` so they won't run every time you start the CLI.

```rust
#[test]
fn counts_include_the_upper_limit() {
    assert_eq!(count_primes(10), 4);
    assert_eq!(count_primes(11), 5);
}
```

Run `cargo test`. Inside the same file you can call the function by its short name.

## 4. Connect job 1 · 10 min

### In `src/main.rs`

1. Keep `job_id = 1`, the welcome message, `get_job_id()` and the existing ID check. Fix the typo in the invalid ID message. Keep the early `return;` for unknown IDs.
2. Change `Process_CSV` to `Prime Search`. Remove the old variables from `estimated_duration` through `unused_time`, including priority and retry count for this exercise.
3. Replace the old `//Job summary` and everything below it inside `main()`, including the subtraction and unused capacity output. Put the new job **after** the ID check. Only a valid ID reaches this point.
4. Print the job name and start with `let limit: u64 = 100;`. Call `jobs::primes::count_primes(limit)` and print the returned count. Expect 25.

### In `src/cli.rs`

Change the existing prompt from `Input Job Name` to `Input Job ID`. Add `pub fn get_upper_limit() -> u64` alongside `get_job_id()`. Read a fresh line for each attempt. Accept 0 through 20,000 inclusive. The cap keeps the first algorithm quick to try.

Your current `.parse().unwrap()` panics on text. For the new prompt, use a loop and try this pattern inside it. Here `input` is the string you just read.

```rust
if let Ok(value) = input.trim().parse::<u64>() {
    if value <= 20_000 {
        return value;
    }
}
println!("Enter a whole number from 0 to 20000.");
```

`if let Ok(value)` runs the inner block only if parsing succeeded. Create the empty input string inside the loop so an invalid entry doesn't carry over. As a stretch goal, make the ID prompt handle text too.

Back in `main.rs`, replace the fixed 100 with `let limit = cli::get_upper_limit();`. Check that ID 2 exits before the second prompt. For ID 1, try `abc`, then `20001`, then `100` in the same run. Only the last entry should start the computation.

Aim for this terminal interaction.

```text
Dispatch
Job ID > 1
Prime search
Upper limit > 100

Candidates checked    100
Primes found           25
Status                 Completed
```

There is no sleep and no estimated duration. The job finishes when the function returns.

## 5. Measure your first throughput figure · 10 min

Put `use std::time::Instant;` at the top of `main.rs`. After the ID check and upper-limit prompt, replace the existing call with this timed call. Run the computation only once per measurement.

```rust
let start = Instant::now();
let found = jobs::primes::count_primes(limit);
let elapsed = start.elapsed();

println!("Candidates checked: {limit}");
println!("Primes found: {found}");
println!("Elapsed: {elapsed:?}");

let seconds = elapsed.as_secs_f64();
if seconds > 0.0 {
    let rate = limit as f64 / seconds;
    println!("Candidates/s: {rate:.0}");
}
```

The cast `as f64` lets us divide by fractional seconds. With the range starting at 1, the number of candidates checked equals the limit. Dividing the prime count by time would measure a different quantity.

Run `cargo run --release`. Try each limit three times and record the middle elapsed time after sorting the three readings. Use the rate from that same run. Avoid printing inside either loop.

| Limit | Run 1 | Run 2 | Run 3 | Median elapsed | Candidates/s |
| ---: | --- | --- | --- | --- | --- |
| 10,000 | | | | | |
| 20,000 | | | | | |

These short runs give a first estimate of computation throughput. They exclude input, display and queueing. If the numbers jump around, repeat the experiment before drawing conclusions.

## 6. Investigate the belt · 5 min

Suppose the first run checked 10,000 candidates in 0.02 seconds and the second checked 20,000 in 0.08 seconds. These are invented practice figures.

1. Calculate both rates. Did doubling the work double the time?
2. Trace how many divisors your first implementation tries for 10, 11 and 12. Which item occupies the machine longest?
3. Imagine two workers, one checking 1–10,000 and the other 10,001–20,000. Would you expect them to finish together? How could you measure it?

<details>
<summary>Check your reasoning</summary>

The rates are 500,000 and 250,000 candidates/s. Elapsed time quadrupled. Both 10 and 12 fail on their first check, while 11 survives all nine checks from 2 through 10. Equal numbers of candidates can require different amounts of work. Time each range separately to test the prediction.

</details>

## Finish line

- Run `cargo fmt`, `cargo test` and `cargo run --release`.
- Confirm the reference counts and record your two measured rates.
- Sketch the three numbers you would display in React and label their units.
- Bring your two functions, the job 1 code and the measurements to review.

**Lesson 4** will split the same workload into batches. We'll check that no candidate is lost or counted twice, then measure how much the slowest batch differs from the fastest. Keep today's algorithm unchanged for that comparison.
