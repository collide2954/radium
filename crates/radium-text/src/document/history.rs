use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, is_continuation_byte, valid_utf8};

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

pub proof fn lemma_join_applies(grand: Seq<u8>, middle: Seq<u8>, last: Seq<u8>, first: State, second: State, merged: State)
    requires
        applies(grand, middle, first),
        applies(middle, last, second),
        second.removed@.len() == 0,
        second.start == first.start + inserted_bytes(first).len(),
        merged.start == first.start,
        merged.removed@ == first.removed@,
        merged.inserted@ == first.inserted@ + second.inserted@,
    ensures
        applies(grand, last, merged),
{
    let start = first.start as int;
    let end = start + removed_bytes(first).len();
    let joint = second.start as int;
    assert(removed_bytes(second) =~= Seq::<u8>::empty());
    assert(inserted_bytes(merged) == inserted_bytes(first) + inserted_bytes(second));
    assert(middle.take(joint) =~= grand.take(start) + inserted_bytes(first));
    assert(middle.skip(joint) =~= grand.skip(end));
    assert(last =~= spliced(grand, start, end, inserted_bytes(merged)));
}

pub open spec fn joins(first: State, second: State, merged: State) -> bool {
    &&& merged.parent == first.parent
    &&& {
        ||| {
            &&& second.removed@.len() == 0
            &&& second.start == first.start + inserted_bytes(first).len()
            &&& merged.start == first.start
            &&& merged.removed@ == first.removed@
            &&& merged.inserted@ == first.inserted@ + second.inserted@
        }
        ||| {
            &&& first.inserted@.len() == 0
            &&& second.inserted@.len() == 0
            &&& merged.inserted@.len() == 0
            &&& second.start + removed_bytes(second).len() == first.start
            &&& merged.start == second.start
            &&& merged.removed@ == second.removed@ + first.removed@
        }
        ||| {
            &&& first.inserted@.len() == 0
            &&& second.inserted@.len() == 0
            &&& merged.inserted@.len() == 0
            &&& second.start == first.start
            &&& merged.start == first.start
            &&& merged.removed@ == first.removed@ + second.removed@
        }
    }
}

pub proof fn lemma_join_backward(grand: Seq<u8>, middle: Seq<u8>, last: Seq<u8>, first: State, second: State, merged: State)
    requires
        valid_utf8(grand),
        valid_utf8(middle),
        applies(grand, middle, first),
        applies(middle, last, second),
        first.inserted@.len() == 0,
        second.inserted@.len() == 0,
        merged.inserted@.len() == 0,
        second.start + removed_bytes(second).len() == first.start,
        merged.start == second.start,
        merged.removed@ == second.removed@ + first.removed@,
    ensures
        applies(grand, last, merged),
{
    let cut = first.start as int;
    let end = cut + removed_bytes(first).len();
    let start = second.start as int;
    assert(inserted_bytes(first) =~= Seq::<u8>::empty());
    assert(inserted_bytes(second) =~= Seq::<u8>::empty());
    assert(inserted_bytes(merged) =~= Seq::<u8>::empty());
    assert(removed_bytes(merged) == removed_bytes(second) + removed_bytes(first));
    assert(middle.take(cut) =~= grand.take(cut));
    if start < cut {
        assert(middle[start] == grand[start]);
    }
    assert(grand.subrange(start, end) =~= removed_bytes(second) + removed_bytes(first));
    assert(last =~= spliced(grand, start, end, inserted_bytes(merged)));
}

pub proof fn lemma_join_forward(grand: Seq<u8>, middle: Seq<u8>, last: Seq<u8>, first: State, second: State, merged: State)
    requires
        valid_utf8(grand),
        valid_utf8(middle),
        applies(grand, middle, first),
        applies(middle, last, second),
        first.inserted@.len() == 0,
        second.inserted@.len() == 0,
        merged.inserted@.len() == 0,
        second.start == first.start,
        merged.start == first.start,
        merged.removed@ == first.removed@ + second.removed@,
    ensures
        applies(grand, last, merged),
{
    let start = first.start as int;
    let gap = removed_bytes(first).len();
    let inner = start + removed_bytes(second).len();
    let end = inner + gap;
    assert(inserted_bytes(first) =~= Seq::<u8>::empty());
    assert(inserted_bytes(second) =~= Seq::<u8>::empty());
    assert(inserted_bytes(merged) =~= Seq::<u8>::empty());
    assert(removed_bytes(merged) == removed_bytes(first) + removed_bytes(second));
    assert(middle.skip(start) =~= grand.skip(start + gap));
    assert(middle.len() == grand.len() - gap);
    if inner < middle.len() {
        assert(middle[inner] == grand[end]);
        assert(is_continuation_byte(middle[inner]) == is_continuation_byte(grand[end]));
        assert(is_char_boundary(middle, inner));
        assert(is_char_boundary(grand, end));
    } else {
        assert(is_char_boundary(grand, grand.len() as int));
        assert(end == grand.len());
    }
    assert(grand.subrange(start, end) =~= removed_bytes(first) + removed_bytes(second));
    assert(last =~= spliced(grand, start, end, inserted_bytes(merged)));
}

pub proof fn lemma_joins_applies(grand: Seq<u8>, middle: Seq<u8>, last: Seq<u8>, first: State, second: State, merged: State)
    requires
        valid_utf8(grand),
        valid_utf8(middle),
        applies(grand, middle, first),
        applies(middle, last, second),
        joins(first, second, merged),
    ensures
        applies(grand, last, merged),
{
    if second.removed@.len() == 0 && second.start == first.start + inserted_bytes(first).len()
        && merged.start == first.start && merged.removed@ == first.removed@ && merged.inserted@
        == first.inserted@ + second.inserted@ {
        lemma_join_applies(grand, middle, last, first, second, merged);
    } else if second.start + removed_bytes(second).len() == first.start && merged.start
        == second.start && merged.removed@ == second.removed@ + first.removed@ {
        lemma_join_backward(grand, middle, last, first, second, merged);
    } else {
        lemma_join_forward(grand, middle, last, first, second, merged);
    }
}

pub proof fn lemma_history_join(
    texts: Seq<Seq<u8>>,
    states: Seq<State>,
    redo: Seq<Option<usize>>,
    merged: State,
)
    requires
        history_holds(texts, states, redo),
        3 <= texts.len(),
        states[texts.len() - 1].parent == texts.len() - 2,
        joins(states[texts.len() - 2], states[texts.len() - 1], merged),
    ensures
        history_holds(
            texts.take(texts.len() - 1).update(texts.len() - 2, texts[texts.len() - 1]),
            states.take(texts.len() - 1).update(texts.len() - 2, merged),
            redo.take(texts.len() - 1).update(texts.len() - 2, None),
        ),
{
    let last = texts.len() - 1;
    let middle = texts.len() - 2;
    let new_texts = texts.take(last).update(middle, texts[last]);
    let new_states = states.take(last).update(middle, merged);
    let new_redo = redo.take(last).update(middle, None);
    assert(step_holds(texts, states, last));
    assert(step_holds(texts, states, middle));
    let grand = states[middle].parent as int;
    assert(text_holds(texts[grand]));
    assert(text_holds(texts[middle]));
    lemma_joins_applies(texts[grand], texts[middle], texts[last], states[middle], states[last], merged);
    assert forall|node: int| 0 <= node < new_texts.len() implies #[trigger] text_holds(
        new_texts[node],
    ) by {
        if node == middle {
            assert(text_holds(texts[last]));
        } else {
            assert(text_holds(texts[node]));
        }
    }
    assert forall|node: int| 1 <= node < new_texts.len() implies #[trigger] step_holds(
        new_texts,
        new_states,
        node,
    ) by {
        if node != middle {
            assert(step_holds(texts, states, node));
            assert(new_states[node] == states[node]);
            assert(states[node].parent != middle);
        }
    }
    assert forall|node: int| 0 <= node < new_redo.len() implies #[trigger] redo_holds(
        new_states,
        new_redo[node],
        node,
    ) by {
        if node != middle {
            assert(redo_holds(states, redo[node], node));
            assert(new_redo[node] == redo[node]);
            match redo[node] {
                Some(child) => {
                    assert(child != last);
                },
                None => {},
            }
        }
    }
}

}
