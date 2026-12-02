pub fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }

    let n = n as u64;
    let mut divisor = 2u64;

    while divisor <= n / divisor {
        if n.is_multiple_of(divisor) {
            return false;
        }
        divisor += 1;
    }

    true
}

pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub fn is_power_of(base: u32, n: i64) -> bool {
    if n <= 0 || base < 2 {
        return false;
    }

    let base = i64::from(base);
    let mut n = n;

    while n % base == 0 {
        n /= base;
    }

    n == 1
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn has_three_divisors(n: u64) -> bool {
    let root = n.isqrt();

    root * root == n && root >= 2 && is_prime(root as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes() {
        assert!(is_prime(7));
        assert!(is_prime(2));
        assert!(!is_prime(42));
        assert!(!is_prime(91));
        assert!(!is_prime(1));
        assert!(!is_prime(0));
        assert!(!is_prime(-7));
    }

    #[test]
    fn prime_check_of_a_huge_number_returns() {
        assert!(!is_prime(i64::MAX));
    }

    #[test]
    fn greatest_common_divisor() {
        assert_eq!(gcd(21, 14), 7);
        assert_eq!(gcd(12, 18), 6);
    }

    #[test]
    fn powers() {
        for (base, n) in [(2, 16), (3, 81), (4, 64), (5, 125), (10, 1000), (17, 289), (3, 1)] {
            assert!(is_power_of(base, n), "{n} is a power of {base}");
        }
        for (base, n) in [(2, 0), (2, -8), (4, 8)] {
            assert!(!is_power_of(base, n), "{n} is not a power of {base}");
        }
    }

    #[test]
    fn leap_years() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2025));
    }

    #[test]
    fn three_divisors() {
        for n in [4, 9, 25] {
            assert!(has_three_divisors(n));
        }
        for n in [1, 6, 8, 16] {
            assert!(!has_three_divisors(n));
        }
    }
}
