use super::App;

pub(super) const MARK_PARAGRAPH: &str = "mark-paragraph";

impl App {
    pub(super) fn mark_paragraph(&mut self) {
        let buffer = &mut self.current.buffer;
        let point = buffer.point();
        match buffer.mark() {
            Some(mark) if buffer.active() => {
                let _at_mark = buffer.goto(mark);
                buffer.forward_paragraph();
                buffer.set_mark();
                let _back = buffer.goto(point);
            }
            _ => {
                buffer.forward_paragraph();
                buffer.set_mark();
                buffer.backward_paragraph();
            }
        }
    }
}

#[cfg(test)]
mod tests;
