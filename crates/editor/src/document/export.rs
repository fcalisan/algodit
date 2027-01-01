//! Markdown for other programs: as HTML, or with its images moved elsewhere.

use std::{fmt::Write as _, io::Cursor};

use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

use super::{Align, Crop, ImageLook};

const FLAGS: Options = Options::ENABLE_STRIKETHROUGH
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_TABLES);

/// Replaces the address of each image, look included, by what `place` gives for it. An image for
/// which it gives nothing is left as it is.
#[must_use]
pub fn relink_images(markdown: &str, mut place: impl FnMut(&str) -> Option<String>) -> String {
    let mut moved = String::with_capacity(markdown.len());
    let mut copied = 0;
    for (event, range) in Parser::new_ext(markdown, FLAGS).into_offset_iter() {
        let Event::Start(Tag::Image { dest_url, .. }) = event else {
            continue;
        };
        // The name before the address and the caption after it may quote it.
        let Some(at) = markdown[range.clone()].rfind(&format!("]({dest_url}")) else {
            continue;
        };
        let start = range.start + at + 2;
        if let Some(address) = place(&dest_url)
            && start >= copied
        {
            moved.push_str(&markdown[copied..start]);
            moved.push_str(&address);
            copied = start + dest_url.len();
        }
    }
    moved.push_str(&markdown[copied..]);
    moved
}

/// HTML of the body of a page. `source` gives the address of an image that is already cropped.
/// HTML written in the text is shown as text, except for underlining.
#[must_use]
pub fn to_html(markdown: &str, mut source: impl FnMut(&str) -> Option<String>) -> String {
    let mut events = Vec::new();
    // Address, caption and name.
    let mut image: Option<[String; 3]> = None;
    let mut in_table = false;
    for event in Parser::new_ext(markdown, FLAGS) {
        match event {
            Event::Start(Tag::Table(_)) => in_table = true,
            Event::End(TagEnd::Table) => in_table = false,
            _ => {}
        }
        match (event, &mut image) {
            (
                Event::Start(Tag::Image {
                    dest_url, title, ..
                }),
                None,
            ) => {
                image = Some([dest_url.into_string(), title.into_string(), String::new()]);
            }
            (Event::End(TagEnd::Image), Some(_)) => {
                let [src, caption, name] = image.take().unwrap_or_default();
                let figure = figure(&src, &caption, &name, source(&src));
                events.push(Event::InlineHtml(figure.into()));
            }
            (Event::Text(text) | Event::Code(text), Some([_, _, name])) => name.push_str(&text),
            (_, Some(_)) => {}
            (Event::InlineHtml(tag), None) if matches!(&*tag, "<u>" | "</u>") => {
                events.push(Event::InlineHtml(tag));
            }
            (Event::InlineHtml(tag), None) if in_table && &*tag == "<br>" => {
                events.push(Event::HardBreak);
            }
            (Event::InlineHtml(tag) | Event::Html(tag), None) => events.push(Event::Text(tag)),
            (event, None) => events.push(event),
        }
    }
    let mut page = String::new();
    html::push_html(&mut page, events.into_iter());
    page
}

fn figure(src: &str, caption: &str, name: &str, address: Option<String>) -> String {
    let (_, look) = ImageLook::read(src);
    let place = match look.align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    };
    let mut figure = format!("<span class=\"figure {place}\">");
    // Writing to a string never fails.
    if let Some(address) = address {
        figure.push_str("<img");
        if let Some(width) = look.width {
            write!(figure, " style=\"width:{}%\"", width.round()).ok();
        }
        let (address, name) = (escape(&address), escape(name));
        write!(figure, " alt=\"{name}\" src=\"{address}\">").ok();
    }
    if !caption.is_empty() {
        write!(figure, "<span class=\"caption\">{}</span>", escape(caption)).ok();
    }
    figure + "</span>"
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// PNG of the visible part of an image file, turned the way it is shown. `None` if the file cannot
/// be read as an image.
#[must_use]
pub fn visible_png(file: &[u8], shown: Crop) -> Option<Vec<u8>> {
    let reader = ImageReader::new(Cursor::new(file));
    let mut decoder = reader.with_guessed_format().ok()?.into_decoder().ok()?;
    let turn = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(turn);
    let (x, y) = shown.pixels(image.width() as usize, image.height() as usize);
    let [left, top, width, height] =
        [x.start, y.start, x.len(), y.len()].map(|size| u32::try_from(size).unwrap_or(u32::MAX));
    let mut png = Cursor::new(Vec::new());
    image
        .crop_imm(left, top, width, height)
        .write_to(&mut png, ImageFormat::Png)
        .ok()?;
    Some(png.into_inner())
}

#[cfg(test)]
mod tests {
    use image::{GenericImageView as _, Rgba, RgbaImage};

    use super::*;

    #[test]
    fn only_image_addresses_move() {
        let note = "`resim:a.png` ![resim:a.png](resim:a.png?en=50&hiza=orta \"resim:a.png\")\n\n\
            - ![](resim:b.jpg)\n\n```\n![](resim:a.png)\n```\n";
        let moved = relink_images(note, |src| {
            let (name, _) = ImageLook::read(src);
            (name == "resim:a.png").then(|| "Not%20resimleri/a.png".into())
        });
        assert_eq!(
            moved,
            "`resim:a.png` ![resim:a.png](Not%20resimleri/a.png \"resim:a.png\")\n\n\
            - ![](resim:b.jpg)\n\n```\n![](resim:a.png)\n```\n"
        );
    }

    #[test]
    fn written_html_is_shown_as_text() {
        let page = to_html(
            "bir <u>iki</u> <img src=x>\n\n<script>kod()</script>",
            |_| None,
        );
        assert!(page.contains("bir <u>iki</u> &lt;img src=x&gt;"), "{page}");
        assert!(
            page.contains("&lt;script&gt;kod()&lt;/script&gt;"),
            "{page}"
        );
    }

    #[test]
    fn a_line_break_of_a_cell_is_one() {
        let page = to_html("| a<br>b |\n| ---: |\n\nc<br>d", |_| None);
        assert!(
            page.contains("<th style=\"text-align: right\">a<br />"),
            "{page}"
        );
        assert!(page.contains("c&lt;br&gt;d"), "{page}");
    }

    #[test]
    fn an_image_keeps_its_width_side_and_caption() {
        let page = to_html(
            "![*kedi*](resim:a.png?en=50&hiza=orta \"Alt & yazı\")",
            |_| Some("data:x".into()),
        );
        let wanted = "<p><span class=\"figure center\"><img style=\"width:50%\" alt=\"kedi\" \
            src=\"data:x\"><span class=\"caption\">Alt &amp; yazı</span></span></p>\n";
        assert_eq!(page, wanted);
    }

    #[test]
    fn the_hidden_part_is_not_exported() {
        let image = RgbaImage::from_fn(4, 2, |x, y| Rgba([x as u8 * 10, y as u8 * 10, 0, 255]));
        let mut file = Cursor::new(Vec::new());
        image.write_to(&mut file, ImageFormat::Png).unwrap();
        let shown = Crop {
            left: 0.5,
            top: 0.5,
            right: 1.0,
            bottom: 1.0,
        };
        let png = visible_png(file.get_ref(), shown).unwrap();
        let kept = image::load_from_memory(&png).unwrap();
        assert_eq!(kept.dimensions(), (2, 1));
        assert_eq!(kept.get_pixel(0, 0), Rgba([20, 10, 0, 255]));
        assert!(visible_png(b"yazi", shown).is_none());
    }
}
