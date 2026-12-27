// cli access point for the dispatch programme
// allows user to enter there job id

use std::io;

pub fn get_job_id() -> u64{
        println!("Input Job Name:");

        let mut job_id= String::new();
            io::stdin()
        .read_line(&mut job_id)
        .expect("Failed to read input");

        let job_id: u64 = job_id
            .trim()
            .parse()
            .unwrap();

        job_id



} 


