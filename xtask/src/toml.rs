#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Text(String),
    List(Vec<String>),
    Bool(bool),
    Integer(i64),
}

impl Item {
    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_list(&self) -> Option<&[String]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub entries: Vec<(String, Item)>,
}

impl Table {
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Item> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, item)| item)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub message: &'static str,
}

impl Error {
    #[must_use]
    pub fn describe(&self) -> String {
        format!("{} on line {}", self.message, self.line)
    }
}

pub fn parse(text: &str) -> Result<Vec<Table>, Error> {
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = vec![Table {
        name: String::new(),
        entries: Vec::new(),
    }];
    let mut index = 0;
    while index < lines.len() {
        let line = index + 1;
        let content = lines[index].trim();
        index += 1;
        let fail = |message| Error { line, message };
        if content.is_empty() {
            continue;
        }
        if let Some(rest) = content.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .filter(|name| is_table_name(name))
                .ok_or(fail("bad table header"))?;
            tables.push(Table {
                name: name.to_owned(),
                entries: Vec::new(),
            });
            continue;
        }
        let (key, value) = content.split_once('=').ok_or(fail("bad key"))?;
        let key = key.trim();
        if !is_key(key) {
            return Err(fail("bad key"));
        }
        let mut value = value.trim().to_owned();
        while list_is_open(&value) && index < lines.len() {
            value.push('\n');
            value.push_str(lines[index]);
            index += 1;
        }
        let item = read_value(&value).map_err(fail)?;
        if let Some(table) = tables.last_mut() {
            table.entries.push((key.to_owned(), item));
        }
    }
    Ok(tables)
}

fn is_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn is_table_name(name: &str) -> bool {
    name.split('.').all(is_key)
}

fn list_is_open(value: &str) -> bool {
    if !value.starts_with('[') {
        return false;
    }
    let mut quote = None;
    let mut escaped = false;
    for c in value.chars() {
        match (quote, c) {
            (Some('"'), '\\') if !escaped => escaped = true,
            (Some(open), c) if c == open && !escaped => quote = None,
            (Some(_), _) => escaped = false,
            (None, '"' | '\'') => quote = Some(c),
            (None, ']') => return false,
            _ => {}
        }
    }
    true
}

fn read_value(value: &str) -> Result<Item, &'static str> {
    let mut reader = Reader {
        chars: value.chars().collect(),
        at: 0,
    };
    let item = match reader.peek() {
        Some('"' | '\'') => Item::Text(reader.string()?),
        Some('[') => Item::List(reader.list()?),
        _ => return plain_value(value),
    };
    reader.skip_space();
    if reader.peek().is_some() {
        return Err("text after the value");
    }
    Ok(item)
}

fn plain_value(value: &str) -> Result<Item, &'static str> {
    match value {
        "true" => Ok(Item::Bool(true)),
        "false" => Ok(Item::Bool(false)),
        _ => value.parse().map(Item::Integer).map_err(|_| "bad value"),
    }
}

struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn string(&mut self) -> Result<String, &'static str> {
        let quote = self.peek();
        self.at += 1;
        let mut out = String::new();
        loop {
            let c = self.peek().ok_or("unclosed string")?;
            self.at += 1;
            match c {
                '\n' => return Err("unclosed string"),
                c if Some(c) == quote => return Ok(out),
                '\\' if quote == Some('"') => out.push(self.escape()?),
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, &'static str> {
        let c = self.peek().ok_or("unclosed string")?;
        self.at += 1;
        match c {
            '"' => Ok('"'),
            '\\' => Ok('\\'),
            'n' => Ok('\n'),
            't' => Ok('\t'),
            'r' => Ok('\r'),
            _ => Err("bad escape"),
        }
    }

    fn list(&mut self) -> Result<Vec<String>, &'static str> {
        self.at += 1;
        let mut items = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                Some(']') => {
                    self.at += 1;
                    return Ok(items);
                }
                Some('"' | '\'') => items.push(self.string()?),
                Some(_) => return Err("a list holds strings only"),
                None => return Err("unclosed list"),
            }
            self.skip_space();
            if self.peek() == Some(',') {
                self.at += 1;
            }
        }
    }
}
