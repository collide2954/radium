# Glossary

Use these names in code, tests, documents and commit messages. Use one name for one concept.
Add a name here before you use a new concept.

## Text

| Name | Meaning |
| --- | --- |
| text | The UTF-8 contents of a buffer. |
| rope | The tree of text chunks that keeps the text of a buffer. |
| chunk | A leaf of the rope. It holds a short run of UTF-8 text. |
| offset | A position in the text, in bytes from the start. |
| line | A run of text that ends with a line feed or with the end of the text. |
| column | A position in a line, in characters from the start of the line. |
| UTF-16 position | A position in UTF-16 code units, for tools that count in UTF-16. |
| span | A range of offsets. It contains its start offset but not its end offset. |
| edit | One change to the text: a span to remove and a text to insert. |
| history | All edits of a buffer, kept as a tree. |
| state | One version of the text in the history. Each state after the first comes from an edit of its parent state. |
| document | The text of a buffer together with its history. |
| undo | An edit that reverses an earlier edit. An undo is also an edit in the history. |
| history view | The view that shows the history tree and moves to any earlier state. |

## Editor

| Name | Meaning |
| --- | --- |
| buffer | A text or a view with a name. A buffer can show a file. |
| file buffer | A buffer that shows a file. |
| special buffer | A buffer that radium makes, for example the console or the directory buffer. |
| window | An area of the frame that shows one buffer. |
| top line | The first line of the buffer that a window shows. |
| frame | A top-level window of the operating system. |
| title bar | The bar at the top of the frame with the title and the window controls. |
| control | A button of the title bar that minimizes, maximizes or closes the frame. |
| point | The position of the cursor in a buffer. |
| mark | A saved position in a buffer. |
| region | The text between the point and the mark. |
| paragraph | A block of lines between lines that have only spaces and tabs. |
| word | A run of ASCII letters, ASCII digits and characters that are not ASCII. `M-f` moves over a word. |
| active mark | A mark that shows the region. `C-SPC` makes the mark active. An edit or `C-g` makes it inactive. |
| goal column | The column that line motion tries to keep across lines of different length. |
| kill | Text that a command removes and keeps for a later yank. |
| kill ring | The list of the most recent kills. |
| yank | Insert the most recent kill, or an earlier kill from the kill ring. |
| command | A named action. Each key binding, menu item and `M-x` entry runs a command. |
| key sequence | One or more keys that the user types in order, for example `C-x C-f`. |
| key binding | A key sequence that runs a command. |
| keymap | A table of key bindings. |
| prefix key | A key that starts a longer key sequence, for example `C-x`. |
| key notation | The Emacs text form of a key sequence, for example `C-M-<left>`. |
| keyboard macro | A recorded sequence of keys that radium can play again. |
| dispatcher | The part that collects keys until they name a command and then runs the command. |
| self-insert | The command that inserts the typed character. It runs for a plain key with no binding. |
| minibuffer | The one-line area at the bottom of the frame for prompts and completion. |
| candidate | One possible answer in a completion list. |
| prompt | The text before the input in the minibuffer, for example `M-x `. |
| selection | The candidate that `RET` accepts. |
| incremental search | A search that moves to a match after each typed character. `C-s` starts it. |
| search string | The text that an incremental search looks for. |
| match | A place in the text where the search string occurs. |
| assignment | The R operator `<-` with a space on each side, as `M--` inserts it. |
| comment column | The column where `M-;` puts a comment after code. It is 32, as `comment-column` in Emacs. |
| replacement | The text that `query-replace` puts in the place of each match. |
| lazy highlight | The shade of the other matches of an incremental search in the window. |
| step | One state of an incremental search. `DEL` goes back to the step before. |
| visit | A buffer together with the file that it shows and the text of the last save. |
| file system | The trait that reads, writes and lists files. Tests use files in memory. |
| pattern | The input of the user in the minibuffer, split at spaces into components. |
| component | One space-separated part of a pattern. A candidate must contain each component. |
| smart case | A component with an upper-case letter matches case-sensitively, other components do not. |
| annotation | Short extra text after a candidate, for example a file size. |
| preview | The effect of a candidate, shown before the user accepts it. |
| completion popup | The list of candidates next to the point in a buffer. |
| mode line | The status line at the bottom of each window. |
| indentation | The blanks at the start of a line. `TAB` sets it in R buffers. |
| electric indentation | Indentation that radium does after `RET` and `}` without a `TAB`. |
| major mode | The kind of a buffer, for example R, TOML, Markdown or Text. It sets the highlighting. |
| echo area | The line at the bottom of the frame that shows messages and the keys of an unfinished key sequence. It is the minibuffer when no prompt is active. |
| project | A folder with a workspace manifest or a `.git` folder, and all files below it. |
| directory buffer | A special buffer that lists a folder and changes its files. `C-x d` opens it. |
| read-only buffer | A buffer whose text the commands cannot change, for example a directory buffer. |
| layout | An arrangement of windows. `r-layout` makes the R layout. |
| setting | A value that the user can change in the settings file. |
| string table | The list of all interface texts, with one key for each text. |
| design token | A named value of the look, for example a color or a spacing. |
| accent | The one color that shows focus, selection, point and active controls. |

## R language

| Name | Meaning |
| --- | --- |
| token | The smallest unit of R text, for example a name, a number or an operator. |
| lexer | The code that divides R text into tokens. |
| face | The kind of look of a piece of text, for example keyword or string. The theme gives each face a color. |
| run | A piece of text with one face. The highlighter makes one run for each token. |
| block | A run of whole lines of a Markdown document with one role: prose, a fence line, code or a cell. |
| balanced expression | An R name, number or string, or a group from `(`, `{`, `[` or `[[` to its close. Emacs calls it a sexp. |
| fill | To join the words of a paragraph and break the lines at the fill column, which is 70. |
| top-level expression | An R expression that is not in a group or in another expression, for example a function definition or a call at the start of a line. Emacs calls it a defun. |
| R code span | The bytes of R code around an offset: the whole buffer in R mode, or the R cell or R code block in Markdown. |
| fence | A line of three or more backticks or tildes that opens or closes a fenced block. |
| code cell | A fenced block that can run, for example a block that starts with ```` ```{r} ````. Also "cell". knitr calls it a chunk. |
| syntax tree | The lossless tree of an R file. It keeps each byte of the text. |
| node | One element of the syntax tree. |
| entry | One item of the flat syntax tree: the start of a node, a token or the end of a node. |
| nesting limit | The deepest nesting that the parser reads. Deeper text goes into error nodes. |
| trivia | Spaces, line feeds and comments of the R text. |
| error node | A node that contains text that the parser cannot read. |
| reparse | The update of the syntax tree after an edit. |
| query | The crate that gives facts about R code to the editor. |
| session | The object in the query crate that keeps a cache and checks each new version of a file. |
| analysis | The facts about one version of a file. |
| diagnostic | An error or a warning at a span. |
| outline | The list of the definitions in a file. |
| definition | The place where a name gets its value. |
| reference | A place where a name is used. |
| live fact | A fact that comes from the running R session, for example the columns of a data frame. |
| formatter | The code that writes R text in the standard layout. |
| lint | A rule that finds a problem in R code. |
| Rd | The format of R help files. |

## Runtime

| Name | Meaning |
| --- | --- |
| kernel | The `radium-kernel` process. It loads R and runs R code for the IDE. |
| libR | The shared library of R: `R.dll`, `libR.dylib` or `libR.so`. |
| frontend API | The C interface of R for programs that start and control R. |
| protocol | The binary messages between the IDE and the kernel. |
| codec | The code that writes and reads the protocol messages. |
| console | The special buffer where the user types R code and reads its output. |
| evaluation | One run of R code in the kernel. |
| interrupt | A request that stops the current evaluation. |
| graphics device | The R device in the kernel that sends drawing operations to the IDE. |
| drawing operation | One instruction of a plot, for example a line or a text. |
| plot | One picture from the graphics device. |
| plot history | The list of plots of a session. |
| debugger | The commands that stop R code at a breakpoint and step through it. |
| breakpoint | A line where the debugger stops the evaluation. |
| frame (R) | One function call on the R call stack. |
| remote kernel | A kernel that runs in WSL or on another computer. |

## Environments

| Name | Meaning |
| --- | --- |
| workspace | A folder with a pixi manifest. |
| manifest | The file `pixi.toml`, or `pyproject.toml` with a `[tool.pixi]` table. |
| lock file | The file `pixi.lock`. It records the exact packages of each environment. |
| environment | A named set of conda packages in `.pixi/envs/<name>`. |
| platform | A conda platform name, for example `win-64`, `osx-arm64` or `linux-64`. |
| channel | A conda package source, for example conda-forge. |
| solve | Find the exact packages that agree with the manifest for each platform. |
| install | Put the packages of an environment into its folder. |
| activation | The environment variables that an environment needs, for example `PATH`. |
| task | A named command in the manifest. |
| unlocked package | An R package that `install.packages()` put in the environment library. |

## Tools

| Name | Meaning |
| --- | --- |
| xtask | The crate with the project tools. `cargo xtask` runs it. |
| gate | A set of checks that must pass before a commit, a push or a version. |
| hole | Code or an assumption without a proof. `docs/verification.md` names each hole. |
| fuzz target | A test entry point that gets random input from a fuzzer. |
