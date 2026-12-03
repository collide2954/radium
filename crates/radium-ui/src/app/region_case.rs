use super::App;
use super::case::capitalized;
use crate::strings::{Text, english};

pub(super) const UPCASE_REGION: &str = "upcase-region";
pub(super) const DOWNCASE_REGION: &str = "downcase-region";
pub(super) const CAPITALIZE_REGION: &str = "capitalize-region";

impl App {
    pub(super) fn change_region_case(&mut self, name: &str) {
        if self.current.read_only {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        let Some(mark) = self.current.buffer.mark() else {
            english(Text::NoMark).clone_into(&mut self.echo);
            return;
        };
        let (start, end) = (point.min(mark), point.max(mark));
        let text = self.text();
        let region = text.get(start..end).unwrap_or("");
        let changed = match name {
            UPCASE_REGION => region.to_uppercase(),
            DOWNCASE_REGION => region.to_lowercase(),
            _ => capitalized(region),
        };
        if changed != region && self.current.buffer.change(start, end, &changed) {
            let _moved = self.current.buffer.goto(point);
        }
    }
}

#[cfg(test)]
mod tests;
