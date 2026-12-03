use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use crate::rope::spliced;
#[cfg(verus_only)]
use crate::splice::lemma_splice_valid;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub struct State {
    pub parent: usize,
    pub start: usize,
    pub removed: String,
    pub inserted: String,
}

pub open spec fn removed_bytes(state: State) -> Seq<u8> {
    encode_utf8(state.removed@)
}

pub open spec fn inserted_bytes(state: State) -> Seq<u8> {
    encode_utf8(state.inserted@)
}

pub open spec fn applies(before: Seq<u8>, after: Seq<u8>, state: State) -> bool {
    let start = state.start as int;
    let end = start + removed_bytes(state).len();
    &&& end <= before.len()
    &&& is_char_boundary(before, start)
    &&& is_char_boundary(before, end)
    &&& before.subrange(start, end) == removed_bytes(state)
    &&& after == spliced(before, start, end, inserted_bytes(state))
}

pub open spec fn text_holds(text: Seq<u8>) -> bool {
    valid_utf8(text) && text.len() <= usize::MAX
}

pub open spec fn step_holds(texts: Seq<Seq<u8>>, states: Seq<State>, node: int) -> bool {
    let parent = states[node].parent as int;
    parent < node && applies(texts[parent], texts[node], states[node])
}

pub open spec fn redo_holds(states: Seq<State>, entry: Option<usize>, node: int) -> bool {
    match entry {
        Some(child) => 1 <= child < states.len() && states[child as int].parent == node,
        None => true,
    }
}

pub open spec fn history_holds(
    texts: Seq<Seq<u8>>,
    states: Seq<State>,
    redo: Seq<Option<usize>>,
) -> bool {
    &&& 1 <= texts.len()
    &&& states.len() == texts.len()
    &&& redo.len() == texts.len()
    &&& forall|node: int| 0 <= node < texts.len() ==> #[trigger] text_holds(texts[node])
    &&& forall|node: int| 1 <= node < texts.len() ==> #[trigger] step_holds(texts, states, node)
    &&& forall|node: int| 0 <= node < redo.len() ==> #[trigger] redo_holds(states, redo[node], node)
}

pub proof fn lemma_undo(before: Seq<u8>, after: Seq<u8>, state: State)
    requires
        applies(before, after, state),
        valid_utf8(before),
    ensures
        state.start + inserted_bytes(state).len() <= after.len(),
        is_char_boundary(after, state.start as int),
        is_char_boundary(after, state.start + inserted_bytes(state).len()),
        before == spliced(
            after,
            state.start as int,
            state.start + inserted_bytes(state).len(),
            removed_bytes(state),
        ),
{
    let start = state.start as int;
    let end = start + removed_bytes(state).len();
    let inserted = inserted_bytes(state);
    lemma_splice_valid(before, start, end, inserted);
    assert(after.take(start) =~= before.take(start));
    assert(after.skip(start + inserted.len()) =~= before.skip(end));
    assert(before =~= before.take(start) + removed_bytes(state) + before.skip(end));
}

pub proof fn lemma_history_push(
    texts: Seq<Seq<u8>>,
    states: Seq<State>,
    redo: Seq<Option<usize>>,
    text: Seq<u8>,
    state: State,
)
    requires
        history_holds(texts, states, redo),
        state.parent < texts.len(),
        applies(texts[state.parent as int], text, state),
        text_holds(text),
    ensures
        history_holds(texts.push(text), states.push(state), redo.push(None)),
{
    let new_texts = texts.push(text);
    let new_states = states.push(state);
    let new_redo = redo.push(None);
    assert forall|node: int| 0 <= node < new_texts.len() implies #[trigger] text_holds(
        new_texts[node],
    ) by {
        if node < texts.len() {
            assert(text_holds(texts[node]));
        }
    }
    assert forall|node: int| 1 <= node < new_texts.len() implies #[trigger] step_holds(
        new_texts,
        new_states,
        node,
    ) by {
        if node < texts.len() {
            assert(step_holds(texts, states, node));
            assert(new_states[node] == states[node]);
        }
    }
    assert forall|node: int| 0 <= node < new_redo.len() implies #[trigger] redo_holds(
        new_states,
        new_redo[node],
        node,
    ) by {
        if node < redo.len() {
            assert(redo_holds(states, redo[node], node));
            assert(new_redo[node] == redo[node]);
        }
    }
}

pub proof fn lemma_history_redo(
    texts: Seq<Seq<u8>>,
    states: Seq<State>,
    redo: Seq<Option<usize>>,
    child: usize,
)
    requires
        history_holds(texts, states, redo),
        1 <= child < texts.len(),
    ensures
        history_holds(texts, states, redo.update(states[child as int].parent as int, Some(child))),
{
    assert(step_holds(texts, states, child as int));
    let parent = states[child as int].parent as int;
    let new_redo = redo.update(parent, Some(child));
    assert forall|node: int| 0 <= node < new_redo.len() implies #[trigger] redo_holds(
        states,
        new_redo[node],
        node,
    ) by {
        if node != parent {
            assert(new_redo[node] == redo[node]);
            assert(redo_holds(states, redo[node], node));
        }
    }
}

}
