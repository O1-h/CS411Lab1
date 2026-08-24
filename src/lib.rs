//! Lab 1: The Speedup Calculator -- library code.
//!
//! Complete the TODOs below.

use std::thread;
use std::time::Instant;

/// Given: sums all prime numbers below `limit` using trial division.
/// Deliberately unoptimized (that's the point -- it's the CPU-bound
/// sequential baseline you're going to parallelize and benchmark).
pub fn sequential_sum_of_primes(limit: u64) -> u64 {
    let mut sum: u64 = 0;
    for n in 2..limit {
        if is_prime(n) {
            sum += n;
        }
    }
    sum
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2u64;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

/// Parallel version: divide [2, limit) into `num_threads` contiguous
/// chunks, one thread per chunk, combine partial sums with a final
/// reduction. See the assignment, Part B,
/// Requirement 1.
pub fn parallel_sum_of_primes(limit: u64, num_threads: usize) -> u64 {
    if limit < 2 {
        return 0;
    }
    let chunk_size = (limit - 2) / num_threads as u64+1;
    let mut total = 0;

    thread::scope(|scope| {
        let mut handles = Vec::new();
        for t in 0..num_threads {
            let start = 2 + t as u64 * chunk_size;
            let mut end = start + chunk_size;
            if end > limit {
                end = limit;
            }
            if start < limit {
                let handle = scope.spawn(move || {
                    let mut sum = 0;
                    let mut n = start;
                    while n < end {
                        if is_prime(n) {
                            sum += n;
                        }
                        n += 1;
                    }
                    sum
                });
                handles.push(handle);
            }
        }
        for handle in handles {
            total += handle.join().unwrap();
        }
    });
    total
    // TODO: divide [2, limit) into `num_threads` contiguous chunks,
    // spawn one std::thread per chunk (each summing primes in its
    // chunk via is_prime), join all threads, and sum the partial
    // results. std::thread::scope is a clean way to do this without
    // needing Arc, since is_prime doesn't need any shared mutable
    // state -- only `limit` and each chunk's bounds, which can be
    // captured by the closures directly.
}

fn raise_not_implemented() -> u64 {
    panic!("parallel_sum_of_primes is not implemented yet")
}

/// Estimate the sequential fraction `s` (for Amdahl's Law) by timing
/// a portion of the algorithm that cannot be parallelized. See
/// Lab_01_The_Speedup_Calculator.md, Part B, Requirement 3.
///
/// Suggested approach: time sequential_sum_of_primes at a small fixed
/// limit (e.g. limit / 1000) as a proxy for fixed per-run overhead
/// (setup, the final reduction step), and time the full sequential
/// run at the real `limit`; the ratio of the former to the latter is
/// your estimated `s`. This is a rough estimate, not an exact
/// decomposition -- document your reasoning in Lab1_Theory.pdf.
pub fn measure_sequential_fraction(limit: u64) -> f64 {
    let small_limit = limit / 1000;

    let t1 = Instant::now();
    sequential_sum_of_primes(small_limit);
    let small_time = t1.elapsed().as_secs_f64();

    let t2 = Instant::now();
    sequential_sum_of_primes(limit);
    let big_time = t2.elapsed().as_secs_f64();

    let s = small_time / big_time;
    s
}

pub fn amdahl_speedup(s: f64, n: f64) -> f64 {
    1.0 / (s + (1.0 - s) / n)
}
