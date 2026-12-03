use vstd::prelude::*;

use super::Keymap;
use crate::notation::read;

verus! {

pub const EMACS_KEYS: [(&str, &str); 114] = [
    ("C-f", "forward-char"),
    ("<right>", "forward-char"),
    ("C-b", "backward-char"),
    ("<left>", "backward-char"),
    ("M-f", "forward-word"),
    ("C-<right>", "forward-word"),
    ("M-b", "backward-word"),
    ("M-}", "forward-paragraph"),
    ("C-<down>", "forward-paragraph"),
    ("M-{", "backward-paragraph"),
    ("C-<up>", "backward-paragraph"),
    ("C-<left>", "backward-word"),
    ("C-n", "next-line"),
    ("<down>", "next-line"),
    ("C-p", "previous-line"),
    ("<up>", "previous-line"),
    ("C-a", "move-beginning-of-line"),
    ("<home>", "move-beginning-of-line"),
    ("C-e", "move-end-of-line"),
    ("<end>", "move-end-of-line"),
    ("M-<", "beginning-of-buffer"),
    ("M->", "end-of-buffer"),
    ("C-v", "scroll-up-command"),
    ("<next>", "scroll-up-command"),
    ("M-v", "scroll-down-command"),
    ("<prior>", "scroll-down-command"),
    ("C-l", "recenter-top-bottom"),
    ("C-d", "delete-char"),
    ("<delete>", "delete-char"),
    ("DEL", "delete-backward-char"),
    ("RET", "newline"),
    ("TAB", "indent-for-tab-command"),
    ("C-SPC", "set-mark-command"),
    ("C-x C-x", "exchange-point-and-mark"),
    ("C-w", "kill-region"),
    ("M-w", "kill-ring-save"),
    ("C-x h", "mark-whole-buffer"),
    ("C-k", "kill-line"),
    ("M-d", "kill-word"),
    ("M-z", "zap-to-char"),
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
    ("M-DEL", "backward-kill-word"),
    ("C-y", "yank"),
    ("M-y", "yank-pop"),
    ("C-/", "undo"),
    ("C-_", "undo"),
    ("C-x u", "undo"),
    ("C-?", "undo-redo"),
    ("C-M-_", "undo-redo"),
    ("C-g", "keyboard-quit"),
    ("M-x", "execute-extended-command"),
    ("C-x C-f", "find-file"),
    ("C-x C-s", "save-buffer"),
    ("C-x C-w", "write-file"),
    ("C-x b", "switch-to-buffer"),
    ("C-x k", "kill-buffer"),
    ("C-x C-c", "save-buffers-kill-terminal"),
    ("C-x o", "other-window"),
    ("C-x 0", "delete-window"),
    ("C-x 1", "delete-other-windows"),
    ("C-x 2", "split-window-below"),
    ("C-x 3", "split-window-right"),
    ("C-s", "isearch-forward"),
    ("C-r", "isearch-backward"),
    ("C-x d", "dired"),
    ("C-x C-;", "comment-line"),
    ("M-;", "comment-dwim"),
    ("M-m", "back-to-indentation"),
    ("M-\\", "delete-horizontal-space"),
    ("M-SPC", "just-one-space"),
    ("C-o", "open-line"),
    ("C-t", "transpose-chars"),
    ("M-^", "delete-indentation"),
    ("M-u", "upcase-word"),
    ("M-l", "downcase-word"),
    ("M-c", "capitalize-word"),
    ("M-%", "query-replace"),
    ("C-M-f", "forward-sexp"),
    ("C-M-b", "backward-sexp"),
    ("C-M-<right>", "forward-sexp"),
    ("C-M-<left>", "backward-sexp"),
    ("C-M-SPC", "mark-sexp"),
    ("C-M-@", "mark-sexp"),
    ("C-M-k", "kill-sexp"),
    ("C-M-u", "backward-up-list"),
    ("C-M-<up>", "backward-up-list"),
    ("C-M-d", "down-list"),
    ("C-M-<down>", "down-list"),
    ("M--", "insert-assign"),
    ("C-M", "insert-pipe"),
    ("M-g g", "goto-line"),
    ("M-g M-g", "goto-line"),
    ("C-x p f", "project-find-file"),
];

impl Keymap {
    #[must_use]
    pub fn emacs() -> Keymap {
        let mut keymap = Keymap::new();
        let mut index = 0;
        while index < EMACS_KEYS.len()
            decreases EMACS_KEYS.len() - index,
        {
            let (keys, command) = EMACS_KEYS[index];
            if let Ok(keys) = read(keys) {
                let _ = keymap.bind(keys, command);
            }
            index += 1;
        }
        keymap
    }
}

}
