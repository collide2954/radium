use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn line_feeds(bytes: Seq<u8>) -> nat
    decreases bytes.len(),
{
    if bytes.len() == 0 {
        0
    } else {
        line_feeds(bytes.drop_last()) + if bytes.last() == 10u8 {
            1nat
        } else {
            0nat
        }
    }
}

pub proof fn lemma_line_feeds_take(bytes: Seq<u8>, count: int)
    requires
        0 <= count < bytes.len(),
    ensures
        line_feeds(bytes.take(count + 1)) == line_feeds(bytes.take(count)) + if bytes[count]
            == 10u8 {
            1nat
        } else {
            0nat
        },
{
    assert(bytes.take(count + 1).drop_last() =~= bytes.take(count));
}

pub proof fn lemma_line_feeds_concat(left: Seq<u8>, right: Seq<u8>)
    ensures
        line_feeds(left + right) == line_feeds(left) + line_feeds(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        lemma_line_feeds_concat(left, right.drop_last());
    }
}

pub proof fn lemma_line_feeds_bound(bytes: Seq<u8>)
    ensures
        line_feeds(bytes) <= bytes.len(),
    decreases bytes.len(),
{
    if bytes.len() > 0 {
        lemma_line_feeds_bound(bytes.drop_last());
    }
}

#[must_use]
pub fn count_line_feeds(bytes: &[u8], end: usize) -> (result: usize)
    ensures
        result == line_feeds(bytes@.take(if end < bytes@.len() { end as int } else { bytes@.len() as int })),
{
    let stop = if end < bytes.len() {
        end
    } else {
        bytes.len()
    };
    let mut count: usize = 0;
    let mut index: usize = 0;
    while index < stop
        invariant
            stop <= bytes@.len(),
            index <= stop,
            count == line_feeds(bytes@.take(index as int)),
            count <= index,
        decreases stop - index,
    {
        proof {
            lemma_line_feeds_take(bytes@, index as int);
        }
        if bytes[index] == 10 {
            count += 1;
        }
        index += 1;
    }
    count
}

pub fn find_line_feed(bytes: &[u8], number: usize) -> (result: Result<usize, usize>)
    ensures
        match result {
            Ok(at) => at < bytes@.len() && bytes@[at as int] == 10u8 && line_feeds(
                bytes@.take(at as int),
            ) == number,
            Err(count) => count == line_feeds(bytes@) && count <= number,
        },
{
    let mut seen: usize = 0;
    let mut index: usize = 0;
    while index < bytes.len()
        invariant
            index <= bytes@.len(),
            seen == line_feeds(bytes@.take(index as int)),
            seen <= number,
        decreases bytes@.len() - index,
    {
        proof {
            lemma_line_feeds_take(bytes@, index as int);
        }
        if bytes[index] == 10 {
            if seen == number {
                return Ok(index);
            }
            seen += 1;
        }
        index += 1;
    }
    proof {
        assert(bytes@.take(index as int) =~= bytes@);
    }
    Err(seen)
}

}
