use vstd::prelude::*;

#[cfg(verus_only)]
use super::{all_filled, commands_of, keys_of, lemma_views, prefix_free, starts_with};

use super::{BindError, Binding, Keymap, matches_prefix};
use crate::key::Key;

verus! {

proof fn lemma_push_keeps(sequences: Seq<Seq<Key>>, keys: Seq<Key>)
    requires
        prefix_free(sequences),
        all_filled(sequences),
        keys.len() > 0,
        forall|index: int|
            0 <= index < sequences.len() ==> !starts_with(keys, #[trigger] sequences[index])
                && !starts_with(sequences[index], keys),
    ensures
        prefix_free(sequences.push(keys)),
        all_filled(sequences.push(keys)),
{
    let grown = sequences.push(keys);
    assert forall|first: int, second: int|
        0 <= first < grown.len() && 0 <= second < grown.len() && first != second implies !starts_with(
        #[trigger] grown[first],
        #[trigger] grown[second],
    ) by {
        if first < sequences.len() && second < sequences.len() {
            assert(grown[first] == sequences[first]);
            assert(grown[second] == sequences[second]);
        }
    }
    assert forall|index: int| 0 <= index < grown.len() implies #[trigger] grown[index].len() > 0 by {
        if index < sequences.len() {
            assert(grown[index] == sequences[index]);
        }
    }
}

proof fn lemma_remove_keeps(sequences: Seq<Seq<Key>>, removed: int)
    requires
        prefix_free(sequences),
        all_filled(sequences),
        0 <= removed < sequences.len(),
    ensures
        prefix_free(sequences.remove(removed)),
        all_filled(sequences.remove(removed)),
{
    let rest = sequences.remove(removed);
    assert forall|first: int, second: int|
        0 <= first < rest.len() && 0 <= second < rest.len() && first != second implies !starts_with(
        #[trigger] rest[first],
        #[trigger] rest[second],
    ) by {
        let one = if first < removed {
            first
        } else {
            first + 1
        };
        let two = if second < removed {
            second
        } else {
            second + 1
        };
        assert(rest[first] == sequences[one]);
        assert(rest[second] == sequences[two]);
    }
    assert forall|index: int| 0 <= index < rest.len() implies #[trigger] rest[index].len() > 0 by {
        let original = if index < removed {
            index
        } else {
            index + 1
        };
        assert(rest[index] == sequences[original]);
    }
}

impl Keymap {
    fn take(&mut self) -> (result: Keymap)
        ensures
            result == *old(self),
    {
        let mut previous = Keymap::new();
        core::mem::swap(self, &mut previous);
        previous
    }

    fn place_of(&self, keys: &[Key]) -> (result: Result<Option<usize>, BindError>)
        requires
            keys@.len() > 0,
        ensures
            match result {
                Ok(Some(found)) => found < self.spec_keys().len() && self.spec_keys()[found as int]
                    == keys@,
                Ok(None) => forall|index: int|
                    0 <= index < self.spec_keys().len() ==> !starts_with(
                        keys@,
                        #[trigger] self.spec_keys()[index],
                    ) && !starts_with(self.spec_keys()[index], keys@),
                Err(BindError::StartsWithBinding) => exists|index: int|
                    0 <= index < self.spec_keys().len() && starts_with(
                        keys@,
                        #[trigger] self.spec_keys()[index],
                    ),
                Err(BindError::PrefixOfBinding) => exists|index: int|
                    0 <= index < self.spec_keys().len() && starts_with(
                        #[trigger] self.spec_keys()[index],
                        keys@,
                    ),
                Err(BindError::Empty) => false,
            },
    {
        proof {
            lemma_views(*self);
        }
        let mut same: Option<usize> = None;
        let mut index = 0;
        while index < self.bindings.len()
            invariant
                self.spec_keys() == keys_of(self.bindings@),
                index <= self.bindings@.len(),
                match same {
                    Some(found) => found < self.bindings@.len() && keys_of(self.bindings@)[found as int] == keys@,
                    None => forall|earlier: int|
                        0 <= earlier < index ==> !starts_with(
                            keys@,
                            #[trigger] keys_of(self.bindings@)[earlier],
                        ) && !starts_with(keys_of(self.bindings@)[earlier], keys@),
                },
            decreases self.bindings@.len() - index,
        {
            let existing = self.bindings[index].keys.as_slice();
            proof {
                assert(keys_of(self.bindings@)[index as int] == existing@);
                assert(self.spec_keys()[index as int] == existing@);
            }
            if matches_prefix(keys, existing) {
                if existing.len() != keys.len() {
                    return Err(BindError::StartsWithBinding);
                }
                proof {
                    assert(keys@.take(existing@.len() as int) =~= keys@);
                }
                same = Some(index);
            } else if matches_prefix(existing, keys) {
                return Err(BindError::PrefixOfBinding);
            }
            index += 1;
        }
        Ok(same)
    }

    pub fn bind(&mut self, keys: Vec<Key>, command: &str) -> (result: Result<(), BindError>)
        ensures
            match result {
                Ok(()) => exists|index: int|
                    0 <= index < final(self).spec_keys().len()
                        && #[trigger] final(self).spec_keys()[index] == keys@
                        && final(self).spec_commands()[index] == command@,
                Err(error) => *final(self) == *old(self) && match error {
                    BindError::Empty => keys@.len() == 0,
                    BindError::StartsWithBinding => exists|index: int|
                        0 <= index < old(self).spec_keys().len() && starts_with(
                            keys@,
                            #[trigger] old(self).spec_keys()[index],
                        ),
                    BindError::PrefixOfBinding => exists|index: int|
                        0 <= index < old(self).spec_keys().len() && starts_with(
                            #[trigger] old(self).spec_keys()[index],
                            keys@,
                        ),
                },
            },
    {
        if keys.is_empty() {
            return Err(BindError::Empty);
        }
        proof {
            use_type_invariant(&*self);
            lemma_views(*self);
        }
        let same = self.place_of(keys.as_slice())?;
        let previous = self.take();
        let mut bindings = previous.bindings;
        let binding = Binding { keys, command: command.to_owned() };
        let ghost found_at = match same {
            Some(found) => found as int,
            None => bindings@.len() as int,
        };
        if let Some(found) = same {
            proof {
                assert(keys_of(bindings@.update(found as int, binding)) =~= keys_of(bindings@));
            }
            bindings.set(found, binding);
        } else {
            proof {
                lemma_push_keeps(keys_of(bindings@), binding.keys@);
                assert(keys_of(bindings@.push(binding)) =~= keys_of(bindings@).push(binding.keys@));
            }
            bindings.push(binding);
        }
        *self = Keymap { bindings };
        proof {
            lemma_views(*self);
            assert(commands_of(self.bindings@)[found_at] == command@);
            assert(keys_of(self.bindings@)[found_at] == keys@);
        }
        Ok(())
    }

    pub fn unbind(&mut self, keys: &[Key]) -> (result: bool)
        ensures
            result ==> exists|index: int|
                0 <= index < old(self).spec_keys().len() && #[trigger] old(self).spec_keys()[index]
                    == keys@,
            result ==> final(self).spec_keys().len() + 1 == old(self).spec_keys().len(),
            !result ==> *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            lemma_views(*self);
        }
        let mut index = 0;
        while index < self.bindings.len()
            invariant
                *self == *old(self),
                self.spec_keys() == keys_of(self.bindings@),
                prefix_free(keys_of(self.bindings@)),
                all_filled(keys_of(self.bindings@)),
                index <= self.bindings@.len(),
            decreases self.bindings@.len() - index,
        {
            let existing = self.bindings[index].keys.as_slice();
            if existing.len() == keys.len() && matches_prefix(existing, keys) {
                proof {
                    assert(existing@.take(keys@.len() as int) =~= existing@);
                    assert(keys_of(self.bindings@)[index as int] == keys@);
                    assert(old(self).spec_keys()[index as int] == keys@);
                }
                let previous = self.take();
                let mut bindings = previous.bindings;
                proof {
                    lemma_remove_keeps(keys_of(bindings@), index as int);
                    assert(keys_of(bindings@.remove(index as int)) =~= keys_of(bindings@).remove(
                        index as int,
                    ));
                }
                bindings.remove(index);
                *self = Keymap { bindings };
                proof {
                    lemma_views(*self);
                }
                return true;
            }
            index += 1;
        }
        false
    }
}

}
