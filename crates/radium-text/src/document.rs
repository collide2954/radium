use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use self::history::{
    applies, history_holds, inserted_bytes, joins, lemma_history_join, lemma_history_push,
    lemma_history_redo, lemma_undo, redo_holds, removed_bytes, step_holds, text_holds,
};
#[cfg(verus_only)]
use crate::rope::spliced;
#[cfg(verus_only)]
use crate::splice::lemma_splice_valid;

use self::history::State;
use crate::rope::{EditError, Rope, byte_length};
use crate::span::Span;

mod history;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub struct Document {
    rope: Rope,
    states: Vec<State>,
    redo: Vec<Option<usize>>,
    current: usize,
    texts: Ghost<Seq<Seq<u8>>>,
}

impl Document {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& history_holds(self.texts@, self.states@, self.redo@)
        &&& self.current < self.texts@.len()
        &&& self.rope.spec_bytes() == self.texts@[self.current as int]
    }

    pub closed spec fn spec_text(&self) -> Seq<u8> {
        self.rope.spec_bytes()
    }

    pub closed spec fn spec_undo_text(&self) -> Option<Seq<u8>> {
        if self.current == 0 {
            None
        } else {
            Some(self.texts@[self.states@[self.current as int].parent as int])
        }
    }

    pub closed spec fn spec_redo_text(&self) -> Option<Seq<u8>> {
        match self.redo@[self.current as int] {
            Some(child) => Some(self.texts@[child as int]),
            None => None,
        }
    }

    pub proof fn lemma_valid(tracked &self)
        ensures
            valid_utf8(self.spec_text()),
            self.spec_text().len() <= usize::MAX,
    {
        use_type_invariant(self);
        self.rope.lemma_valid();
        self.rope.lemma_fits();
    }

    #[must_use]
    pub fn new(text: &str) -> (result: Document)
        ensures
            result.spec_text() == text.spec_bytes(),
            result.spec_undo_text() == None::<Seq<u8>>,
            result.spec_redo_text() == None::<Seq<u8>>,
    {
        let rope = Rope::from_text(text);
        let root = State { parent: 0, start: 0, removed: String::new(), inserted: String::new() };
        let states = vec![root];
        let redo = vec![None];
        let ghost texts = seq![rope.spec_bytes()];
        proof {
            rope.lemma_fits();
            assert(valid_utf8(encode_utf8(text@)));
            assert(text_holds(texts[0]));
            assert(redo@[0] == None::<usize>);
        }
        Document { rope, states, redo, current: 0, texts: Ghost(texts) }
    }

    #[must_use]
    pub fn rope(&self) -> (result: &Rope)
        ensures
            result.spec_bytes() == self.spec_text(),
    {
        &self.rope
    }

    fn take(&mut self) -> (result: Document)
        ensures
            result == *old(self),
    {
        let mut previous = Document::new("");
        core::mem::swap(self, &mut previous);
        previous
    }

    pub fn edit(&mut self, span: Span, text: &str) -> (result: Result<(), EditError>)
        ensures
            match result {
                Ok(()) => final(self).spec_text() == spliced(
                    old(self).spec_text(),
                    span.spec_start(),
                    span.spec_end(),
                    text.spec_bytes(),
                ) && final(self).spec_undo_text() == Some(old(self).spec_text())
                    && final(self).spec_redo_text() == None::<Seq<u8>>,
                Err(error) => *final(self) == *old(self) && match error {
                    EditError::OutOfRange => span.spec_end() > old(self).spec_text().len(),
                    EditError::NotCharBoundary => !is_char_boundary(
                        old(self).spec_text(),
                        span.spec_start(),
                    ) || !is_char_boundary(old(self).spec_text(), span.spec_end()),
                    EditError::TooLong => old(self).spec_text().len() - span.spec_len()
                        + text.spec_bytes().len() > usize::MAX,
                },
            },
    {
        let removed = self.rope.slice(span)?;
        let start = span.start();
        let end = span.end();
        if self.rope.len() - (end - start) > usize::MAX - byte_length(text) {
            return Err(EditError::TooLong);
        }
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let ghost texts = previous.texts@;
        let mut rope = previous.rope;
        let mut states = previous.states;
        let mut redo = previous.redo;
        let current = previous.current;
        let ghost before = rope.spec_bytes();
        rope.splice(start, end, text);
        let state = State { parent: current, start, removed, inserted: text.to_owned() };
        proof {
            assert(text_holds(texts[current as int]));
            lemma_splice_valid(before, start as int, end as int, text.spec_bytes());
            assert(applies(before, rope.spec_bytes(), state));
            lemma_history_push(texts, states@, redo@, rope.spec_bytes(), state);
        }
        let next = states.len();
        states.push(state);
        redo.push(None);
        let ghost after = texts.push(rope.spec_bytes());
        *self = Document { rope, states, redo, current: next, texts: Ghost(after) };
        Ok(())
    }

    pub fn join_last(&mut self) -> (result: bool)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            result ==> final(self).spec_redo_text() == None::<Seq<u8>>,
            !result ==> *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
        }
        let current = self.current;
        if current < 2 || current != self.states.len() - 1 {
            return false;
        }
        let middle = current - 1;
        if self.states[current].parent != middle {
            return false;
        }
        let Some(merged) = merged_state(&self.states[middle], &self.states[current]) else {
            return false;
        };
        let previous = self.take();
        let rope = previous.rope;
        let mut states = previous.states;
        let mut redo = previous.redo;
        let ghost texts = previous.texts@;
        proof {
            lemma_history_join(texts, states@, redo@, merged);
        }
        states.truncate(current);
        states.set(middle, merged);
        redo.truncate(current);
        redo.set(middle, None);
        let ghost joined = texts.take(current as int).update(middle as int, texts[current as int]);
        *self = Document { rope, states, redo, current: middle, texts: Ghost(joined) };
        true
    }

    pub fn undo(&mut self) -> (result: bool)
        ensures
            match old(self).spec_undo_text() {
                Some(text) => result && final(self).spec_text() == text
                    && final(self).spec_redo_text() == Some(old(self).spec_text()),
                None => !result && *final(self) == *old(self),
            },
    {
        if self.current == 0 {
            return false;
        }
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let mut rope = previous.rope;
        let mut redo = previous.redo;
        let states = previous.states;
        let current = previous.current;
        let texts = previous.texts;
        let state = &states[current];
        let parent = state.parent;
        proof {
            assert(step_holds(texts@, states@, current as int));
            assert(text_holds(texts@[parent as int]));
            lemma_undo(texts@[parent as int], texts@[current as int], *state);
            assert(text_holds(texts@[current as int]));
            lemma_history_redo(texts@, states@, redo@, current);
        }
        let end = state.start + byte_length(state.inserted.as_str());
        rope.splice(state.start, end, state.removed.as_str());
        redo.set(parent, Some(current));
        *self = Document { rope, states, redo, current: parent, texts };
        true
    }

    pub fn redo(&mut self) -> (result: bool)
        ensures
            match old(self).spec_redo_text() {
                Some(text) => result && final(self).spec_text() == text
                    && final(self).spec_undo_text() == Some(old(self).spec_text()),
                None => !result && *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            assert(redo_holds(self.states@, self.redo@[self.current as int], self.current as int));
        }
        let Some(child) = self.redo[self.current] else {
            return false;
        };
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
            assert(text_holds(previous.texts@[previous.current as int]));
        }
        let mut rope = previous.rope;
        let states = previous.states;
        let redo = previous.redo;
        let texts = previous.texts;
        let state = &states[child];
        proof {
            assert(step_holds(texts@, states@, child as int));
            assert(text_holds(texts@[child as int]));
        }
        let end = state.start + byte_length(state.removed.as_str());
        rope.splice(state.start, end, state.inserted.as_str());
        *self = Document { rope, states, redo, current: child, texts };
        true
    }
}

fn joined(first: &str, second: &str) -> (result: String)
    ensures
        result@ == first@ + second@,
{
    let mut text = first.to_owned();
    text.push_str(second);
    text
}

fn merged_state(first: &State, second: &State) -> (result: Option<State>)
    ensures
        match result {
            Some(merged) => joins(*first, *second, merged),
            None => true,
        },
{
    let first_end = first.start.checked_add(byte_length(first.inserted.as_str()))?;
    if second.removed.is_empty() && second.start == first_end {
        let inserted = joined(first.inserted.as_str(), second.inserted.as_str());
        let removed = first.removed.clone();
        return Some(State { parent: first.parent, start: first.start, removed, inserted });
    }
    if !first.inserted.is_empty() || !second.inserted.is_empty() {
        return None;
    }
    let second_end = second.start.checked_add(byte_length(second.removed.as_str()))?;
    if second_end == first.start {
        let removed = joined(second.removed.as_str(), first.removed.as_str());
        Some(State { parent: first.parent, start: second.start, removed, inserted: String::new() })
    } else if second.start == first.start {
        let removed = joined(first.removed.as_str(), second.removed.as_str());
        Some(State { parent: first.parent, start: first.start, removed, inserted: String::new() })
    } else {
        None
    }
}

}
