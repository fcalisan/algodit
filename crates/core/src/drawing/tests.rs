use super::*;

fn from_text(text: &str) -> Drawing {
    let mut drawing = Drawing::default();
    drawing.add_text(text).unwrap();
    drawing
}

fn rect(drawing: &Drawing, name: &str) -> Rect {
    let found = drawing.shapes.iter().find_map(|shape| match &shape.kind {
        Kind::Box { at, text, .. } if text == name => Some(*at),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{name} yok"))
}

fn id(drawing: &Drawing, name: &str) -> u32 {
    let found = drawing.shapes.iter().find(|shape| match &shape.kind {
        Kind::Box { text, .. } => text == name,
        _ => false,
    });
    found.unwrap().id
}

/// Okların görünen uçları.
fn arrows(drawing: &Drawing) -> Vec<([f32; 2], [f32; 2])> {
    drawing
        .shapes
        .iter()
        .filter_map(|shape| drawing.arrow_ends(shape))
        .collect()
}

fn boxes(drawing: &Drawing) -> Vec<(u32, Rect)> {
    let at = |shape: &Shape| match shape.kind {
        Kind::Box { at, .. } => Some((shape.id, at)),
        _ => None,
    };
    drawing.shapes.iter().filter_map(at).collect()
}

fn overlaps(drawing: &Drawing) -> usize {
    let boxes = boxes(drawing);
    let pairs = boxes
        .iter()
        .enumerate()
        .flat_map(|(i, a)| boxes[i + 1..].iter().map(move |b| (a.1, b.1)));
    pairs
        .filter(|(a, b)| a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom())
        .count()
}

/// Çizgi dikdörtgenin içinden geçiyor mu?
fn passes(at: &Rect, from: [f32; 2], to: [f32; 2]) -> bool {
    (1..200).any(|step| {
        let t = step as f32 / 200.;
        let point = [0, 1].map(|n| from[n] + (to[n] - from[n]) * t);
        inside(Form::Rectangle, at, point)
    })
}

/// Başka kutunun üstünden geçen oklar.
fn crossed(drawing: &Drawing) -> usize {
    let mut count = 0;
    for shape in &drawing.shapes {
        let (
            Kind::Arrow {
                from: End::Shape(a),
                to: End::Shape(b),
                ..
            },
            Some((start, end)),
        ) = (&shape.kind, drawing.arrow_ends(shape))
        else {
            continue;
        };
        count += boxes(drawing)
            .iter()
            .filter(|(id, at)| id != a && id != b && passes(at, start, end))
            .count();
    }
    count
}

#[test]
fn ok_kutuyla_birlikte_gider() {
    let mut drawing = from_text("A -> B");
    let [(start, end)] = arrows(&drawing)[..] else {
        panic!()
    };
    let (a, b) = (rect(&drawing, "A"), rect(&drawing, "B"));
    assert_eq!((start[1], end[1]), (a.bottom() as f32, b.y as f32));
    assert_eq!(start[0], end[0]);

    let moved = id(&drawing, "B");
    drawing.shift(&[moved], [400, -(b.y - a.y)]);
    let [(start, end)] = arrows(&drawing)[..] else {
        panic!()
    };
    assert_eq!((start[0], end[0]), (a.right() as f32, (b.x + 400) as f32));
    assert_eq!(start[1], a.center()[1]);

    // İç içe geçince ok görünmez, ayrılınca geri gelir.
    drawing.shift(&[moved], [-400, 0]);
    assert!(arrows(&drawing).is_empty());
}

#[test]
fn ok_elipsin_kenarinda_durur() {
    let drawing = from_text("(Başla) -> Giriş\n(Başla) -> Kayıt");
    let at = rect(&drawing, "Başla");
    let [cx, cy] = at.center();
    for ([x, y], _) in arrows(&drawing) {
        let (dx, dy) = ((x - cx) / (at.w as f32 / 2.), (y - cy) / (at.h as f32 / 2.));
        assert!((dx * dx + dy * dy - 1.).abs() < 0.001);
    }
}

#[test]
fn karsilikli_oklar_ust_uste_binmez() {
    let drawing = from_text("A -> B\nB -> A: geri");
    let [(one, _), (_, two)] = arrows(&drawing)[..] else {
        panic!()
    };
    assert!((one[0] - two[0]).abs() > 10.);
}

#[test]
fn kutu_silinince_oku_da_silinir() {
    let mut drawing = from_text("A -> B -> C");
    drawing.remove(&[id(&drawing, "B")]);
    assert_eq!(drawing.shapes.len(), 2);

    let mut drawing = from_text("A -> B");
    let all: Vec<u32> = drawing.shapes.iter().map(|shape| shape.id).collect();
    let new = drawing.duplicate(&all, [20, 20]);
    assert_eq!((new.len(), drawing.shapes.len()), (3, 6));
    // Kopya ok kopya kutulara bağlıdır.
    drawing.remove(&all);
    assert_eq!(arrows(&drawing).len(), 1);
}

#[test]
fn yazi_semaya_donusur() {
    let drawing = from_text(
        "Giriş -> Ana sayfa -> Ayarlar\nGiriş -> Hata: parola yanlış\n\n  Saat 10:30  \n",
    );
    assert_eq!(boxes(&drawing).len(), 5);
    assert_eq!(arrows(&drawing).len(), 3);
    rect(&drawing, "Saat 10:30");
    let label = drawing.shapes.iter().find_map(|shape| match &shape.kind {
        Kind::Arrow { text, .. } if !text.is_empty() => Some(text.as_str()),
        _ => None,
    });
    assert_eq!(label, Some("parola yanlış"));

    let heads = |text: &str| -> Vec<bool> {
        let shapes = from_text(text).shapes;
        let head = |shape: Shape| match shape.kind {
            Kind::Arrow { head, .. } => Some(head),
            _ => None,
        };
        shapes.into_iter().filter_map(head).collect()
    };
    assert_eq!(
        heads("A->B -- C --> D → e-posta"),
        [true, false, true, true]
    );
}

#[test]
fn yeniden_eklenen_yazi_yalnizca_yenileri_getirir() {
    let mut drawing = from_text("A -> B");
    let before = drawing.clone();
    assert_eq!(drawing.add_text("A  ->  B").unwrap(), Added::default());
    assert_eq!(drawing, before);

    let added = drawing.add_text("A -> B\nB -> C").unwrap();
    assert_eq!((added.boxes.len(), added.arrows.len()), (1, 1));
    assert_eq!(rect(&drawing, "A"), rect(&before, "A"));
    assert!(rect(&drawing, "C").y > rect(&drawing, "B").bottom());
}

#[test]
fn hatali_satir_hicbir_seyi_degistirmez() {
    let mut drawing = from_text("A");
    let before = drawing.clone();
    for (text, problem) in [
        ("B -> C\n-> D", "2. satır: okun solunda ad yok."),
        ("B ->", "1. satır: okun sağında ad yok."),
        ("B -> -> C", "1. satır: iki okun arasında ad yok."),
        ("B -> : neden", "1. satır: okun sağında ad yok."),
        ("B -> B", "1. satır: “B” kendine bağlanamaz."),
        ("()", "1. satır: okun sağında ad yok."),
    ] {
        assert_eq!(drawing.add_text(text), Err(problem.to_owned()), "{text}");
        assert_eq!(drawing, before);
    }
}

#[test]
fn kutular_katman_katman_dizilir() {
    for text in [
        "A -> B -> C\nA -> C",
        "A -> B\nA -> C\nA -> D\nB -> E\nC -> E\nD -> E\nA -> E",
        "Başla -> Giriş -> Kontrol\nKontrol -> Ana sayfa: doğru\nKontrol -> Giriş: yanlış\nAna sayfa -> Ayarlar -> Çıkış\nAna sayfa -> Çıkış",
        "A -> B -> C -> D -> E\nA -> E\nB -> E\nA -> D",
        "A -> B\nC -> D\nE\nF\nG -> H -> I",
    ] {
        let drawing = from_text(text);
        assert_eq!((overlaps(&drawing), crossed(&drawing)), (0, 0), "{text}");
        for (start, end) in arrows(&drawing) {
            assert!(start[1] != end[1], "{text}: ok katman değiştirir");
        }
    }
}

#[test]
fn rastgele_semada_kutular_cakismaz() {
    let mut seed = 7_u64;
    let mut next = |below: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % below
    };
    let (mut links, mut bad) = (0, 0);
    for _ in 0..300 {
        let count = 2 + next(11);
        let text: Vec<String> = (0..count + next(4))
            .map(|_| (next(count), next(count)))
            .filter(|(a, b)| a != b)
            .map(|(a, b)| format!("Kutu {a} -> Kutu {b}"))
            .collect();
        let drawing = from_text(&text.join("\n"));
        assert_eq!(overlaps(&drawing), 0, "{text:?}");
        links += text.len();
        bad += crossed(&drawing);
    }
    assert_eq!(bad, 0, "{links} okun {bad} tanesi kutunun üstünden geçiyor");
}

#[test]
fn yazi_kutusuna_sigar() {
    for text in [
        "A",
        "Müşteri panelindeki bildirim ayarları sayfası",
        "iki\nsatır",
        "Çokuzunbirkelimeburadaduruyorvebitmiyor",
    ] {
        for form in [Form::Rectangle, Form::Ellipse, Form::Plain] {
            let (w, h) = size_for(text, form);
            let lines = lines(text, inner_width(form, w));
            assert!(
                lines
                    .iter()
                    .all(|line| line_width(line) <= inner_width(form, w)),
                "{text} {form:?}"
            );
            assert!(outer_height(form, lines.len()) <= h, "{text} {form:?}");
        }
    }
    let mut drawing = from_text("A");
    let (id, center) = (id(&drawing, "A"), rect(&drawing, "A").center());
    drawing.set_text(
        id,
        "Bir kutuya sığmayacak kadar uzun olan ve birkaç satıra bölünen yazı",
    );
    let at = boxes(&drawing)[0].1;
    assert_eq!(at.center()[0], center[0]);
    assert!(at.h > 44);
}

#[test]
fn bos_birakilan_yazi_silinir() {
    let mut drawing = Drawing::default();
    let kind = |form| Kind::Box {
        form,
        at: Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 44,
        },
        text: "x".into(),
    };
    let (plain, shape) = (
        drawing.add(kind(Form::Plain), None),
        drawing.add(kind(Form::Rectangle), None),
    );
    drawing.set_text(plain, " ");
    drawing.set_text(shape, " ");
    assert_eq!(boxes(&drawing).len(), 1);
    assert_eq!(drawing.text_of(shape), Some(""));
}

#[test]
fn tiklanan_sekil_bulunur() {
    let mut drawing = from_text("(A) -> B: yazı");
    let (a, b) = (rect(&drawing, "A"), rect(&drawing, "B"));
    // Elipsin köşesi boştur.
    assert_eq!(drawing.hit([a.x + 2, a.y + 2], 6.), None);
    assert_eq!(
        drawing.hit([a.x + a.w / 2, a.y + 2], 6.),
        Some(id(&drawing, "A"))
    );
    let middle = [b.x + b.w / 2, (a.bottom() + b.y) / 2];
    let arrow = drawing.hit(middle, 6.).unwrap();
    assert!(matches!(
        drawing.get(arrow).unwrap().kind,
        Kind::Arrow { .. }
    ));
    assert_eq!(drawing.box_at(middle), None);

    let stroke = drawing.add(
        Kind::Stroke {
            points: vec![[500, 500], [600, 500]],
        },
        None,
    );
    assert_eq!(drawing.hit([550, 505], 6.), Some(stroke));
    assert_eq!(drawing.hit([550, 510], 6.), None);
    assert_eq!(
        drawing.within(&Rect {
            x: 490,
            y: 490,
            w: 120,
            h: 20
        }),
        [stroke]
    );
}

#[test]
fn sema_kaydedilip_geri_okunur() {
    let mut drawing = from_text("(A) -> B: yazı");
    drawing.set_tone(&[id(&drawing, "A")], Some(3));
    drawing.add(
        Kind::Stroke {
            points: vec![[1, 2], [3, 4]],
        },
        None,
    );
    drawing.text = "(A) -> B: yazı".into();
    let json = serde_json::to_string(&drawing).unwrap();
    assert_eq!(serde_json::from_str::<Drawing>(&json).unwrap(), drawing);
    assert!(
        json.contains(r#"{"id":1,"tone":3,"kind":"box","form":"ellipse","at":{"#),
        "{json}"
    );
    assert_eq!(
        serde_json::from_str::<Drawing>(r#"{"shapes":[]}"#).unwrap(),
        Drawing::default()
    );
}

#[test]
fn svg_yaziyi_kacirir_ve_kirpilir() {
    let palette = Palette {
        ink: "#000".into(),
        paper: "#fff".into(),
        tones: vec!["#f00".into()],
        tints: vec!["#fee".into()],
        font: "Arial".into(),
    };
    let mut drawing = from_text("a<b & c -> d");
    drawing.set_tone(&[1], Some(0));
    let whole = svg(&drawing, &palette, [0., 0., 1., 1.]);
    assert!(whole.contains(">a&lt;b &amp; c</text>"), "{whole}");
    assert!(whole.contains("stroke=\"#f00\"") && whole.contains("fill=\"#fee\""));
    let all = drawing.bounds().unwrap();
    assert!(whole.contains(&format!(
        "width=\"{}\" height=\"{}\"",
        all.w + 24,
        all.h + 24
    )));
    let half = svg(&drawing, &palette, [0.5, 0., 1., 1.]);
    assert!(half.contains(&format!("width=\"{}\"", (all.w + 24) as f32 / 2.)));
    assert!(svg(&Drawing::default(), &palette, [0., 0., 1., 1.]).contains("Boş şema"));
}

#[test]
fn adres_notta_bulunur() {
    let note = format!("![Şema]({}?en=60)\n\nsema: değil ![b](sema:42)", address(7));
    assert_eq!(ids_in(&note), [7, 42]);
    assert_eq!(
        (id_of("sema:7"), id_of("sema:x"), id_of("resim:7.png")),
        (Some(7), None, None)
    );
}
