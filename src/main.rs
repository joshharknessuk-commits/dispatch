fn main() {
    //intialise job
    let job_id: u64 = 1;
    let job_name: &str = "Process_CSV";
    let estimated_duration: u32 = 10;
    let mut remaining_duration: u32 = estimated_duration;
    let priority: u8 = 5;
    let retry_count: u8 = 0;
    let mut completed: bool = false;
    let processing_time: u32 = 3;
    let time_consumed: u32;
    let unused_time: u32;



    println!(
    "Job initialising:
    Job ID: {job_id}
    Job name: {job_name}
    Estimated duration: {estimated_duration}
    Remaining duration: {remaining_duration}
    Priority: {priority}
    Retry count: {retry_count}
    Completed: {completed}
    Processing time: {processing_time}"
    );

    if remaining_duration >= processing_time {
        time_consumed = processing_time;
        unused_time = 0;

        remaining_duration -= processing_time;

    } else {
        time_consumed = remaining_duration;
        unused_time = processing_time - remaining_duration;

        remaining_duration = 0;
    }

    println!("{remaining_duration}");
    println!("Time consumed: {time_consumed}");
    println!("Unused capacity: {unused_time}");
}

