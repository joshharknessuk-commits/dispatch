// cli access point for the dispatch programme
// allows user to enter there job id

use std::io;

//get user input for their job id
pub fn get_job_id() -> u64 {
    println!("Input Job ID:");

    let mut job_id = String::new();
    io::stdin()
        .read_line(&mut job_id)
        .expect("Failed to read input");

    let job_id: u64 = job_id.trim().parse().unwrap();

    job_id
}

//request the upper limitm for thier priome number search
pub fn get_upper_limit() -> u64 {
    loop {
        println!("Input upper limit between 0 and 20,000");

        let mut upper_limit = String::new();

        io::stdin()
            .read_line(&mut upper_limit)
            .expect("Failed to read input");

        if let Ok(value) = upper_limit.trim().parse::<u64>() {
            if value <= 20_000 {
                return value;
            }
        }

        println!("Invalid input, please try again.");
    }
}
