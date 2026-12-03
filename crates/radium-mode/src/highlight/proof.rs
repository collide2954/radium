use vstd::prelude::*;

#[cfg(verus_only)]
use radium_face::{Run, total};
#[cfg(verus_only)]
use radium_markdown::blocks::{Block, covered, well_cut};
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, valid_utf8};

verus! {

pub proof fn lemma_r_total(runs: Seq<Run>, tokens: Seq<radium_syntax::token::Token>)
    requires
        radium_syntax::highlight::runs_match(runs, tokens),
    ensures
        total(runs) == radium_syntax::lexer::covered(tokens),
    decreases runs.len(),
{
    if runs.len() > 0 {
        let last = runs.len() - 1;
        assert(runs[last].length == tokens[last].length);
        assert forall|index: int| 0 <= index < runs.drop_last().len() implies #[trigger] runs.drop_last()[index].length
            == tokens.drop_last()[index].length by {
            assert(runs[index].length == tokens[index].length);
        }
        lemma_r_total(runs.drop_last(), tokens.drop_last());
    }
}

pub proof fn lemma_toml_total(runs: Seq<Run>, tokens: Seq<radium_toml::token::Token>)
    requires
        radium_toml::highlight::runs_match(runs, tokens),
    ensures
        total(runs) == radium_toml::lexer::covered(tokens),
    decreases runs.len(),
{
    if runs.len() > 0 {
        let last = runs.len() - 1;
        assert(runs[last].length == tokens[last].length);
        assert forall|index: int| 0 <= index < runs.drop_last().len() implies #[trigger] runs.drop_last()[index].length
            == tokens.drop_last()[index].length by {
            assert(runs[index].length == tokens[index].length);
        }
        lemma_toml_total(runs.drop_last(), tokens.drop_last());
    }
}

pub proof fn lemma_prefix(blocks: Seq<Block>, count: int)
    requires
        0 <= count <= blocks.len(),
    ensures
        covered(blocks.take(count)) <= covered(blocks),
    decreases blocks.len(),
{
    if count == blocks.len() {
        assert(blocks.take(count) =~= blocks);
    } else {
        lemma_prefix(blocks.drop_last(), count);
        assert(blocks.drop_last().take(count) =~= blocks.take(count));
    }
}

pub proof fn lemma_take_next(bytes: Seq<u8>, blocks: Seq<Block>, index: int)
    requires
        valid_utf8(bytes),
        well_cut(bytes, blocks),
        covered(blocks) == bytes.len(),
        0 <= index < blocks.len(),
    ensures
        covered(blocks.take(index + 1)) == covered(blocks.take(index)) + blocks[index].length,
        covered(blocks.take(index + 1)) <= bytes.len(),
        is_char_boundary(bytes, covered(blocks.take(index))),
        is_char_boundary(bytes, covered(blocks.take(index + 1))),
{
    assert(blocks.take(index + 1).drop_last() =~= blocks.take(index));
    lemma_prefix(blocks, index + 1);
}

}
