//! Images Sora made for a chat (`generate_image`). Their bytes live in the blob store under the
//! chat; a version of the chat's previews (a deck, a video, an asset) uses one as
//! `_images/<file>`, and the preview route serves it from there for that version's chat only.

use uuid::Uuid;

/// How a version's pages refer to the chat's images.
pub const PREFIX: &str = "_images/";

/// The image types kept: (extension, MIME type).
const TYPES: [(&str, &str); 3] = [("jpg", "image/jpeg"), ("png", "image/png"), ("webp", "image/webp")];

/// A new file name for an image of `mime`: a fresh id and the type's extension (jpeg otherwise).
pub fn new_file_name(mime: &str) -> String {
    let extension = TYPES.iter().find(|(_, m)| *m == mime).map(|(e, _)| *e).unwrap_or("jpg");
    format!("{}.{extension}", Uuid::new_v4())
}

/// Where the chat's image `file` is kept in the blob store.
pub fn key(session_id: Uuid, file: &str) -> String {
    format!("design-images/{session_id}/{file}")
}

/// The app's address for the chat's image `file`, shown in the chat to the people who can open it.
pub fn url(session_id: Uuid, file: &str) -> String {
    format!("/design-images/{session_id}/{file}")
}

/// How a page names the image `file`.
pub fn path_in_version(file: &str) -> String {
    format!("{PREFIX}{file}")
}

/// The image file a page's `path` names, when it names one: a plain lowercase id and a kept
/// extension, so a path can never reach outside the chat's images.
pub fn file_of(path: &str) -> Option<&str> {
    let file = path.strip_prefix(PREFIX)?;
    let (stem, extension) = file.rsplit_once('.')?;
    let plain = !stem.is_empty() && stem.chars().all(|c| (c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) || c == '-');
    (plain && TYPES.iter().any(|(e, _)| *e == extension)).then_some(file)
}

/// The MIME type of a kept image's `file`.
pub fn content_type(file: &str) -> &'static str {
    let extension = file.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    TYPES.iter().find(|(e, _)| *e == extension).map(|(_, m)| *m).unwrap_or("image/jpeg")
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn a_chats_image_is_kept_under_the_chat_and_named_in_its_versions() {
        let chat = Uuid::nil();
        let file = new_file_name("image/jpeg");
        assert!(file.ends_with(".jpg") && file.len() == 36 + 4, "{file}");
        assert_eq!(key(chat, &file), format!("design-images/{chat}/{file}"));
        assert_eq!(path_in_version(&file), format!("_images/{file}"));
        assert!(new_file_name("image/png").ends_with(".png") && new_file_name("image/webp").ends_with(".webp"));
        assert!(new_file_name("image/heic").ends_with(".jpg"), "anything else is kept as the jpeg asked for");
        assert_eq!(url(chat, &file), format!("/design-images/{chat}/{file}"), "the app's address for the chat's image");
    }

    #[test]
    fn only_a_plain_image_name_under_the_prefix_is_one() {
        let file = new_file_name("image/png");
        assert_eq!(file_of(&format!("_images/{file}")), Some(file.as_str()));
        for not in ["_images/../secret.png", "_images/a/b.png", "_images/x.svg", "_images/.png", "images/x.png", "index.html", "_images/UPPER.PNG"] {
            assert_eq!(file_of(not), None, "{not}");
        }
        assert_eq!(content_type(&file), "image/png");
        assert_eq!(content_type("a.jpg"), "image/jpeg");
        assert_eq!(content_type("a.webp"), "image/webp");
    }
}
