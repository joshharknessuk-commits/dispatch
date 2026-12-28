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