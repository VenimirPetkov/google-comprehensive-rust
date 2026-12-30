use super::{fib, fib_iterative};

struct TestCase {
    val: u32,
    expected: u32,
}

const POSITIVE_CASES: &[TestCase] = &[
    TestCase {
        val: 0,
        expected: 0,
    },
    TestCase {
        val: 1,
        expected: 1,
    },
    TestCase {
        val: 2,
        expected: 1,
    },
    TestCase {
        val: 3,
        expected: 2,
    },
    TestCase {
        val: 4,
        expected: 3,
    },
    TestCase {
        val: 5,
        expected: 5,
    },
    TestCase {
        val: 6,
        expected: 8,
    },
    TestCase {
        val: 7,
        expected: 13,
    },
    TestCase {
        val: 8,
        expected: 21,
    },
    TestCase {
        val: 9,
        expected: 34,
    },
    TestCase {
        val: 10,
        expected: 55,
    },
    TestCase {
        val: 15,
        expected: 610,
    },
    TestCase {
        val: 20,
        expected: 6_765,
    },
    TestCase {
        val: 25,
        expected: 75_025,
    },
    TestCase {
        val: 30,
        expected: 832_040,
    },
    TestCase {
        val: 35,
        expected: 9_227_465,
    },
];

#[test]
fn test_fibonacci() {
    for case in POSITIVE_CASES {
        let actual = fib(case.val);
        assert_eq!(actual, case.expected, "Failed for input {}", case.val);
    }
}

#[test]
fn test_fibonacci_iterative() {
    for case in POSITIVE_CASES {
        let actual = fib_iterative(case.val);
        assert_eq!(actual, case.expected, "Failed for input {}", case.val);
    }
}

#[test]
fn test_iterative_max_value() {
    let input = 47;
    let expected = 2_971_215_073;
    let actual = fib_iterative(input);
    assert_eq!(actual, expected, "Failed for input {}", input);
}

#[test]
#[should_panic(expected = "Fibonacci overflow")]
fn test_recursive_overflow() {
    let _ = fib(48);
}

#[test]
#[should_panic(expected = "Fibonacci overflow")]
fn test_iterative_overflow() {
    let _ = fib_iterative(48);
}

#[test]
#[ignore = "Expensive recursive computation"]
fn test_recursive_max_value() {
    let input = 47;
    let expected = 2_971_215_073;
    let actual = fib(input);
    assert_eq!(actual, expected, "Failed for input {}", input);
}
