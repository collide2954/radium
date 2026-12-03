use vstd::prelude::*;

#[cfg(verus_only)]
use radium_face::{lemma_total_append, total};
#[cfg(verus_only)]
use radium_markdown::blocks::{Block, covered, well_cut};
#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, valid_utf8};

use radium_face::{Face, Run};
use radium_markdown::blocks::{BlockKind, Language, split};

use crate::mode::Mode;

pub(crate) mod proof;

#[cfg(verus_only)]
use self::proof::{lemma_r_total, lemma_take_next, lemma_toml_total};

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

fn r_runs(text: &str) -> (runs: Vec<Run>)
    ensures
        total(runs@) == text.spec_bytes().len(),
{
    let tree = radium_syntax::parser::parse(text);
    let runs = radium_syntax::highlight::highlight(&tree);
    proof {
        lemma_r_total(runs@, radium_syntax::tree::tokens_of(tree.spec_entries()));
    }
    runs
}

fn toml_runs(text: &str) -> (runs: Vec<Run>)
    ensures
        total(runs@) == text.spec_bytes().len(),
{
    let tree = radium_toml::parser::parse(text);
    let runs = radium_toml::highlight::highlight(&tree, text);
    proof {
        lemma_toml_total(runs@, radium_toml::tree::tokens_of(tree.spec_entries()));
    }
    runs
}

fn plain(length: usize) -> (runs: Vec<Run>)
    ensures
        total(runs@) == length,
{
    if length == 0 {
        Vec::new()
    } else {
        plain_face(Face::Default, length)
    }
}

#[verifier::external_body]
fn piece(text: &str, start: usize, end: usize) -> (part: &str)
    requires
        start <= end <= text.spec_bytes().len(),
        is_char_boundary(text.spec_bytes(), start as int),
        is_char_boundary(text.spec_bytes(), end as int),
    ensures
        part.spec_bytes() == text.spec_bytes().subrange(start as int, end as int),
{
    &text[start..end]
}

#[allow(clippy::needless_as_bytes, reason = "Verus specifies as_bytes but not the length of a str")]
pub(crate) fn byte_length(text: &str) -> (length: usize)
    ensures
        length == text.spec_bytes().len(),
{
    text.as_bytes().len()
}

fn block_face(kind: BlockKind) -> Face {
    match kind {
        BlockKind::Fence => Face::Comment,
        _ => Face::Default,
    }
}

pub(crate) fn is_r(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Code(Language::R) | BlockKind::Cell(Language::R))
}

fn add_runs(runs: &mut Vec<Run>, more: Vec<Run>)
    ensures
        total(final(runs)@) == total(old(runs)@) + total(more@),
{
    let mut more = more;
    proof {
        lemma_total_append(runs@, more@);
    }
    runs.append(&mut more);
}

fn markdown_runs(text: &str) -> (runs: Vec<Run>)
    ensures
        total(runs@) == text.spec_bytes().len(),
{
    let blocks = split(text);
    #[allow(unused_variables, reason = "only the loop invariant reads the size")]
    let size = byte_length(text);
    let mut runs: Vec<Run> = Vec::new();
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
            total(runs@) == start,
        decreases blocks@.len() - index,
    {
        let block = blocks[index];
        proof {
            lemma_take_next(text.spec_bytes(), blocks@, index as int);
        }
        let end = start + block.length;
        if is_r(block.kind) {
            add_runs(&mut runs, r_runs(piece(text, start, end)));
        } else {
            add_runs(&mut runs, plain_face(block_face(block.kind), block.length));
        }
        start = end;
        index += 1;
    }
    proof {
        assert(blocks@.take(blocks@.len() as int) =~= blocks@);
    }
    runs
}

fn plain_face(face: Face, length: usize) -> (runs: Vec<Run>)
    ensures
        total(runs@) == length,
{
    let runs = vec![Run { face, length }];
    proof {
        assert(runs@.drop_last() =~= Seq::<Run>::empty());
        reveal_with_fuel(total, 2);
    }
    runs
}

#[must_use]
pub fn highlight(mode: Mode, text: &str) -> (runs: Vec<Run>)
    ensures
        total(runs@) == text.spec_bytes().len(),
{
    match mode {
        Mode::R => r_runs(text),
        Mode::Toml => toml_runs(text),
        Mode::Markdown => markdown_runs(text),
        Mode::Text | Mode::Directory => plain(byte_length(text)),
    }
}

}
