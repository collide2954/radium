use super::{BindError, Keymap, Lookup};
use crate::notation::read;

fn bound(pairs: &[(&str, &str)]) -> Keymap {
    let mut keymap = Keymap::new();
    for (keys, command) in pairs {
        assert_eq!(keymap.bind(read(keys).unwrap(), command), Ok(()));
    }
    keymap
}

fn find(keymap: &Keymap, keys: &str) -> Lookup {
    keymap.lookup(&read(keys).unwrap())
}

#[test]
fn finds_commands_and_prefixes() {
    let keymap = bound(&[("C-f", "forward-char"), ("C-x C-f", "find-file")]);
    assert_eq!(
        find(&keymap, "C-f"),
        Lookup::Command("forward-char".to_owned())
    );
    assert_eq!(find(&keymap, "C-x"), Lookup::Prefix);
    assert_eq!(
        find(&keymap, "C-x C-f"),
        Lookup::Command("find-file".to_owned())
    );
    assert_eq!(find(&keymap, "C-x C-g"), Lookup::Unbound);
    assert_eq!(find(&keymap, "C-g"), Lookup::Unbound);
    assert_eq!(keymap.len(), 2);
}

#[test]
fn replaces_a_binding_of_the_same_keys() {
    let mut keymap = bound(&[("C-f", "forward-char")]);
    assert_eq!(keymap.bind(read("C-f").unwrap(), "forward-word"), Ok(()));
    assert_eq!(
        find(&keymap, "C-f"),
        Lookup::Command("forward-word".to_owned())
    );
    assert_eq!(keymap.len(), 1);
}

#[test]
fn rejects_conflicting_bindings() {
    let mut keymap = bound(&[("C-x C-f", "find-file"), ("C-k", "kill-line")]);
    assert_eq!(keymap.bind(Vec::new(), "nothing"), Err(BindError::Empty));
    assert_eq!(
        keymap.bind(read("C-x").unwrap(), "x"),
        Err(BindError::PrefixOfBinding)
    );
    assert_eq!(
        keymap.bind(read("C-k a").unwrap(), "k"),
        Err(BindError::StartsWithBinding)
    );
    assert_eq!(keymap.len(), 2);
}

#[test]
fn removes_bindings() {
    let mut keymap = bound(&[("C-a", "a"), ("C-b", "b"), ("C-c", "c")]);
    assert!(keymap.unbind(&read("C-b").unwrap()));
    assert!(!keymap.unbind(&read("C-b").unwrap()));
    assert_eq!(find(&keymap, "C-b"), Lookup::Unbound);
    assert_eq!(find(&keymap, "C-c"), Lookup::Command("c".to_owned()));
    assert_eq!(keymap.len(), 2);
    assert!(!keymap.is_empty());
}

#[test]
fn has_the_emacs_keys_by_default() {
    let keymap = Keymap::emacs();
    for (keys, command) in [
        ("C-f", "forward-char"),
        ("<right>", "forward-char"),
        ("C-x C-x", "exchange-point-and-mark"),
        ("C-SPC", "set-mark-command"),
        ("M-y", "yank-pop"),
        ("C-/", "undo"),
        ("C-v", "scroll-up-command"),
        ("<next>", "scroll-up-command"),
        ("M-v", "scroll-down-command"),
        ("<prior>", "scroll-down-command"),
        ("C-l", "recenter-top-bottom"),
        ("C-x C-w", "write-file"),
        ("M-g g", "goto-line"),
        ("M-g M-g", "goto-line"),
        ("C-x p f", "project-find-file"),
        ("M-w", "kill-ring-save"),
        ("C-x h", "mark-whole-buffer"),
        ("M-f", "forward-word"),
        ("C-<left>", "backward-word"),
        ("M-DEL", "backward-kill-word"),
        ("C-M-f", "forward-sexp"),
        ("C-M-b", "backward-sexp"),
        ("C-M-<right>", "forward-sexp"),
        ("C-M-<left>", "backward-sexp"),
        ("M-;", "comment-dwim"),
        ("M-m", "back-to-indentation"),
        ("M-\\", "delete-horizontal-space"),
        ("M-SPC", "just-one-space"),
        ("C-o", "open-line"),
        ("C-M-SPC", "mark-sexp"),
        ("C-M-@", "mark-sexp"),
        ("C-M-k", "kill-sexp"),
        ("C-M-u", "backward-up-list"),
        ("C-M-<up>", "backward-up-list"),
        ("C-M-d", "down-list"),
        ("C-M-<down>", "down-list"),
        ("M--", "insert-assign"),
        ("C-M", "insert-pipe"),
        ("M-^", "delete-indentation"),
        ("M-u", "upcase-word"),
        ("M-l", "downcase-word"),
        ("M-c", "capitalize-word"),
        ("C-t", "transpose-chars"),
        ("M-}", "forward-paragraph"),
        ("C-<down>", "forward-paragraph"),
        ("M-{", "backward-paragraph"),
        ("C-<up>", "backward-paragraph"),
        ("M-z", "zap-to-char"),
    ] {
        assert_eq!(
            find(&keymap, keys),
            Lookup::Command(command.to_owned()),
            "{keys}"
        );
    }
    assert_eq!(find(&keymap, "C-x"), Lookup::Prefix);
}

#[test]
fn has_the_emacs_help_and_count_keys() {
    let keymap = Keymap::emacs();
    for (keys, command) in [
        ("C-h c", "describe-key-briefly"),
        ("C-h k", "describe-key-briefly"),
        ("M-=", "count-words-region"),
        ("C-x =", "what-cursor-position"),
        ("C-M-a", "beginning-of-defun"),
        ("C-M-<home>", "beginning-of-defun"),
        ("C-M-e", "end-of-defun"),
        ("C-M-<end>", "end-of-defun"),
        ("C-M-h", "mark-defun"),
        ("C-S-DEL", "kill-whole-line"),
        ("C-x C-o", "delete-blank-lines"),
        ("C-x C-t", "transpose-lines"),
        ("M-g c", "goto-char"),
        ("M-t", "transpose-words"),
        ("C-M-\\", "indent-region"),
        ("C-q", "quoted-insert"),
        ("M-q", "fill-paragraph"),
        ("C-x x g", "revert-buffer-quick"),
        ("C-x i", "insert-file"),
        ("C-x C-q", "read-only-mode"),
        ("M-@", "mark-word"),
        ("M-h", "mark-paragraph"),
        ("C-x C-u", "upcase-region"),
        ("C-x C-l", "downcase-region"),
    ] {
        assert_eq!(
            find(&keymap, keys),
            Lookup::Command(command.to_owned()),
            "{keys}"
        );
    }
    assert_eq!(find(&keymap, "C-h"), Lookup::Prefix);
}

#[test]
fn accepts_every_default_binding() {
    assert_eq!(Keymap::emacs().len(), super::emacs::EMACS_KEYS.len());
}

#[test]
fn starts_empty_by_default() {
    assert!(Keymap::default().is_empty());
}
