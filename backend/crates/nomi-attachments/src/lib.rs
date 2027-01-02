//! Files people attach in chat, before any model sees them: what a file really is (from its
//! bytes, not its name), how big it may be, the reference a message carries for it, and the text
//! that can be read out of it on the server (documents, spreadsheets, slides, PDFs) plus a small
//! preview of an image. Reading images, audio and video takes a model; that happens in the
//! attachment worker (nomi-server) and the turn (nomi-agent-core::attachments).

pub mod accepted;
pub mod extract;
pub mod kind;
pub mod limits;
pub mod made;
mod cut_out;
mod made_by_ai;
pub mod read_result;
pub mod reference;

pub use cut_out::{cut_out, shown_on_grey, MOST_BYTES_OF_A_CUT_OUT};
pub use extract::{extract, light_jpeg, sides, small_jpeg, Extracted};
pub use kind::{sniff, Kind, Sniffed};
pub use limits::Limits;
pub use reference::{parse_references, write_reference, Reference};
