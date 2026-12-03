use vstd::prelude::*;

#[cfg(verus_only)]
use radium_completion::filter::lemma_matching_bound;

use radium_completion::filter::filter;
use radium_completion::pattern::Pattern;

#[cfg(test)]
mod tests;

verus! {

pub struct Minibuffer {
    prompt: String,
    input: String,
    candidates: Vec<String>,
    matches: Vec<usize>,
    selected: usize,
}

impl Minibuffer {
    pub closed spec fn well(&self) -> bool {
        &&& forall|index: int| 0 <= index < self.matches@.len() ==> #[trigger] self.matches@[index] < self.candidates@.len()
        &&& self.matches@.len() == 0 ==> self.selected == 0
        &&& self.matches@.len() > 0 ==> self.selected < self.matches@.len()
    }

    fn found(input: &str, candidates: &[String]) -> (result: Vec<usize>)
        ensures
            forall|index: int| 0 <= index < result@.len() ==> #[trigger] result@[index] < candidates@.len(),
    {
        let mut names: Vec<&str> = Vec::new();
        let mut index = 0;
        while index < candidates.len()
            invariant
                index <= candidates@.len(),
                names@.len() == index,
            decreases candidates@.len() - index,
        {
            names.push(candidates[index].as_str());
            index += 1;
        }
        let pattern = Pattern::new(input);
        let found = filter(&pattern, names.as_slice());
        proof {
            lemma_matching_bound(pattern, names@, names@.len() as int);
        }
        found
    }

    #[must_use]
    pub fn new(prompt: &str, candidates: Vec<String>) -> (result: Minibuffer)
        ensures
            result.well(),
    {
        let empty = String::new();
        let matches = Self::found(empty.as_str(), candidates.as_slice());
        Minibuffer { prompt: prompt.to_owned(), input: empty, candidates, matches, selected: 0 }
    }

    fn refilter(&mut self)
        ensures
            final(self).well(),
            final(self).input == old(self).input,
    {
        let found = Self::found(self.input.as_str(), self.candidates.as_slice());
        self.selected = 0;
        self.matches = found;
    }

    #[must_use]
    pub fn prompt(&self) -> &str {
        self.prompt.as_str()
    }

    #[must_use]
    pub fn input(&self) -> &str {
        self.input.as_str()
    }

    #[must_use]
    pub fn candidates(&self) -> &[String] {
        self.candidates.as_slice()
    }

    #[must_use]
    pub fn matches(&self) -> &[usize] {
        self.matches.as_slice()
    }

    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        if self.matches.is_empty() {
            None
        } else {
            Some(self.selected)
        }
    }

    #[must_use]
    pub fn choice(&self) -> Option<&str>
        requires
            self.well(),
    {
        if self.matches.is_empty() {
            None
        } else {
            Some(self.candidates[self.matches[self.selected]].as_str())
        }
    }

    pub fn insert(&mut self, letter: char)
        requires
            old(self).well(),
        ensures
            final(self).well(),
    {
        self.input.push(letter);
        self.refilter();
    }

    pub fn delete_backward(&mut self) -> bool
        requires
            old(self).well(),
        ensures
            final(self).well(),
    {
        if self.input.pop().is_none() {
            return false;
        }
        self.refilter();
        true
    }

    pub fn select_next(&mut self) -> bool
        requires
            old(self).well(),
        ensures
            final(self).well(),
    {
        if self.selected + 1 < self.matches.len() {
            self.selected += 1;
            true
        } else {
            false
        }
    }

    pub fn select_previous(&mut self) -> bool
        requires
            old(self).well(),
        ensures
            final(self).well(),
    {
        if self.selected > 0 {
            self.selected -= 1;
            true
        } else {
            false
        }
    }
}

}
