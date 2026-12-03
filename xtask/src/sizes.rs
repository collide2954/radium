#[cfg(test)]
mod tests;

pub const LIMIT: usize = 400;

#[must_use]
pub fn excess_lines(source: &str) -> Option<usize> {
    let count = source.lines().count();
    (count > LIMIT).then_some(count)
}
