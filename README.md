# Dispatch

Dispatch is an experimental, resource-aware compute execution engine written in Rust. The goal is to plan, schedule and execute one or more computational jobs based on their size, priority, how they can be divided and the CPU and memory available. A Rust CLI and a React/TypeScript dashboard will let users submit jobs, monitor execution and compare performance.

## Current prototype

The prototype simulates one processing interval for a single job. Run `cargo run` to see how much time the job used, how much work remains and how much capacity went unused.

## Planned experiments

The first real workload will count primes over a range of numbers. We'll use the sequential count as a reference, then split the range into batches and compare different worker counts and scheduling strategies. Each strategy must produce the same answer.

For sustained workloads, we'll measure how much work finishes per second, how long individual jobs wait and where batches accumulate. One experiment will compare a steady stream of background work with the same stream interrupted by small, high-priority jobs. Can we shorten their wait without starving the background jobs?

## React dashboard (planned)

The first version will use React and TypeScript to display job data from the Rust scheduler through an HTTP API.

- **Queue** — Show pending, running, completed and failed jobs, ordered by priority within each state.
- **Job details** — Look up a job by ID to inspect its progress, retry count and latest error.
- **Capacity** — Show how many workers are busy and how many are available.
- **Throughput** — Visualise batches moving between stages alongside queue depth and completed work per second.

Start with a read-only view. Once the scheduler supports job controls, add actions to retry a failed job or cancel a queued one.
