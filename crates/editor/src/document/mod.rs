//! Block-based document model, with no dependency on a GUI toolkit.
//!
//! The model mirrors the ProseMirror/TipTap shape (`type`, `attrs`, `content`, `marks`, `text`)
//! so that an existing JSON document round-trips losslessly: unknown nodes and marks are kept
//! as is ([`Kind::Other`], [`MarkKind::Other`]).
//!
//! Known limitations: only the `type`, `attrs`, `content`, `marks` and `text` keys are read; any
//! other key is ignored when parsing. An empty `attrs` or `content` written explicitly in the
//! source is preserved as is.

#![warn(missing_docs)]

mod edit;
mod error;
mod export;
mod image;
mod markdown;
mod markdown_import;
mod model;
mod text;
mod tiptap;

pub use edit::{
    BlockCommand, Editor, Format, Match, Pos, Selection, TableEdit, TableTemplate,
    looks_like_markdown,
};
pub use error::Error;
pub use export::{relink_images, to_html, visible_png};
pub use image::{Align, Crop, ImageLook, MIN_WIDTH};
pub use markdown::{Flavor, MarkdownOptions};
pub use model::{Kind, Mark, MarkKind, Node};
