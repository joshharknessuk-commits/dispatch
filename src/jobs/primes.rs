pub fn is_prime(number: u64) -> bool {
    //guard clause
    if number < 2 {
        return false;
    }

    for i in 2..number {
        if number % i == 0 {
            return false;
        }
    }

    true
}

pub fn count_primes(limit: u64) -> u64 {
    let mut count: u64 = 0;

    for candidate in 1..=limit {
        if is_prime(candidate) {
            count += 1;
        }
    }

    count
}

//fucntion to allow programme to count primes at the beginning or end of a given batch
pub fn count_primes_in_range(start: u64, end: u64) -> u64 {
    let mut count:u64 = 0;

    for candidate in start..=end {
        if is_prime(candidate) {
            count += 1;
        }
    }
    count
}












//tests
#[test]
fn counts_include_the_upper_limit() {
    assert_eq!(count_primes(10), 4);
    assert_eq!(count_primes(11), 5);
}

#[test]
fn handles_edge_cases() {
    assert_eq!(is_prime(1), false);
    assert_eq!(is_prime(2), true);
}

#[test]
fn handles_large_numbers() {
    assert_eq!(count_primes(20_000), 2262);
    assert_eq!(count_primes(100_000), 9592);
}

#[test]
fn test_range() {
    let result = count_primes_in_range(1, 100);

    println!("{result}");
}
