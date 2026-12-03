use super::{BlockKind, Language, split};

fn parts(text: &str) -> Vec<(BlockKind, &str)> {
    let mut start = 0;
    split(text)
        .into_iter()
        .map(|block| {
            let piece = &text[start..start + block.length];
            start += block.length;
            (block.kind, piece)
        })
        .collect()
}

const R_CELL: BlockKind = BlockKind::Cell(Language::R);
const R_CODE: BlockKind = BlockKind::Code(Language::R);

#[test]
fn splits_prose_and_an_r_cell() {
    assert_eq!(
        parts("# Title\n\n```{r}\nx <- 1\n```\nText\n"),
        [
            (BlockKind::Prose, "# Title\n\n"),
            (BlockKind::Fence, "```{r}\n"),
            (R_CELL, "x <- 1\n"),
            (BlockKind::Fence, "```\n"),
            (BlockKind::Prose, "Text\n"),
        ]
    );
    assert_eq!(parts(""), []);
}

#[test]
fn reads_the_language_and_the_engine() {
    let body = |text: &'static str| parts(text)[1].0;
    assert_eq!(body("```r\nf()\n```"), R_CODE);
    assert_eq!(
        body("~~~python\nx\n~~~\n"),
        BlockKind::Code(Language::Other)
    );
    assert_eq!(
        body("```{python}\nx\n```"),
        BlockKind::Cell(Language::Other)
    );
    assert_eq!(body("```{.r}\nx\n```"), R_CODE);
    assert_eq!(body("```{{r}}\nx\n```"), R_CODE);
    assert_eq!(body("```{r label, echo=FALSE}\nx\n```"), R_CELL);
    assert_eq!(body("``` {R}\nx\n```"), R_CELL);
    assert_eq!(body("```\nx\n```"), BlockKind::Code(Language::Other));
    assert_eq!(body("```rust\nx\n```"), BlockKind::Code(Language::Other));
}

#[test]
fn needs_a_matching_closing_fence() {
    assert_eq!(
        parts("````{r}\n```\nx\n````\n"),
        [
            (BlockKind::Fence, "````{r}\n"),
            (R_CELL, "```\nx\n"),
            (BlockKind::Fence, "````\n"),
        ]
    );
    assert_eq!(parts("```{r}\n~~~\n```")[1], (R_CELL, "~~~\n"));
    assert_eq!(
        parts("```{r}\nx\n``` not\n```\n")[1],
        (R_CELL, "x\n``` not\n")
    );
    assert_eq!(
        parts("```r\nx"),
        [(BlockKind::Fence, "```r\n"), (R_CODE, "x")]
    );
    assert_eq!(
        parts("```{r}\n```"),
        [(BlockKind::Fence, "```{r}\n"), (BlockKind::Fence, "```")]
    );
}

#[test]
fn follows_the_indentation_rules() {
    assert_eq!(
        parts("    ```{r}\nx\n"),
        [(BlockKind::Prose, "    ```{r}\nx\n")]
    );
    assert_eq!(
        parts("   ```r\nx\n   ```  \n"),
        [
            (BlockKind::Fence, "   ```r\n"),
            (R_CODE, "x\n"),
            (BlockKind::Fence, "   ```  \n"),
        ]
    );
    assert_eq!(
        parts("```r\nx\n    ```\n```\n")[1],
        (R_CODE, "x\n    ```\n")
    );
    assert_eq!(parts("``r\n"), [(BlockKind::Prose, "``r\n")]);
    assert_eq!(parts("```r`x\n"), [(BlockKind::Prose, "```r`x\n")]);
    assert_eq!(parts("~~~r`x\n")[0], (BlockKind::Fence, "~~~r`x\n"));
}

#[test]
fn keeps_carriage_returns_in_the_lines() {
    assert_eq!(
        parts("```{r}\r\nx\r\n```\r\n"),
        [
            (BlockKind::Fence, "```{r}\r\n"),
            (R_CELL, "x\r\n"),
            (BlockKind::Fence, "```\r\n"),
        ]
    );
}

#[test]
fn covers_random_text() {
    let alphabet = [
        "```", "~~~", "{r}", "{", "}", "r", " ", "\n", "x", "é", "`", "\t", "\r\n",
    ];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..3000 {
        let mut text = String::new();
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        for _ in 0..state % 25 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(alphabet[usize::try_from(state % 13).unwrap()]);
        }
        let blocks = split(&text);
        assert!(blocks.iter().all(|block| block.length > 0), "{text:?}");
        assert_eq!(
            blocks.iter().map(|block| block.length).sum::<usize>(),
            text.len(),
            "{text:?}"
        );
    }
}
