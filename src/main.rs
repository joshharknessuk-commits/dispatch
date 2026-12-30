//Dispatch Main script
//imports
mod cli;
mod jobs;
use std::time::Instant;

fn main() {
    //intialise job
    let job_id: u64 = 1;
    let job_name: &str = "Prime Search";

    //Welcome message and programme start
    println!("Welcome to dispatch");

    //ask user for job id
    use cli::get_job_id;
    let user_job_id = get_job_id();

    //confirm job
    if job_id == user_job_id {
        println!("Job Confirmed")
    } else {
        println!("invalid job id");
        return;
    }

    println!("--------------------");
    println!(
        "Your Job: 
    Job ID:{job_id}
    Job Name:{job_name}"
    );

    // ask for uppper limit
    let limit: u64 = cli::get_upper_limit();
    //computation
    let start = Instant::now();
    let found: u64 = jobs::primes::count_primes(limit);
    let elapsed = start.elapsed();

    //throughput measurements
    let seconds: f64 = elapsed.as_secs_f64();

    let throughput: f64 = if seconds > 0.00 {
        limit as f64 / seconds
    } else {
        0.0
    };

    println!("--------------------");
    println!("Candidates checked: {limit}");
    println!("Primes found: {found}");
    println!("Status: Completed");
    println!("Elapsed: {elapsed:?}");
    println!("Throughput: {throughput}");
}
