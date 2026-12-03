use radium_face::{Face, Run};

#[cfg(test)]
mod tests;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Piece {
    pub text: String,
    pub face: Face,
    pub point: bool,
    pub shade: Shade,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shade {
    Plain,
    Region,
    Lazy,
    Found,
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Shades {
    pub found: Option<(usize, usize)>,
    pub lazy: Vec<(usize, usize)>,
    pub region: Option<(usize, usize)>,
}

fn contains(span: Option<(usize, usize)>, offset: usize) -> bool {
    span.is_some_and(|(start, end)| start <= offset && offset < end)
}

impl Shades {
    fn at(&self, offset: usize) -> Shade {
        if contains(self.found, offset) {
            Shade::Found
        } else if self.lazy.iter().any(|span| contains(Some(*span), offset)) {
            Shade::Lazy
        } else if contains(self.region, offset) {
            Shade::Region
        } else {
            Shade::Plain
        }
    }
}

struct Cursor<'a> {
    runs: &'a [Run],
    index: usize,
    end: usize,
}

impl Cursor<'_> {
    fn face_at(&mut self, offset: usize) -> Face {
        while let Some(run) = self.runs.get(self.index) {
            if offset < self.end.saturating_add(run.length) {
                return run.face;
            }
            self.end = self.end.saturating_add(run.length);
            self.index += 1;
        }
        Face::Default
    }
}

fn push(line: &mut Vec<Piece>, letter: char, face: Face, point: bool, shade: Shade) {
    if let Some(last) = line.last_mut()
        && !point
        && !last.point
        && last.face == face
        && last.shade == shade
    {
        last.text.push(letter);
        return;
    }
    line.push(Piece {
        text: letter.to_string(),
        face,
        point,
        shade,
    });
}

#[must_use]
pub fn layout(text: &str, runs: &[Run], point: usize, shades: &Shades) -> Vec<Vec<Piece>> {
    let mut lines: Vec<Vec<Piece>> = Vec::new();
    let mut line: Vec<Piece> = Vec::new();
    let mut cursor = Cursor {
        runs,
        index: 0,
        end: 0,
    };
    for (offset, letter) in text.char_indices() {
        if letter == '\n' {
            if offset == point {
                push(&mut line, ' ', Face::Default, true, Shade::Plain);
            }
            lines.push(std::mem::take(&mut line));
        } else {
            let face = cursor.face_at(offset);
            push(&mut line, letter, face, offset == point, shades.at(offset));
        }
    }
    if point == text.len() {
        push(&mut line, ' ', Face::Default, true, Shade::Plain);
    }
    lines.push(line);
    lines
}
