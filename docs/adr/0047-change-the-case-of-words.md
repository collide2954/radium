# 0047 Change the case of words

## Context

Emacs changes the case of the word after the point with three keys. R code uses case in names,
for example `NA_integer_`, `TRUE` and `read.csv`.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `M-l` runs `downcase-word`, `M-u` runs `upcase-word` and `M-c` runs `capitalize-word`; each moves past the word | <https://github.com/emacs-mirror/emacs/blob/master/doc/emacs/text.texi> |
| Range | the change goes from the point to the end of the word; the part of the word before the point does not change | <https://github.com/emacs-mirror/emacs/blob/master/src/casefiddle.c> |
| Capitalize | the first character of each word in upper case and the rest in lower case | <https://github.com/emacs-mirror/emacs/blob/master/src/casefiddle.c> |
| Rust | `str::to_uppercase` and `str::to_lowercase` use the Unicode case mapping, and a mapping can change the length in bytes | <https://doc.rust-lang.org/std/primitive.str.html#method.to_uppercase> |

## Decision

- `M-u`, `M-l` and `M-c` change the case from the point to the end of the next word. The word
  rule of ADR 0039 finds the end. The point goes to the end of the changed text.
- `M-c` puts each character after a character that is not a word character in upper case, and
  the other characters in lower case. The point counts as the start of a word.
- Each command is one change, so one undo removes it.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- The commands use the Unicode mapping of Rust, so `ß` becomes `SS`.
- There is no prefix argument and no region form (`upcase-dwim`) yet.
- The code is in `radium-ui`, because `vstd` has no specification for the case mapping. Verus
  does not check it. The tests check it.
