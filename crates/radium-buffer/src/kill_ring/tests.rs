use super::{KILL_RING_LIMIT, KillRing};

fn rotations(ring: &mut KillRing, count: usize) -> Vec<String> {
    (0..count)
        .filter_map(|_| ring.rotate(1).map(str::to_owned))
        .collect()
}

#[test]
fn starts_empty() {
    let ring = KillRing::new();
    assert_eq!(ring.current(), None);
    assert_eq!(ring.len(), 0);
    assert!(ring.is_empty());
    assert_eq!(KILL_RING_LIMIT, 120);
}

#[test]
fn gives_the_newest_kill() {
    let mut ring = KillRing::new();
    ring.kill("a".to_owned());
    ring.kill("b".to_owned());
    assert_eq!(ring.current(), Some("b"));
    assert_eq!(ring.len(), 2);
}

#[test]
fn rotates_to_older_kills_and_wraps() {
    let mut ring = KillRing::new();
    for text in ["a", "b", "c"] {
        ring.kill(text.to_owned());
    }
    assert_eq!(rotations(&mut ring, 4), ["b", "a", "c", "b"]);
    assert_eq!(ring.rotate(4), Some("a"));
    assert_eq!(ring.rotate(0), Some("a"));
}

#[test]
fn does_not_rotate_an_empty_ring() {
    let mut ring = KillRing::new();
    assert_eq!(ring.rotate(1), None);
}

#[test]
fn forgets_the_oldest_kill_at_the_limit() {
    let mut ring = KillRing::with_limit(2);
    for text in ["a", "b", "c"] {
        ring.kill(text.to_owned());
    }
    assert_eq!(ring.len(), 2);
    assert_eq!(rotations(&mut ring, 2), ["b", "c"]);
}

#[test]
fn keeps_at_least_one_kill() {
    let mut ring = KillRing::with_limit(0);
    ring.kill("a".to_owned());
    ring.kill("b".to_owned());
    assert_eq!(ring.len(), 1);
    assert_eq!(ring.current(), Some("b"));
}

#[test]
fn joins_consecutive_kills() {
    let mut ring = KillRing::new();
    ring.append("ab");
    assert_eq!(ring.current(), Some("ab"));
    ring.append("cd");
    ring.prepend("x");
    assert_eq!(ring.current(), Some("xabcd"));
    assert_eq!(ring.len(), 1);
    let mut other = KillRing::new();
    other.prepend("y");
    assert_eq!(other.current(), Some("y"));
}

#[test]
fn starts_again_at_the_newest_kill_after_a_kill() {
    let mut ring = KillRing::new();
    ring.kill("a".to_owned());
    ring.kill("b".to_owned());
    assert_eq!(ring.rotate(1), Some("a"));
    ring.kill("c".to_owned());
    assert_eq!(ring.current(), Some("c"));
    ring.append("d");
    assert_eq!(ring.current(), Some("cd"));
}

#[test]
fn ignores_empty_kills() {
    let mut ring = KillRing::new();
    ring.kill(String::new());
    ring.append("");
    ring.prepend("");
    assert!(ring.is_empty());
}
