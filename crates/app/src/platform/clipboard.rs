//! Kasadan kopyalananın panosu. Yazı bu Mac'te kalır, pano geçmişi tutan
//! programlardan gizlenmesi istenir ve sonra silinir.

#[cfg(target_os = "macos")]
mod imp {
    use objc2_app_kit::{NSPasteboard, NSPasteboardContentsOptions, NSPasteboardTypeString};
    use objc2_foundation::{NSString, ns_string};

    /// Panonun yazıdan sonraki sayısı; pano her değiştiğinde artar.
    pub struct Copied(isize);

    /// Yazıyı ilk seferde korumalı koyar. Konamadıysa boştur.
    pub fn copy_secret(text: &str) -> Option<Copied> {
        write(&NSPasteboard::generalPasteboard(), text)
    }

    /// Panoda hâlâ o yazı varsa siler; içini okumaz.
    pub fn clear(copied: &Copied) {
        clear_on(&NSPasteboard::generalPasteboard(), copied);
    }

    fn write(board: &NSPasteboard, text: &str) -> Option<Copied> {
        // Yazı iPhone'un panosuna gitmesin.
        board.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
        // İşaret yazıdan önce konur: arada bakan program yazıyı işaretsiz görmez.
        let marked =
            board.setString_forType(ns_string!(""), ns_string!("org.nspasteboard.ConcealedType"));
        // SAFETY: AppKit'in değişmeyen sabiti.
        let plain = unsafe { NSPasteboardTypeString };
        let written = marked && board.setString_forType(&NSString::from_str(text), plain);
        written.then(|| Copied(board.changeCount()))
    }

    fn clear_on(board: &NSPasteboard, copied: &Copied) {
        if board.changeCount() == copied.0 {
            board.clearContents();
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub struct Copied;

    pub fn copy_secret(_: &str) -> Option<Copied> {
        None
    }

    pub fn clear(_: &Copied) {}
}

pub use imp::{Copied, clear, copy_secret};
