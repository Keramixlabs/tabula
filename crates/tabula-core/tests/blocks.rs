//! The block model's own behavior (ADR-0002): a Note's source splits into top-level blocks,
//! and merging them back reproduces the source byte for byte — the invariant inline render
//! rests on, tested as a plain library (spec, "Testing Decisions").

use tabula_core::{Block, ends_in_open_fence, merge_blocks, split_blocks};

/// Splits `source`, asserts the split/merge round-trip, and hands the blocks back.
fn round_trip(source: &str) -> Vec<Block> {
    let blocks = split_blocks(source);
    assert_eq!(
        merge_blocks(&blocks),
        source,
        "split then merge reproduces the source byte for byte"
    );
    blocks
}

/// A note's prose paragraphs split at blank lines, separators and all.
#[test]
fn paragraphs_split_at_blank_lines_with_their_separators() {
    let blocks = round_trip("# wax tablets\n\nwipe, write, wipe.\n");
    assert_eq!(
        blocks,
        vec![
            Block { content: "# wax tablets".into(), tail: "\n\n".into() },
            Block { content: "wipe, write, wipe.".into(), tail: "\n".into() },
        ]
    );
}

/// A block's content keeps the lines between the blanks — a list, a table or a quote runs as
/// one block, multiple blank lines between blocks all land in the separator.
#[test]
fn contiguous_construct_lines_run_as_one_block() {
    let blocks = round_trip("- a\n- b\n\n| port | notes |\n| ---- | ----- |\n\n> quoted\n\n---\n");
    assert_eq!(
        blocks,
        vec![
            Block { content: "- a\n- b".into(), tail: "\n\n".into() },
            Block { content: "| port | notes |\n| ---- | ----- |".into(), tail: "\n\n".into() },
            Block { content: "> quoted".into(), tail: "\n\n".into() },
            Block { content: "---".into(), tail: "\n".into() },
        ]
    );

    let spaced = round_trip("first\n\n\n\nsecond");
    assert_eq!(spaced[0].tail, "\n\n\n\n", "every blank line between blocks is kept in the separator");
}

/// Blank lines inside a fenced code block are code, not splits; the fence's own lines are part
/// of the block, and an unclosed fence runs to the source's end.
#[test]
fn fences_swell_their_blank_lines_and_run_unclosed_to_the_end() {
    let closed = round_trip("```rust\nfn main() {}\n\nprintln!(\"hi\");\n```\n\nafter\n");
    assert_eq!(
        closed,
        vec![
            Block {
                content: "```rust\nfn main() {}\n\nprintln!(\"hi\");\n```".into(),
                tail: "\n\n".into()
            },
            Block { content: "after".into(), tail: "\n".into() },
        ]
    );

    let open = round_trip("before\n\n```rust\nfn main() {}\n\nstill code\n");
    assert_eq!(open.len(), 2);
    assert_eq!(
        open[1].content, "```rust\nfn main() {}\n\nstill code\n",
        "an unclosed fence keeps its blank lines and its final newline as content"
    );
    assert_eq!(open[1].tail, "");
}

/// Tilde fences and indented fences work the same way, and a shorter marker run does not
/// close a longer fence.
#[test]
fn fence_markers_match_their_own_kind_and_length() {
    let blocks = round_trip("~~~\nplain\n~~~\n\n````\nhas ``` inside\n````\n");
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0].content, "~~~\nplain\n~~~");
    assert_eq!(blocks[1].content, "````\nhas ``` inside\n````");
}

/// The YAML frontmatter block is a block of its own: its closer ends its content, whatever
/// blank lines comrak left after it are the separator, and the body splits after it.
#[test]
fn frontmatter_is_its_own_block_and_the_body_follows() {
    let blocks = round_trip("---\ntitle: wax\ntags: [capture]\n---\n\nfirst thought\n\nsecond\n");
    assert_eq!(
        blocks,
        vec![
            Block { content: "---\ntitle: wax\ntags: [capture]\n---".into(), tail: "\n\n".into() },
            Block { content: "first thought".into(), tail: "\n\n".into() },
            Block { content: "second".into(), tail: "\n".into() },
        ]
    );
}

/// A source that opens with blank lines keeps them as an empty block's separator; one that
/// ends with them keeps them as the last block's separator. Nothing is invented or dropped.
#[test]
fn leading_and_trailing_blank_runs_are_kept_verbatim() {
    let leading = round_trip("\n\n\nfirst\n");
    assert_eq!(
        leading,
        vec![
            Block { content: String::new(), tail: "\n\n\n".into() },
            Block { content: "first".into(), tail: "\n".into() },
        ]
    );

    let trailing = round_trip("first\n\n\n\n");
    assert_eq!(
        trailing,
        vec![Block { content: "first".into(), tail: "\n\n\n\n".into() }]
    );
}

/// A blank note splits into no blocks; the app gives a fresh note its one empty block.
#[test]
fn a_blank_source_splits_into_no_blocks() {
    assert_eq!(split_blocks(""), Vec::<Block>::new());
}

/// Sources with no trailing newline, single lines, or a lone blank line all round-trip.
#[test]
fn edge_shapes_round_trip() {
    round_trip("only one line");
    round_trip("only one line\n");
    round_trip("\n");
    round_trip("\n\n");
    round_trip("# wax\n---\n\nsetext-styled noise\n| a | b |\n| - | - |\n");
}

/// A source ends inside an open fence exactly when its last fence has no closer.
#[test]
fn ends_in_open_fence_tracks_the_last_fence() {
    assert!(ends_in_open_fence("```rust\nfn main() {}"));
    assert!(ends_in_open_fence("```\ncode\n```\nafter\n~~~\nstill open"));
    assert!(ends_in_open_fence("~~~sh\necho hi"));
    assert!(!ends_in_open_fence("```rust\nfn main() {}\n```"));
    assert!(!ends_in_open_fence("````\nhas ``` inside\n````"));
    assert!(!ends_in_open_fence("no fences at all"));
    assert!(!ends_in_open_fence("indented code is not a fence\n    ```\n"));
}
