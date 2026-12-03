use vstd::prelude::*;

use crate::key::{Key, same_key};

mod changes;
mod emacs;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn starts_with(keys: Seq<Key>, prefix: Seq<Key>) -> bool {
    prefix.len() <= keys.len() && keys.take(prefix.len() as int) == prefix
}

pub open spec fn prefix_free(sequences: Seq<Seq<Key>>) -> bool {
    forall|first: int, second: int|
        0 <= first < sequences.len() && 0 <= second < sequences.len() && first != second
            ==> !starts_with(#[trigger] sequences[first], #[trigger] sequences[second])
}

pub open spec fn all_filled(sequences: Seq<Seq<Key>>) -> bool {
    forall|index: int| 0 <= index < sequences.len() ==> #[trigger] sequences[index].len() > 0
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Lookup {
    Command(String),
    Prefix,
    Unbound,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindError {
    Empty,
    StartsWithBinding,
    PrefixOfBinding,
}

pub(crate) struct Binding {
    pub(crate) keys: Vec<Key>,
    pub(crate) command: String,
}

pub struct Keymap {
    pub(crate) bindings: Vec<Binding>,
}

pub(crate) open spec fn keys_of(bindings: Seq<Binding>) -> Seq<Seq<Key>> {
    bindings.map_values(|binding: Binding| binding.keys@)
}

pub(crate) open spec fn commands_of(bindings: Seq<Binding>) -> Seq<Seq<char>> {
    bindings.map_values(|binding: Binding| binding.command@)
}

pub(crate) proof fn lemma_views(keymap: Keymap)
    ensures
        keymap.spec_keys() == keys_of(keymap.bindings@),
        keymap.spec_commands() == commands_of(keymap.bindings@),
{
}

pub(crate) fn matches_prefix(keys: &[Key], prefix: &[Key]) -> (result: bool)
    ensures
        result == starts_with(keys@, prefix@),
{
    if prefix.len() > keys.len() {
        return false;
    }
    let mut index = 0;
    while index < prefix.len()
        invariant
            index <= prefix@.len() <= keys@.len(),
            forall|earlier: int| 0 <= earlier < index ==> keys@[earlier] == prefix@[earlier],
        decreases prefix@.len() - index,
    {
        if !same_key(keys[index], prefix[index]) {
            return false;
        }
        index += 1;
    }
    proof {
        assert(keys@.take(prefix@.len() as int) =~= prefix@);
    }
    true
}

impl Default for Keymap {
    fn default() -> Self {
        Keymap::new()
    }
}

impl Keymap {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& prefix_free(keys_of(self.bindings@))
        &&& all_filled(keys_of(self.bindings@))
    }

    pub closed spec fn spec_keys(&self) -> Seq<Seq<Key>> {
        keys_of(self.bindings@)
    }

    pub closed spec fn spec_commands(&self) -> Seq<Seq<char>> {
        commands_of(self.bindings@)
    }

    #[must_use]
    pub fn new() -> (result: Keymap)
        ensures
            result.spec_keys().len() == 0,
    {
        Keymap { bindings: Vec::new() }
    }

    #[must_use]
    pub fn len(&self) -> (result: usize)
        ensures
            result == self.spec_keys().len(),
    {
        self.bindings.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> (result: bool)
        ensures
            result == (self.spec_keys().len() == 0),
    {
        self.bindings.is_empty()
    }

    #[must_use]
    pub fn lookup(&self, keys: &[Key]) -> (result: Lookup)
        ensures
            match result {
                Lookup::Command(command) => exists|index: int|
                    0 <= index < self.spec_keys().len() && #[trigger] self.spec_keys()[index]
                        == keys@ && self.spec_commands()[index] == command@,
                Lookup::Prefix => exists|index: int|
                    0 <= index < self.spec_keys().len() && starts_with(
                        #[trigger] self.spec_keys()[index],
                        keys@,
                    ) && self.spec_keys()[index].len() > keys@.len(),
                Lookup::Unbound => forall|index: int|
                    0 <= index < self.spec_keys().len() ==> !starts_with(
                        #[trigger] self.spec_keys()[index],
                        keys@,
                    ),
            },
    {
        let mut prefix = false;
        let mut index = 0;
        while index < self.bindings.len()
            invariant
                index <= self.bindings@.len(),
                prefix ==> exists|earlier: int|
                    0 <= earlier < index && starts_with(
                        #[trigger] keys_of(self.bindings@)[earlier],
                        keys@,
                    ) && keys_of(self.bindings@)[earlier].len() > keys@.len(),
                !prefix ==> forall|earlier: int|
                    0 <= earlier < index ==> !starts_with(
                        #[trigger] keys_of(self.bindings@)[earlier],
                        keys@,
                    ),
            decreases self.bindings@.len() - index,
        {
            let binding = &self.bindings[index];
            if matches_prefix(binding.keys.as_slice(), keys) {
                proof {
                    assert(keys_of(self.bindings@)[index as int] == binding.keys@);
                    assert(binding.keys@.take(keys@.len() as int) == keys@);
                }
                if binding.keys.len() == keys.len() {
                    let command = binding.command.as_str().to_owned();
                    proof {
                        assert(binding.keys@.take(keys@.len() as int) =~= binding.keys@);
                        assert(self.spec_keys()[index as int] == keys@);
                        assert(self.spec_commands()[index as int] == command@);
                    }
                    return Lookup::Command(command);
                }
                prefix = true;
            }
            index += 1;
        }
        if prefix {
            Lookup::Prefix
        } else {
            Lookup::Unbound
        }
    }
}

}
