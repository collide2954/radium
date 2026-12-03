use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

pub const CONTEXT_LINES: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Window {
    top: usize,
    rows: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Middle,
    Top,
    Bottom,
}

impl Place {
    #[must_use]
    pub fn next(self) -> Place {
        match self {
            Place::Middle => Place::Top,
            Place::Top => Place::Bottom,
            Place::Bottom => Place::Middle,
        }
    }
}

pub open spec fn holds(top: int, rows: int, line: int) -> bool {
    top <= line < top + rows
}

fn centered(line: usize, rows: usize) -> (result: usize)
    requires
        rows >= 1,
    ensures
        holds(result as int, rows as int, line as int),
{
    line.saturating_sub(rows / 2)
}

fn at_least_one(rows: usize) -> (result: usize)
    ensures
        result >= 1,
        rows >= 1 ==> result == rows,
{
    if rows == 0 {
        1
    } else {
        rows
    }
}

impl Window {
    pub closed spec fn spec_top(&self) -> int {
        self.top as int
    }

    pub closed spec fn spec_rows(&self) -> int {
        self.rows as int
    }

    pub closed spec fn well(&self) -> bool {
        self.rows >= 1
    }

    pub open spec fn shows(&self, line: int) -> bool {
        holds(self.spec_top(), self.spec_rows(), line)
    }

    #[must_use]
    pub fn new(rows: usize) -> (result: Window)
        ensures
            result.well(),
            result.spec_top() == 0,
    {
        Window { top: 0, rows: at_least_one(rows) }
    }

    #[must_use]
    pub fn top(&self) -> (result: usize)
        ensures
            result == self.spec_top(),
    {
        self.top
    }

    #[must_use]
    pub fn rows(&self) -> (result: usize)
        requires
            self.well(),
        ensures
            result == self.spec_rows(),
            result >= 1,
    {
        self.rows
    }

    fn step(&self) -> (result: usize)
        requires
            self.well(),
        ensures
            1 <= result <= self.spec_rows(),
    {
        if self.rows > CONTEXT_LINES {
            self.rows - CONTEXT_LINES
        } else {
            1
        }
    }

    pub fn resize(&mut self, rows: usize)
        ensures
            final(self).well(),
            final(self).spec_top() == old(self).spec_top(),
    {
        self.rows = at_least_one(rows);
    }

    pub fn follow(&mut self, line: usize)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).shows(line as int),
            final(self).spec_rows() == old(self).spec_rows(),
            old(self).shows(line as int) ==> *final(self) == *old(self),
    {
        if line < self.top || line - self.top >= self.rows {
            self.top = centered(line, self.rows);
        }
    }

    pub fn place(&mut self, line: usize, place: Place)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).shows(line as int),
            final(self).spec_rows() == old(self).spec_rows(),
    {
        self.top = match place {
            Place::Middle => centered(line, self.rows),
            Place::Top => line,
            Place::Bottom => line.saturating_sub(self.rows - 1),
        };
    }

    pub fn scroll_forward(&mut self, count: usize) -> (moved: bool)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).spec_rows() == old(self).spec_rows(),
            moved ==> final(self).spec_top() > old(self).spec_top(),
            moved ==> final(self).spec_top() < count,
            !moved ==> *final(self) == *old(self),
    {
        if self.top >= count || count - self.top <= self.rows {
            return false;
        }
        self.top += self.step();
        true
    }

    pub fn scroll_backward(&mut self) -> (moved: bool)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).spec_rows() == old(self).spec_rows(),
            moved ==> final(self).spec_top() < old(self).spec_top(),
            !moved ==> *final(self) == *old(self),
    {
        if self.top == 0 {
            return false;
        }
        self.top = self.top.saturating_sub(self.step());
        true
    }

    pub fn scroll_lines_forward(&mut self, amount: usize, count: usize)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).spec_rows() == old(self).spec_rows(),
            final(self).spec_top() <= old(self).spec_top() + amount,
    {
        let last = count.saturating_sub(self.rows);
        if self.top < last {
            let room = last - self.top;
            self.top += if amount < room {
                amount
            } else {
                room
            };
        }
    }

    pub fn scroll_lines_backward(&mut self, amount: usize)
        requires
            old(self).well(),
        ensures
            final(self).well(),
            final(self).spec_rows() == old(self).spec_rows(),
            final(self).spec_top() <= old(self).spec_top(),
    {
        self.top = self.top.saturating_sub(amount);
    }

    #[must_use]
    pub fn nearest(&self, line: usize) -> (result: usize)
        requires
            self.well(),
        ensures
            self.shows(result as int),
            self.shows(line as int) ==> result == line,
    {
        if line < self.top {
            self.top
        } else if line - self.top >= self.rows {
            self.top + (self.rows - 1)
        } else {
            line
        }
    }
}

}
