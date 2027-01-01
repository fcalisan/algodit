//! Nottaki tabloların menüsü: tablodayken satır ve sütun işleri, dışındayken hazır tablolar.

use std::rc::Rc;

use algodit_editor::{
    EditorView,
    document::{TableEdit, TableTemplate},
};
use gpui_kit::{App, Entity, Pixels, Point, Window};

use crate::components::menu::{Entry, Item, item};

/// Menüyü, notu gösteren pencerede açar.
pub type OpenMenu = Rc<dyn Fn(Vec<Entry>, Point<Pixels>, &mut Window, &mut App)>;

const TEMPLATES: [(&str, TableTemplate); 4] = [
    ("Boş tablo", TableTemplate::Blank),
    ("Karşılaştırma tablosu", TableTemplate::Compare),
    ("Bütçe tablosu", TableTemplate::Budget),
    ("Haftalık plan tablosu", TableTemplate::Week),
];
const ROW: [(&str, TableEdit); 5] = [
    ("Üste satır ekle", TableEdit::AddRowAbove),
    ("Alta satır ekle", TableEdit::AddRowBelow),
    ("Satırı yukarı taşı", TableEdit::MoveRowUp),
    ("Satırı aşağı taşı", TableEdit::MoveRowDown),
    ("Satırı sil", TableEdit::DeleteRow),
];
const COLUMN: [(&str, TableEdit); 5] = [
    ("Sola sütun ekle", TableEdit::AddColumnLeft),
    ("Sağa sütun ekle", TableEdit::AddColumnRight),
    ("Sütunu sola taşı", TableEdit::MoveColumnLeft),
    ("Sütunu sağa taşı", TableEdit::MoveColumnRight),
    ("Sütunu sil", TableEdit::DeleteColumn),
];

/// İmlecin durduğu yere göre menünün satırları.
pub fn table_items(editor: &Entity<EditorView>, cx: &App) -> Vec<Entry> {
    let view = editor.read(cx);
    if !view.in_table() {
        let insert = |(label, template)| {
            let editor = editor.clone();
            let insert = move |window: &mut Window, cx: &mut App| {
                editor.update(cx, |editor, cx| editor.insert_table(template, window, cx));
            };
            item(label, insert).into()
        };
        return TEMPLATES.map(insert).into();
    }
    let change = |(label, edit)| -> Item {
        let editor = editor.clone();
        let change = move |window: &mut Window, cx: &mut App| {
            editor.update(cx, |editor, cx| editor.edit_table(edit, window, cx));
        };
        item(label, change).disabled(!view.can_edit_table(edit))
    };
    let mut entries: Vec<Entry> = ROW.map(change).map(Entry::from).into();
    entries.push(Entry::Line);
    entries.extend(COLUMN.map(change).map(Entry::from));
    entries.push(Entry::Line);
    entries.push(change(("Tabloyu sil", TableEdit::DeleteTable)).into());
    entries
}
