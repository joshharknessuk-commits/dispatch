# Dispatch

Dispatch is a lightweight job scheduler and resource management engine written in Rust. The planned command-line interface will let users submit, prioritise and monitor jobs, with support for concurrent execution, resource allocation, failure handling and automatic retries.

The current prototype simulates one processing interval for a single job. Run `cargo run` to see how much time the job used, how much work remains and how much capacity went unused.

## React dashboard (planned)

The first version will use React and TypeScript to display job data from the Rust scheduler through an HTTP API.

- **Queue** — Show pending, running, completed and failed jobs, ordered by priority within each state.
- **Job details** — Look up a job by ID to inspect its progress, retry count and latest error.
- **Capacity** — Show how many workers are busy and how many are available.

Start with a read-only view. Once the scheduler supports job controls, add actions to retry a failed job or cancel a queued one.
