use super::Minibuffer;

fn commands() -> Minibuffer {
    let names = ["forward-char", "kill-region", "kill-line", "yank"];
    Minibuffer::new(
        "M-x ",
        names.iter().map(|name| (*name).to_owned()).collect(),
    )
}

fn typed(minibuffer: &mut Minibuffer, text: &str) {
    for letter in text.chars() {
        minibuffer.insert(letter);
    }
}

#[test]
fn starts_with_all_candidates() {
    let minibuffer = commands();
    assert_eq!(minibuffer.prompt(), "M-x ");
    assert_eq!(minibuffer.input(), "");
    assert_eq!(minibuffer.matches(), [0, 1, 2, 3]);
    assert_eq!(minibuffer.choice(), Some("forward-char"));
    assert_eq!(minibuffer.candidates().len(), 4);
    assert_eq!(minibuffer.selected(), Some(0));
}

#[test]
fn narrows_the_candidates_while_the_user_types() {
    let mut minibuffer = commands();
    typed(&mut minibuffer, "kill");
    assert_eq!(minibuffer.input(), "kill");
    assert_eq!(minibuffer.matches(), [1, 2]);
    assert_eq!(minibuffer.choice(), Some("kill-region"));
    typed(&mut minibuffer, " ne");
    assert_eq!(minibuffer.matches(), [2]);
    assert_eq!(minibuffer.choice(), Some("kill-line"));
}

#[test]
fn moves_the_selection_inside_the_matches() {
    let mut minibuffer = commands();
    typed(&mut minibuffer, "kill");
    assert!(!minibuffer.select_previous());
    assert!(minibuffer.select_next());
    assert_eq!(minibuffer.choice(), Some("kill-line"));
    assert_eq!(minibuffer.selected(), Some(1));
    assert!(!minibuffer.select_next());
    assert!(minibuffer.select_previous());
    assert_eq!(minibuffer.choice(), Some("kill-region"));
}

#[test]
fn deletes_the_last_character() {
    let mut minibuffer = commands();
    typed(&mut minibuffer, "yé");
    assert_eq!(minibuffer.choice(), None);
    assert!(minibuffer.delete_backward());
    assert_eq!(minibuffer.input(), "y");
    assert_eq!(minibuffer.choice(), Some("yank"));
    assert!(minibuffer.delete_backward());
    assert!(!minibuffer.delete_backward());
    assert_eq!(minibuffer.matches().len(), 4);
}

#[test]
fn has_no_choice_without_matches() {
    let mut minibuffer = commands();
    typed(&mut minibuffer, "zz");
    assert_eq!(minibuffer.matches(), []);
    assert_eq!(minibuffer.selected(), None);
    assert!(!minibuffer.select_next());
    assert!(!minibuffer.select_previous());
    let empty = Minibuffer::new("Find file: ", Vec::new());
    assert_eq!(empty.choice(), None);
}
