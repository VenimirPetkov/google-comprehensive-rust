// Copyright 2023 Google LLC
// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests;

const MAX_FIB_INDEX: u32 = 47;
fn main() {
    let n = 20;
    println!("fib({n}) = {}", fib(n));
    println!("fib_iterative({n}) = {}", fib_iterative(n));
}

fn fib(n: u32) -> u32 {
    ensure_valid_input(n);
    if n < 2 {
        // The base case.
        n
    } else {
        // The recursive case.
        fib(n - 1) + fib(n - 2)
    }
}

fn fib_iterative(n: u32) -> u32 {
    ensure_valid_input(n);
    if n < 2 {
        // The base case.
        return n;
    }
    let mut res: u32 = 0;
    let mut prev = 0;
    let mut current = 1;
    for _ in 0..n - 1 {
        res = prev + current;
        prev = current;
        current = res;
    }
    res
}

fn ensure_valid_input(input: u32) {
    assert!(input <= MAX_FIB_INDEX, "Fibonacci overflow");
}
