fn main() {
    // Spawn a thread with a larger stack to handle deep recursion
    let builder = std::thread::Builder::new().stack_size(256 * 1024 * 1024);
    let handler = builder.spawn(run).unwrap();
    handler.join().unwrap();
}

fn run() {
    // Known-answer checks — these will panic if your functions are wrong
    assert_eq!(collatz_length(1), 1, "length of 1 should be 1");
    assert_eq!(collatz_length(6), 9, "length of 6 should be 9");
    assert_eq!(collatz_length(27), 112, "length of 27 should be 112");
    println!("collatz_length checks passed.");

    let answer = longest_collatz(1_000_000);
    assert_eq!(answer, 837799, "longest below 1M should be 837799");
    println!("longest_collatz(1_000_000) = {}", answer);
    println!("All checks passed.");
}

fn collatz_length(n: u64) -> u64 {
    match n {
        1 => 1,
        _ => match n % 2 {
            0 => 1 + collatz_length(n / 2),
            _ => 1 + collatz_length(3 * n + 1),
        },
    }
}

fn longest_collatz(limit: u64) -> u64 {
    longest_collatz_helper(1, limit, 1, 1)
}

fn longest_collatz_helper(current: u64, limit: u64, best_n: u64, best_len: u64) -> u64 {
    match current >= limit {
        true => best_n,
        false => {
            let len = collatz_length(current);
            match len > best_len {
                true => longest_collatz_helper(current + 1, limit, current, len),
                false => longest_collatz_helper(current + 1, limit, best_n, best_len),
            }
        }
    }
}
