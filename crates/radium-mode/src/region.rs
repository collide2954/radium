use vstd::prelude::*;

#[cfg(verus_only)]
use radium_markdown::blocks::{Block, covered, well_cut};
#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use crate::highlight::proof::lemma_take_next;

use radium_markdown::blocks::split;

use crate::highlight::{byte_length, is_r};
use crate::mode::Mode;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn spans(text: Seq<u8>, offset: int, result: Option<(usize, usize)>) -> bool {
    match result {
        Some((start, end)) => {
            &&& start <= offset <= end <= text.len()
            &&& is_char_boundary(text, start as int)
            &&& is_char_boundary(text, end as int)
        },
        None => true,
    }
}

fn markdown_region(text: &str, offset: usize) -> (result: Option<(usize, usize)>)
    ensures
        spans(text.spec_bytes(), offset as int, result),
{
    let blocks = split(text);
    let size = byte_length(text);
    let mut start: usize = 0;
    let mut index: usize = 0;
    proof {
        assert(blocks@.take(0) =~= Seq::<Block>::empty());
    }
    while index < blocks.len()
        invariant
            size == text.spec_bytes().len(),
            valid_utf8(text.spec_bytes()),
            covered(blocks@) == size,
            well_cut(text.spec_bytes(), blocks@),
            index <= blocks@.len(),
            start == covered(blocks@.take(index as int)),
        decreases blocks@.len() - index,
    {
        let block = blocks[index];
        proof {
            lemma_take_next(text.spec_bytes(), blocks@, index as int);
        }
        let end = start + block.length;
        if start <= offset && (offset < end || (offset == end && end == size)) {
            if is_r(block.kind) {
                return Some((start, end));
            }
            return None;
        }
        start = end;
        index += 1;
    }
    None
}

#[must_use]
pub fn r_region(mode: Mode, text: &str, offset: usize) -> (result: Option<(usize, usize)>)
    ensures
        spans(text.spec_bytes(), offset as int, result),
{
    let size = byte_length(text);
    match mode {
        Mode::R => {
            if offset <= size {
                Some((0, size))
            } else {
                None
            }
        },
        Mode::Markdown => markdown_region(text, offset),
        Mode::Toml | Mode::Text | Mode::Directory => None,
    }
}

}
