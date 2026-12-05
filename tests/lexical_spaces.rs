//! Checks every hand-written lexical space against a regular expression of
//! its XSD pattern, on inputs built from fragments near its boundaries.

use regex::Regex;

/// Deterministic xorshift generator, so failures reproduce.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Every concatenation of up to `exhaustive` fragments, then `random`
/// concatenations of up to `max` fragments.
fn inputs(fragments: &[&str], exhaustive: usize, random: usize, max: usize) -> Vec<String> {
    let mut result = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..exhaustive {
        layer = layer.iter().flat_map(|prefix| fragments.iter().map(move |f| format!("{prefix}{f}"))).collect();
        result.extend(layer.iter().cloned());
    }

    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..random {
        let len = 1 + rng.below(max);
        result.push((0..len).map(|_| fragments[rng.below(fragments.len())]).collect());
    }

    result
}

/// Asserts that `accepts` agrees with `pattern` on every input, and that the
/// inputs exercise both sides of it.
fn assert_lexical_space(accepts: impl Fn(&str) -> bool, pattern: &str, inputs: &[String]) {
    let regex = Regex::new(&format!(r"\A(?:{pattern})\z")).unwrap();

    let wrong: Vec<_> = inputs.iter().filter(|s| accepts(s) != regex.is_match(s)).collect();
    assert!(
        wrong.is_empty(),
        "{} of {} inputs disagree with `{pattern}`, e.g. {:?}",
        wrong.len(),
        inputs.len(),
        &wrong[..wrong.len().min(10)]
    );

    let accepted = inputs.iter().filter(|s| accepts(s)).count();
    assert!(
        accepted > 0 && accepted < inputs.len(),
        "inputs for `{pattern}` are all accepted or all rejected"
    );
}

#[test]
fn language() {
    let fragments = ["a", "Z", "q", "0", "9", "-", "é", " ", "abcdefgh", "abcdefg"];
    assert_lexical_space(
        |s| xsd_rs::Language::new(s).is_ok(),
        "[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*",
        &inputs(&fragments, 4, 50_000, 8),
    );
}
