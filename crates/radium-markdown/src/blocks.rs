use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use self::proof::{cut, lemma_cut_boundary, lemma_push_block};

use self::fence::{Fence, closing, line_end, opening};

mod fence;
mod proof;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    R,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockKind {
    Prose,
    Fence,
    Code(Language),
    Cell(Language),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    pub kind: BlockKind,
    pub length: usize,
}

pub open spec fn covered(blocks: Seq<Block>) -> int
    decreases blocks.len(),
{
    if blocks.len() == 0 {
        0
    } else {
        covered(blocks.drop_last()) + blocks.last().length
    }
}

pub open spec fn well_cut(bytes: Seq<u8>, blocks: Seq<Block>) -> bool {
    &&& forall|index: int| 0 <= index < blocks.len() ==> #[trigger] blocks[index].length > 0
    &&& forall|count: int|
        0 <= count <= blocks.len() ==> is_char_boundary(bytes, #[trigger] covered(blocks.take(count)))
}

fn push_block(blocks: &mut Vec<Block>, kind: BlockKind, start: usize, end: usize, Ghost(bytes): Ghost<Seq<u8>>)
    requires
        valid_utf8(bytes),
        start == covered(old(blocks)@),
        start <= end <= bytes.len(),
        cut(bytes, end as int),
        well_cut(bytes, old(blocks)@),
    ensures
        covered(final(blocks)@) == end,
        well_cut(bytes, final(blocks)@),
{
    if start < end {
        let block = Block { kind, length: end - start };
        proof {
            lemma_cut_boundary(bytes, end as int);
            lemma_push_block(bytes, blocks@, block);
        }
        blocks.push(block);
    }
}

#[must_use]
pub fn split(text: &str) -> (blocks: Vec<Block>)
    ensures
        covered(blocks@) == text.spec_bytes().len(),
        well_cut(text.spec_bytes(), blocks@),
{
    let bytes = text.as_bytes();
    let mut blocks: Vec<Block> = Vec::new();
    let mut done: usize = 0;
    let mut at: usize = 0;
    let mut open: Option<Fence> = None;
    proof {
        assert(valid_utf8(bytes@));
        assert(blocks@.take(0) =~= blocks@);
    }
    while at < bytes.len()
        invariant
            bytes@ == text.spec_bytes(),
            valid_utf8(bytes@),
            done <= at <= bytes@.len(),
            done == covered(blocks@),
            cut(bytes@, at as int),
            well_cut(bytes@, blocks@),
        decreases bytes@.len() - at,
    {
        let end = line_end(bytes, at);
        match open {
            None => {
                if let Some(found) = opening(bytes, at, end) {
                    push_block(&mut blocks, BlockKind::Prose, done, at, Ghost(bytes@));
                    push_block(&mut blocks, BlockKind::Fence, at, end, Ghost(bytes@));
                    done = end;
                    open = Some(found);
                }
            },
            Some(fence) => {
                if closing(bytes, at, end, fence) {
                    push_block(&mut blocks, fence.kind, done, at, Ghost(bytes@));
                    push_block(&mut blocks, BlockKind::Fence, at, end, Ghost(bytes@));
                    done = end;
                    open = None;
                }
            },
        }
        at = end;
    }
    let kind = match open {
        None => BlockKind::Prose,
        Some(fence) => fence.kind,
    };
    push_block(&mut blocks, kind, done, at, Ghost(bytes@));
    blocks
}

}
