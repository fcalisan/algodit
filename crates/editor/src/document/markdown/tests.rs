use crate::document::{Editor, MarkKind, Node, Pos, Selection};

fn again(markdown: &str) -> String {
    Node::from_markdown(markdown).to_markdown()
}

#[test]
fn duz_not_satirlari_korunur() {
    for note in [
        "bir\niki\nüç",
        "- süt\n- ekmek\n\nson",
        "40 + 20 = 60 dk, ğüşıöçİ",
    ] {
        assert_eq!(again(note), note);
    }
}

#[test]
fn ardisik_listeler_birlesmez() {
    for note in [
        "- bir\n\n* [x] iki\n\n- üç",
        "1. bir\n\n1) iki",
        "- bir\n\n1. iki",
    ] {
        assert_eq!(again(note), note);
        let lists = note.split("\n\n").count();
        assert_eq!(Node::from_markdown(note).content.len(), lists);
    }
}

#[test]
fn alti_cizili_geri_okunur() {
    assert_eq!(again("bir <u>iki</u> üç"), "bir <u>iki</u> üç");
    let doc = Node::from_markdown("bir <u>iki</u>");
    assert_eq!(doc.content[0].content[1].marks[0].kind, MarkKind::Underline);
}

#[test]
fn sondaki_satir_sonu_ters_egik_cizgi_olmaz() {
    let mut editor = Editor::new(Node::from_markdown("bir"));
    editor.move_to(
        Pos {
            block: 0,
            offset: 3,
        },
        false,
    );
    editor.insert_hard_break();
    assert_eq!(editor.doc().to_markdown(), "bir");
    editor.insert_text("iki");
    assert_eq!(editor.doc().to_markdown(), "bir\\\niki");
}

#[test]
fn kapanmayan_etiket_yazi_kalir() {
    let doc = Node::from_markdown("başlıkta <strong> kullan");
    assert_eq!(doc.plain_text(), "başlıkta <strong> kullan");
}

/// `text` içindeki aralıklara biçim verip Markdown'ını döner.
fn marked(text: &str, marks: &[(usize, usize, MarkKind)]) -> String {
    let mut editor = Editor::new(Node::from_markdown(text));
    for (start, end, kind) in marks {
        let at = |offset| Pos { block: 0, offset };
        editor.set_selection(Selection {
            anchor: at(*start),
            head: at(*end),
        });
        editor.toggle_mark(kind.clone());
    }
    editor.doc().to_markdown()
}

#[test]
fn ic_ice_ve_bitisik_bicimler_kaybolmaz() {
    use MarkKind::{Bold, Code, Italic};
    // Kodun yarısı kalın: yıldızlar kodun içinde kalmamalı.
    assert_eq!(
        marked("abcd", &[(0, 4, Code), (0, 2, Bold)]),
        "**`ab`**`cd`"
    );
    // Harfe bitişik işaretler Markdown'da biçim sayılmaz.
    assert_eq!(marked("5%lik", &[(1, 2, Bold)]), "5<strong>%</strong>lik");
    let overlap = marked("abcd", &[(0, 3, Bold), (1, 4, Italic)]);
    assert_eq!(again(&overlap), overlap);
}
