use super::*;
use crate::document::{BlockCommand, MarkKind};

/// Blocks: `önce`, cells 1 to 6, `sonra`.
const NOTE: &str = "önce\n\n| a | b |\n| --- | ---: |\n| c | d |\n| e | f |\n\nsonra";

fn open(markdown: &str) -> Editor {
    Editor::new(Node::from_markdown(markdown))
}

fn select(editor: &mut Editor, from: (usize, usize), to: (usize, usize)) {
    let pos = |(block, offset)| Pos { block, offset };
    editor.set_selection(Selection {
        anchor: pos(from),
        head: pos(to),
    });
}

fn at(markdown: &str, block: usize, offset: usize) -> Editor {
    let mut editor = open(markdown);
    select(&mut editor, (block, offset), (block, offset));
    editor
}

fn markdown(editor: &Editor) -> String {
    editor.doc().to_markdown()
}

/// The table of `NOTE` with these cells, between `önce` and `sonra`.
fn note(rows: [&str; 3]) -> String {
    let [header, second, third] = rows;
    format!("önce\n\n{header}\n| --- | ---: |\n{second}\n{third}\n\nsonra")
}

fn check(node: &Node, parent: &Kind, what: &str) {
    match node.kind {
        Kind::Table => {
            let columns = node.content[0].content.len();
            assert!(columns > 0, "{what}: no column");
            for row in &node.content {
                assert_eq!(row.kind, Kind::TableRow, "{what}");
                assert_eq!(row.content.len(), columns, "{what}: ragged row");
            }
        }
        Kind::TableRow => assert_eq!(*parent, Kind::Table, "{what}"),
        Kind::TableCell => {
            assert_eq!(*parent, Kind::TableRow, "{what}");
            let inline =
                |child: &Node| matches!(child.kind, Kind::Text | Kind::HardBreak | Kind::Other(_));
            assert!(node.content.iter().all(inline), "{what}: block in a cell");
        }
        _ => assert!(
            *parent != Kind::Table && *parent != Kind::TableRow,
            "{what}"
        ),
    }
    for child in &node.content {
        check(child, &node.kind, what);
    }
}

#[test]
fn a_table_is_read_and_written() {
    for table in [
        NOTE,
        // As inserted, without any text.
        "|  |  |\n| --- | --- |\n|  |  |",
        "| a |\n| --- |",
        "| a \\| b | `c \\| d` | **e \\| f** |\n| :--- | :---: | ---: |\n| x<br>y |  | \\<br> |",
        "| a\\\\ | [b](https://a.b/?c\\|d) | <u>e</u> f |\n| --- | --- | --- |\n| \\*g\\* | 1\\. h | \\# |",
        "- a\n\n  | b |\n  | --- |\n- c\n\n> | d |\n> | --- |\n\n| e |\n| --- |\n\n| f |\n| --- |",
        "- a\n\n| b |\n| --- |",
    ] {
        let doc = Node::from_markdown(table);
        check(&doc, &Kind::Doc, table);
        assert_eq!(doc.to_markdown(), table);
    }
    // Rows written by others, without their outer bars or with cells missing.
    let doc = Node::from_markdown("a | b\n-|-\nc\nd | e | f");
    assert_eq!(
        doc.to_markdown(),
        "| a | b |\n| --- | --- |\n| c |  |\n| d | e |"
    );
}

#[test]
fn text_that_looks_like_a_table_stays_text() {
    for rule in ["---|---", "|-|", "| :-: | --- |", ":--"] {
        let mut editor = open("a | b");
        select(&mut editor, (0, 5), (0, 5));
        editor.insert_hard_break();
        editor.insert_text(rule);
        let text = format!("a | b\n{rule}");
        assert_eq!(Node::from_markdown(&markdown(&editor)).content.len(), 1);
        let again = open(&markdown(&editor));
        assert_eq!(again.block_text(0), text);
    }
}

#[test]
fn code_with_a_backslash_before_a_bar_keeps_its_text() {
    let mut editor = at("| a |\n| --- |", 0, 1);
    editor.toggle_mark(MarkKind::Code);
    editor.insert_text("x\\|y");
    let again = open(&markdown(&editor));
    assert_eq!(again.block_text(0), "ax\\|y");
}

#[test]
fn a_new_table_takes_the_place_of_an_empty_line() {
    let mut editor = at("önce", 0, 4);
    editor.insert_table(TableTemplate::Blank);
    assert_eq!(editor.doc().content.len(), 3);
    assert_eq!(
        editor.selection().head,
        Pos {
            block: 1,
            offset: 0
        }
    );
    editor.undo();

    editor.split_block();
    editor.insert_table(TableTemplate::Budget);
    assert_eq!(editor.doc().content.len(), 3);
    // The first empty cell, under `Kalem`.
    assert_eq!(
        editor.cell_place(editor.selection().head.block),
        Some((2, 1))
    );
    assert!(
        markdown(&editor)
            .contains("| Kalem | Planlanan | Gerçekleşen | Not |\n| --- | ---: | ---: | --- |")
    );
}

#[test]
fn tab_and_enter_go_through_the_cells() {
    let mut editor = at(NOTE, 1, 0);
    let mut walk = |step: fn(&mut Editor)| {
        step(&mut editor);
        (
            editor.selection().head.block,
            editor.selection().head.offset,
        )
    };
    assert_eq!(walk(Editor::previous_cell), (1, 0));
    assert_eq!(walk(Editor::next_cell), (2, 1));
    assert_eq!(walk(Editor::next_cell), (3, 1));
    assert_eq!(walk(Editor::previous_cell), (2, 1));
    assert_eq!(walk(Editor::split_block), (4, 1));
    assert_eq!(walk(Editor::split_block), (6, 1));
    // A row is added after the last cell.
    assert_eq!(walk(Editor::next_cell), (7, 0));
    // From the last row, Enter goes to the text under the table.
    assert_eq!(walk(Editor::split_block), (9, 0));
    assert_eq!(editor.block_text(9), "sonra");
    assert_eq!(
        markdown(&editor),
        note(["| a | b |", "| c | d |", "| e | f |\n|  |  |"])
    );
}

#[test]
fn there_is_always_a_place_to_write_around_a_table() {
    let mut editor = at("| a |\n| --- |\n\n| b |\n| --- |", 0, 0);
    editor.split_block();
    editor.insert_text("ara");
    select(&mut editor, (0, 0), (0, 0));
    editor.write_above_table();
    editor.insert_text("üst");
    assert_eq!(
        markdown(&editor),
        "üst\n\n| a |\n| --- |\n\nara\n\n| b |\n| --- |"
    );
    // There is text above: nothing to add.
    select(&mut editor, (1, 0), (1, 0));
    let before = editor.revision();
    editor.write_above_table();
    assert_eq!(editor.revision(), before);
}

#[test]
fn rows_and_columns_are_added_moved_and_deleted() {
    let edited = |block, edits: &[TableEdit]| {
        let mut editor = at(NOTE, block, 0);
        edits.iter().for_each(|edit| editor.edit_table(*edit));
        editor.insert_text("*");
        markdown(&editor)
    };
    use TableEdit::*;
    let moved = edited(3, &[MoveRowDown, MoveColumnRight]);
    assert_eq!(
        moved,
        "önce\n\n| b | a |\n| ---: | --- |\n| f | e |\n| d | c\\* |\n\nsonra"
    );
    let added = edited(3, &[AddRowAbove, AddColumnRight]);
    assert_eq!(
        added,
        "önce\n\n| a | \\* | b |\n| --- | --- | ---: |\n|  |  |  |\n| c |  | d |\n| e |  | f |\n\nsonra"
    );
    // Without its header, the next row becomes the header.
    assert_eq!(
        edited(2, &[DeleteRow, DeleteColumn]),
        "önce\n\n| c\\* |\n| --- |\n| e |\n\nsonra"
    );
    assert_eq!(edited(2, &[DeleteTable]), "önce\n\n\\*sonra");

    let allowed = |block, edit| at(NOTE, block, 0).can_edit_table(edit);
    assert!(!allowed(1, AddRowAbove) && !allowed(1, MoveRowDown) && !allowed(3, MoveRowUp));
    assert!(!allowed(5, MoveRowDown) && !allowed(5, MoveColumnLeft) && allowed(5, MoveRowUp));
    assert!(!allowed(0, DeleteTable));
}

#[test]
fn deleting_over_cells_only_empties_them() {
    let deleted = |from, to| {
        let mut editor = open(NOTE);
        select(&mut editor, from, to);
        editor.delete_backward();
        (markdown(&editor), editor.selection().head.block)
    };
    let all = note(["| a | b |", "| c | d |", "| e | f |"]);
    // In the table: what is selected is emptied.
    let half = note(["| a |  |", "|  | d |", "| e | f |"]);
    assert_eq!(deleted((2, 0), (3, 1)), (half, 2));
    // From outside into it.
    let top = note(["|  |  |", "| c | d |", "| e | f |"]).replacen("önce", "ön", 1);
    assert_eq!(deleted((0, 2), (2, 1)), (top, 0));
    // All of it with text around it: the table goes away.
    assert_eq!(deleted((0, 2), (7, 2)), ("önnra".into(), 0));
    assert_eq!(deleted((0, 4), (6, 1)), ("önce\n\nsonra".into(), 0));
    assert_eq!(deleted((1, 0), (7, 0)), ("önce\n\nsonra".into(), 1));
    // Selecting its cells alone keeps it.
    let empty = note(["|  |  |", "|  |  |", "|  |  |"]);
    assert_eq!(deleted((1, 0), (6, 1)), (empty, 1));
    // Backspace at the start of a cell, and right after the table.
    assert_eq!(deleted((3, 0), (3, 0)), (all.clone(), 3));
    assert_eq!(deleted((7, 0), (7, 0)), (all, 6));
}

#[test]
fn backspace_removes_a_table_without_text() {
    let mut editor = at("a\n\n|  |  |\n| --- | --- |\n|  |  |\n\nb", 2, 0);
    editor.delete_backward();
    assert_eq!(editor.block_count(), 6);
    select(&mut editor, (1, 0), (1, 0));
    editor.delete_backward();
    assert_eq!(markdown(&editor), "a\n\nb");
}

#[test]
fn copied_cells_take_their_rows_and_the_header() {
    let mut editor = open(NOTE);
    select(&mut editor, (4, 0), (5, 1));
    assert_eq!(editor.selected_text(), "d\ne");
    let copied = "| a | b |\n| --- | ---: |\n| c | d |\n| e | f |";
    assert_eq!(editor.selected_markdown().as_deref(), Some(copied));
    select(&mut editor, (5, 0), (6, 1));
    assert_eq!(editor.selected_text(), "e\tf");
    let copied = "| a | b |\n| --- | ---: |\n| e | f |";
    assert_eq!(editor.selected_markdown().as_deref(), Some(copied));
}

#[test]
fn what_is_pasted_in_a_cell_stays_in_it() {
    let mut editor = at(NOTE, 3, 1);
    editor.paste_markdown("**x**\n\n- y\n- z");
    editor.insert_text("1\n2");
    let filled = note(["| a | b |", "| c**x**<br>y<br>z1<br>2 | d |", "| e | f |"]);
    assert_eq!(markdown(&editor), filled);
}

#[test]
fn a_pasted_table_is_recognized() {
    use crate::document::looks_like_markdown;
    for table in [
        "| a | b |\n|---|:-:|\n| c | d |",
        "# x\n\n| a |\n| - |\n\n- y",
    ] {
        assert!(looks_like_markdown(table), "{table}");
    }
    for text in ["| a |\n| b |", "| a |\n", "x\n| a |\n| - |", "|---|\n|---|"] {
        assert!(!looks_like_markdown(text), "{text}");
    }
}

type Change = (&'static str, fn(&mut Editor));

#[allow(clippy::too_many_lines)]
fn changes() -> Vec<Change> {
    vec![
        ("backspace", Editor::delete_backward),
        ("delete", Editor::delete_forward),
        ("enter", Editor::split_block),
        ("shift-enter", Editor::insert_hard_break),
        ("tab", Editor::next_cell),
        ("shift-tab", Editor::previous_cell),
        ("indent", Editor::indent),
        ("outdent", Editor::outdent),
        ("letter", |e| e.insert_text("x")),
        ("lines", |e| e.insert_text("x\ny")),
        ("list rule", |e| {
            e.insert_text("-");
            e.insert_text(" ");
        }),
        ("bold", |e| e.toggle_mark(MarkKind::Bold)),
        ("heading", |e| e.toggle_heading(1)),
        ("code block", Editor::toggle_code_block),
        ("list", |e| e.toggle_list(Kind::BulletList)),
        ("tasks", |e| e.toggle_list(Kind::TaskList)),
        ("quote", Editor::toggle_blockquote),
        ("check", Editor::toggle_task_checked),
        ("link", |e| e.set_link(Some("https://a.b"))),
        ("mention", |e| {
            let selection = e.selection();
            e.insert_mention(selection.start(), selection.end(), "1", "x");
        }),
        ("typed over", |e| {
            let selection = e.selection();
            e.replace_range(selection.start(), selection.end(), "x\ny", true);
        }),
        ("image", |e| drop(e.insert_image("resim:1", "", None))),
        ("last image", |e| e.append_image("resim:1", "x")),
        ("above", Editor::write_above_table),
        ("paste word", |e| e.paste_markdown("**x**")),
        ("paste blocks", |e| {
            e.paste_markdown("# x\n\n- y\n- z\n\n---")
        }),
        ("paste list", |e| e.paste_markdown("- y\n- z")),
        ("paste table", |e| e.paste_markdown("| x |\n| --- |\n| y |")),
        ("paste itself", |e| {
            if let Some(markdown) = e.selected_markdown() {
                e.paste_markdown(&markdown);
            }
        }),
        ("/rule", |e| run(e, BlockCommand::Rule)),
        ("/code", |e| run(e, BlockCommand::CodeBlock)),
        ("/heading", |e| run(e, BlockCommand::Heading(2))),
        ("/paragraph", |e| run(e, BlockCommand::Paragraph)),
        ("/list", |e| run(e, BlockCommand::OrderedList)),
        ("/quote", |e| run(e, BlockCommand::Quote)),
        ("/image", |e| run(e, BlockCommand::Image)),
        ("/drawing", |e| run(e, BlockCommand::Drawing)),
        ("/table", |e| {
            run(e, BlockCommand::Table(TableTemplate::Blank));
        }),
        ("budget", |e| e.insert_table(TableTemplate::Budget)),
        ("row above", |e| e.edit_table(TableEdit::AddRowAbove)),
        ("row below", |e| e.edit_table(TableEdit::AddRowBelow)),
        ("row up", |e| e.edit_table(TableEdit::MoveRowUp)),
        ("row down", |e| e.edit_table(TableEdit::MoveRowDown)),
        ("no row", |e| e.edit_table(TableEdit::DeleteRow)),
        ("column left", |e| e.edit_table(TableEdit::AddColumnLeft)),
        ("column right", |e| e.edit_table(TableEdit::AddColumnRight)),
        ("to the left", |e| e.edit_table(TableEdit::MoveColumnLeft)),
        ("to the right", |e| e.edit_table(TableEdit::MoveColumnRight)),
        ("no column", |e| e.edit_table(TableEdit::DeleteColumn)),
        ("no table", |e| e.edit_table(TableEdit::DeleteTable)),
    ]
}

/// The tables of the note, without the spaces that Markdown does not keep.
fn tables(node: &Node) -> Vec<String> {
    let mut tables = Vec::new();
    node.walk(&mut |node| {
        if node.kind == Kind::Table {
            let markdown = node.to_markdown();
            tables.push(markdown.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    });
    tables
}

fn run(editor: &mut Editor, command: BlockCommand) {
    let selection = editor.selection();
    editor.replace_range_with_block(selection.start(), selection.end(), command);
}

/// Every change, from every place and with every selection of these notes, leaves whole tables
/// that are read back as written, and one undo brings the note back.
#[test]
fn no_change_breaks_a_table() {
    let notes = [
        NOTE,
        "| a | b |\n| --- | --- |\n|  |  |\n\n| c |\n| --- |\n| d |",
        "- x\n\n  | a | b |\n  | --- | --- |\n  | c | d |\n- y\n\n> | q |\n> | --- |",
        "x\n\n|  |  |\n| --- | --- |\n|  |  |\n\n![](resim:2)\n\n---\n\n```\nk\n```",
    ];
    for source in notes {
        let editor = open(source);
        let before = markdown(&editor);
        let places: Vec<(usize, usize)> = (0..editor.block_count())
            .flat_map(|block| [(block, 0), (block, editor.block_len(block))])
            .collect();
        for &from in &places {
            // The other way around, or without a table, nothing new happens.
            for &to in places.iter().filter(|to| from <= **to) {
                if !(from.0..=to.0).any(|block| editor.is_cell(block)) {
                    continue;
                }
                for (name, change) in changes() {
                    let what = format!("{name} from {from:?} to {to:?} in {source:?}");
                    let mut editor = editor.clone();
                    select(&mut editor, from, to);
                    change(&mut editor);
                    check(editor.doc(), &Kind::Doc, &what);
                    let doc = editor.doc();
                    let last = doc.content.last().map(|last| &last.kind);
                    assert_ne!(last, Some(&Kind::Table), "{what}: nowhere to write");
                    let count: usize = doc
                        .content
                        .iter()
                        .map(crate::visible::text_block_count)
                        .sum();
                    assert_eq!(count, editor.block_count(), "{what}");
                    let head = editor.selection().head;
                    assert!(head.block < count, "{what}: caret outside");
                    assert!(head.offset <= editor.block_len(head.block), "{what}");

                    let written = markdown(&editor);
                    let again = Node::from_markdown(&written);
                    check(&again, &Kind::Doc, &what);
                    // A mention is read back as text.
                    if name != "mention" {
                        assert_eq!(tables(&again), tables(doc), "{what}");
                    }

                    while !editor.undo.is_empty() {
                        editor.undo();
                    }
                    assert_eq!(markdown(&editor), before, "{what}: undo");
                }
            }
        }
    }
}
