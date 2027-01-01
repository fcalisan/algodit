//! Blok editör: Markdown okur, biçimli gösterir, Markdown yazar.
//!
//! `github.com/mattrbdr/gpui-editor-ui` (MIT, commit `6bff992`) buraya alınıp
//! Algodit'e uyarlandı. `document/` özgün `gpui-editor-core` crate'idir ve
//! arayüzü bilmez; kalanı `gpui-editor-ui` crate'idir.
//!
//! Özgün koddan farkları:
//! - Mac kısayolları, Türkçe yazılar, Türkçe klavyedeki ölü tuşlar.
//! - Düz köşeler, gölgesiz ve pencereden taşmayan menüler; öğe yokken açılmayan
//!   `[[` menüsü; imleç başka yere gidince kapanan `/` menüsü.
//! - Markdown'a yazılan her biçim geri okunur: altı çizili, üst üste binen ve
//!   harfe bitişik biçimler. `markdown.rs` yazdığını okuyup denetler. Bilinen
//!   tek istisna: içi yalnızca ters tırnak olan koda bitişik ikinci bir kod.
//! - Art arda gelen iki liste birleşmez; ikincisi `*` ya da `1)` ile yazılır.
//! - Boş satırda Enter ve satır başında Backspace listeden, alıntıdan çıkarır;
//!   dışarı alınan madde sırasını korur.
//! - `toggle_format` ve `has_format`: araç çubuğu için. Liste ve alıntı, seçili
//!   satırların hepsine uygulanır.
//! - Bölünen uzun satırlarda imleç doğru satırda durur.
//! - Resimler (`view/images.rs`): seçme, genişlik, yaslama, kırpma, alt yazı,
//!   yapıştırma ve bırakma. Görünümü adresin sonunda durur (`document/image.rs`).
//!   Çift tıklanan resmi uygulama büyük gösterir (`view/preview.rs`).
//!   Yazının arasındaki resim çizilmez, işaret olarak kalır. `offer_images`
//!   resmi `/` menüsünden kaldırır: kasa notunda resim yoktur. Seçili resim
//!   panoya PNG olarak, göründüğü kadarıyla gider; nota geri yapıştırılınca adresi
//!   ve görünümü aynı kalır.
//! - Tablolar (`document/edit/tables.rs`, `table.rs`): hücre, yazı bloğudur. Markdown'da
//!   GFM tablosudur, hücredeki satır sonu `<br>` olur. Silme, yapıştırma ve biçimler
//!   hücreleri birleştirmez, satırları eksiltmez.
//! - Şemalar resim gibi durur, çizimi uygulama verir. `/` menüsündeki Şema
//!   `DrawingWanted` gönderir, `reload_image` değişen şemayı yeniden ister; yenisi
//!   gelene kadar eskisi görünür. Ekran ölçeği değişince de yeniden istenir.
//! - Dışa aktarma (`document/export.rs`): Markdown'dan HTML, resimlerin taşınması
//!   ve görünen kısımlarının PNG'si.
//! - Kopyalanan ve kesilen her şey `set_clipboard_writer` ile verilen yazıcıdan
//!   geçer; verilmezse panoya düz yazılır. O yazıcı biçim işaretini taşımaz: biçimli
//!   yazı yalnızca kopyalandığı nota biçimiyle geri yapıştırılır.
//! - Bağlantı ekleme kısayolu (`⌘K`) yok; yapıştırılan adres bağlantı olur.
//! - Bağlantı `⌘` istemeden, yazısına tıklayınca açılır. Çevresindeki boş yer
//!   ona sayılmaz: orada tıklama yalnızca imleci taşır.

mod a11y;
pub mod document;
mod keys;
mod render;
mod table;
mod view;
mod visible;

pub use keys::bind_keys;
pub use view::{
    CheckboxView, ClipboardWriter, EditorEvent, EditorLabels, EditorTheme, EditorView, EmbedCard,
    ImageInput, ImagePreview, ImageResolver, MentionItem, SelectedImage,
};
