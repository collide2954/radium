use radium_command::dispatcher::Outcome;

use super::{
    App, Purpose, assign, blank_lines, buffers, case, comment, count, defun, describe, dired,
    duplicates, echo_of, fill, goto, indent, indent_region, insert_file, isearch, mark_paragraph,
    mark_word, position, project, prompt, quoted, read_only, region_case, replace, revert, scroll,
    sexp, sort, trailing, transpose, untabify, visits, whole_line, zap,
};

pub(super) const APP_COMMANDS: [&str; 59] = [
    visits::FIND_FILE,
    visits::SAVE_BUFFER,
    buffers::WRITE_FILE,
    buffers::KILL_BUFFER,
    visits::SWITCH_TO_BUFFER,
    scroll::SCROLL_UP,
    scroll::SCROLL_DOWN,
    scroll::RECENTER,
    isearch::ISEARCH_FORWARD,
    isearch::ISEARCH_BACKWARD,
    goto::GOTO_LINE,
    indent::INDENT,
    project::PROJECT_FIND_FILE,
    dired::DIRED,
    comment::COMMENT_LINE,
    comment::COMMENT_DWIM,
    replace::QUERY_REPLACE,
    sexp::FORWARD_SEXP,
    sexp::BACKWARD_SEXP,
    sexp::MARK_SEXP,
    sexp::KILL_SEXP,
    sexp::BACKWARD_UP_LIST,
    sexp::DOWN_LIST,
    assign::INSERT_ASSIGN,
    assign::INSERT_PIPE,
    case::UPCASE_WORD,
    case::DOWNCASE_WORD,
    case::CAPITALIZE_WORD,
    zap::ZAP_TO_CHAR,
    describe::DESCRIBE_KEY_BRIEFLY,
    count::COUNT_WORDS_REGION,
    count::COUNT_WORDS,
    position::WHAT_CURSOR_POSITION,
    defun::BEGINNING_OF_DEFUN,
    defun::END_OF_DEFUN,
    defun::MARK_DEFUN,
    whole_line::KILL_WHOLE_LINE,
    blank_lines::DELETE_BLANK_LINES,
    trailing::DELETE_TRAILING_WHITESPACE,
    transpose::TRANSPOSE_LINES,
    transpose::TRANSPOSE_WORDS,
    indent_region::INDENT_REGION,
    quoted::QUOTED_INSERT,
    fill::FILL_PARAGRAPH,
    revert::REVERT_BUFFER,
    revert::REVERT_BUFFER_QUICK,
    sort::SORT_LINES,
    sort::REVERSE_REGION,
    insert_file::INSERT_FILE,
    goto::GOTO_CHAR,
    read_only::READ_ONLY_MODE,
    mark_word::MARK_WORD,
    mark_paragraph::MARK_PARAGRAPH,
    region_case::UPCASE_REGION,
    region_case::DOWNCASE_REGION,
    region_case::CAPITALIZE_REGION,
    duplicates::DELETE_DUPLICATE_LINES,
    position::WHAT_LINE,
    untabify::UNTABIFY,
];

impl App {
    pub(super) fn run_other(&mut self, name: &str) {
        if ![
            sexp::KILL_SEXP,
            zap::ZAP_TO_CHAR,
            whole_line::KILL_WHOLE_LINE,
        ]
        .contains(&name)
        {
            self.dispatcher.forget();
        }
        match name {
            prompt::EXTENDED_COMMAND => self.open_extended_command(),
            visits::FIND_FILE => self.open_file_prompt(self.default_directory(), Purpose::Visit),
            buffers::WRITE_FILE => self.open_file_prompt(self.default_directory(), Purpose::Write),
            buffers::KILL_BUFFER => self.open_kill_buffer(),
            visits::SAVE_BUFFER => self.save(),
            visits::SWITCH_TO_BUFFER => self.open_switch_buffer(),
            scroll::SCROLL_UP | scroll::SCROLL_DOWN | scroll::RECENTER => self.scroll(name),
            isearch::ISEARCH_FORWARD => self.open_search(true),
            isearch::ISEARCH_BACKWARD => self.open_search(false),
            goto::GOTO_LINE => self.open_goto_line(),
            indent::INDENT => self.indent_for_tab(),
            project::PROJECT_FIND_FILE => self.open_project_file(),
            dired::DIRED => self.open_dired(self.default_directory()),
            comment::COMMENT_LINE => self.comment_line(),
            comment::COMMENT_DWIM => self.comment_dwim(),
            replace::QUERY_REPLACE => self.open_query_replace(),
            sexp::FORWARD_SEXP => self.move_over_expression(true),
            sexp::BACKWARD_SEXP => self.move_over_expression(false),
            sexp::MARK_SEXP => self.mark_expression(),
            sexp::KILL_SEXP => self.kill_expression(),
            sexp::BACKWARD_UP_LIST => self.move_by_group(sexp::Motion::Up),
            sexp::DOWN_LIST => self.move_by_group(sexp::Motion::Down),
            assign::INSERT_ASSIGN => self.insert_assign(),
            assign::INSERT_PIPE => self.insert_pipe(),
            zap::ZAP_TO_CHAR => self.open_zap(),
            _ => self.run_editing(name),
        }
    }

    fn run_editing(&mut self, name: &str) {
        match name {
            describe::DESCRIBE_KEY_BRIEFLY => self.open_describe(),
            count::COUNT_WORDS_REGION => self.count_words_region(),
            count::COUNT_WORDS => self.count_words(),
            position::WHAT_CURSOR_POSITION => self.what_cursor_position(),
            position::WHAT_LINE => self.what_line(),
            untabify::UNTABIFY => self.untabify(),
            defun::BEGINNING_OF_DEFUN => self.move_over_defun(false),
            defun::END_OF_DEFUN => self.move_over_defun(true),
            defun::MARK_DEFUN => self.mark_defun(),
            whole_line::KILL_WHOLE_LINE => self.kill_whole_line(),
            blank_lines::DELETE_BLANK_LINES => self.delete_blank_lines(),
            trailing::DELETE_TRAILING_WHITESPACE => self.delete_trailing_whitespace(),
            transpose::TRANSPOSE_LINES => self.transpose_lines(),
            transpose::TRANSPOSE_WORDS => self.transpose_words(),
            indent_region::INDENT_REGION => self.indent_region(),
            quoted::QUOTED_INSERT => self.open_quoted_insert(),
            fill::FILL_PARAGRAPH => self.fill_paragraph(),
            revert::REVERT_BUFFER => self.open_revert(false),
            revert::REVERT_BUFFER_QUICK => self.open_revert(true),
            sort::SORT_LINES => self.sort_lines(),
            sort::REVERSE_REGION => self.reverse_region(),
            insert_file::INSERT_FILE => self.open_insert_file(),
            goto::GOTO_CHAR => self.open_goto_char(),
            read_only::READ_ONLY_MODE => self.toggle_read_only(),
            mark_word::MARK_WORD => self.mark_word(),
            duplicates::DELETE_DUPLICATE_LINES => self.delete_duplicate_lines(),
            mark_paragraph::MARK_PARAGRAPH => self.mark_paragraph(),
            case::UPCASE_WORD | case::DOWNCASE_WORD | case::CAPITALIZE_WORD => {
                self.change_word_case(name);
            }
            region_case::UPCASE_REGION
            | region_case::DOWNCASE_REGION
            | region_case::CAPITALIZE_REGION => self.change_region_case(name),
            _ => self.echo = echo_of(&Outcome::Other(name.to_owned())),
        }
    }
}
