pub fn shuffle(nums: &[i64], n: usize) -> Option<Vec<i64>> {
    if n == 0 || nums.len() != 2 * n {
        return None;
    }

    let (xs, ys) = nums.split_at(n);

    Some(xs.iter().zip(ys).flat_map(|(x, y)| [*x, *y]).collect())
}

pub fn transform_by_parity(nums: &[i64]) -> Vec<u8> {
    let mut parities: Vec<u8> = nums.iter().map(|n| (n.rem_euclid(2)) as u8).collect();
    parities.sort_unstable();

    parities
}

pub fn is_valid_parentheses(input: &str) -> bool {
    let mut open = Vec::new();

    for symbol in input.chars() {
        match symbol {
            '(' | '[' | '{' => open.push(symbol),
            ')' | ']' | '}' => {
                let expected = match symbol {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if open.pop() != Some(expected) {
                    return false;
                }
            }
            _ => return false,
        }
    }

    open.is_empty()
}

pub fn fizzbuzz(start: i64, end: i64, rules: &[(i64, String)]) -> Vec<String> {
    (start..=end)
        .map(|n| {
            let word: String = rules
                .iter()
                .filter(|(divisor, _)| n % divisor == 0)
                .map(|(_, word)| word.as_str())
                .collect();

            if word.is_empty() { n.to_string() } else { word }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffles_halves_together() {
        assert_eq!(shuffle(&[2, 5, 1, 3, 4, 7], 3), Some(vec![2, 3, 5, 4, 1, 7]));
        assert_eq!(shuffle(&[1, 2, 3], 2), None);
        assert_eq!(shuffle(&[], 0), None);
    }

    #[test]
    fn parity_transform_sorts_zeros_first() {
        assert_eq!(transform_by_parity(&[4, 3, 2, 1]), vec![0, 0, 1, 1]);
        assert_eq!(transform_by_parity(&[-3, 2]), vec![0, 1]);
    }

    #[test]
    fn parentheses() {
        assert!(is_valid_parentheses("{[()]}"));
        assert!(is_valid_parentheses("()[]{}"));
        assert!(!is_valid_parentheses("(]"));
        assert!(!is_valid_parentheses("([)]"));
        assert!(!is_valid_parentheses("("));
    }

    #[test]
    fn fizzbuzz_joins_matching_words() {
        let rules = [(3, "Fizz".to_string()), (5, "Buzz".into()), (7, "Jazz".into())];
        let result = fizzbuzz(1, 105, &rules);

        assert_eq!(result[2], "Fizz");
        assert_eq!(result[14], "FizzBuzz");
        assert_eq!(result[34], "BuzzJazz");
        assert_eq!(result[104], "FizzBuzzJazz");
        assert_eq!(result[0], "1");
    }
}
