use super::filter;
use crate::pattern::Pattern;

#[test]
fn keeps_the_matching_candidates_in_order() {
    let candidates = ["read.csv", "write.csv", "read.table", "readr::read_csv"];
    assert_eq!(filter(&Pattern::new("read csv"), &candidates), [0, 3]);
    assert_eq!(filter(&Pattern::new("csv"), &candidates), [0, 1, 3]);
    assert_eq!(filter(&Pattern::new(""), &candidates), [0, 1, 2, 3]);
    assert_eq!(filter(&Pattern::new("zzz"), &candidates), []);
    assert_eq!(filter(&Pattern::new("a"), &[]), []);
}

#[test]
fn agrees_with_a_simple_matcher_on_random_text() {
    let alphabet = b"abAB ";
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..2000 {
        let input: String = (0..next() % 6)
            .map(|_| char::from(alphabet[usize::try_from(next() % 5).unwrap()]))
            .collect();
        let candidate: String = (0..next() % 8)
            .map(|_| char::from(alphabet[usize::try_from(next() % 4).unwrap()]))
            .collect();
        let expected = input
            .split(' ')
            .filter(|part| !part.is_empty())
            .all(|part| {
                if part.chars().any(|c| c.is_ascii_uppercase()) {
                    candidate.contains(part)
                } else {
                    candidate.to_ascii_lowercase().contains(part)
                }
            });
        assert_eq!(
            Pattern::new(&input).matches(&candidate),
            expected,
            "{input:?} {candidate:?}"
        );
    }
}
