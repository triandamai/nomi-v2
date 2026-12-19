//! Files people attach to their messages (`routes/attachments.rs`): uploading one from the
//! composer, deleting one that was never sent, an image's small preview, and any file's content.

use bytes::Bytes;
use reqwest::header::CONTENT_TYPE;
use reqwest::Method;
use serde::Deserialize;

use super::{Services, NO_BODY};
use crate::error::NomiError;
use crate::network::http;

const ATTACHMENTS: &str = "attachments";
const PREVIEW: &str = "preview";
const CONTENT: &str = "content";
/// The file's name, %-encoded the way the browser's `encodeURIComponent` writes it.
const FILE_NAME_HEADER: &str = "x-file-name";
/// `voice` for a composer voice note; absent for any other file.
const KIND_HEADER: &str = "x-attachment-kind";
/// What a file with no known type is sent as (the browser does the same).
const UNKNOWN_MIME: &str = "application/octet-stream";

/// A file the backend took (`AttachmentResponse`): what the composer's chip and the message tag
/// need. `kind` is the backend's (`pdf`, `image`, `spreadsheet`, …); `reference` is the
/// `<attachment …/>` tag a message carries to point at it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct AttachmentRef {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub mime: String,
    pub size: u64,
    #[serde(default)]
    pub reference: String,
}

/// `encodeURIComponent`: every byte of the UTF-8 name %-encoded except the unreserved marks the
/// browser leaves alone, so the backend's decoding reads back the same name.
fn encode_uri_component(text: &str) -> String {
    const KEPT: &[u8] = b"-_.!~*'()";
    let mut out = String::with_capacity(text.len());
    for &byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || KEPT.contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

impl Services {
    /// `POST /api/attachments`: the raw file as the body, its name %-encoded in `X-File-Name`.
    pub async fn upload_attachment(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        kind: Option<&str>,
    ) -> Result<AttachmentRef, NomiError> {
        let url = self.auth.api_url(&[ATTACHMENTS]);
        let content_type = if mime.trim().is_empty() {
            UNKNOWN_MIME
        } else {
            mime
        };
        let encoded = encode_uri_component(name);
        // A retry after a refreshed sign-in sends the same body: shared, not copied.
        let body = Bytes::from(bytes);
        let response = self
            .auth
            .send(|client| {
                let request = client
                    .post(url.clone())
                    .header(CONTENT_TYPE, content_type)
                    .header(FILE_NAME_HEADER, encoded.as_str())
                    .body(body.clone());
                match kind {
                    Some(kind) => request.header(KIND_HEADER, kind),
                    None => request,
                }
            })
            .await?;
        http::json(response).await
    }

    /// `DELETE /api/attachments/:id`: a file taken out of the composer before it was sent.
    pub async fn discard_attachment(&self, id: &str) -> Result<(), NomiError> {
        self.call(Method::DELETE, &[ATTACHMENTS, id], NO_BODY).await
    }

    /// A small preview of an attached image, as the encoded image (JPEG, PNG or WebP).
    pub async fn attachment_preview(&self, id: &str) -> Result<Vec<u8>, NomiError> {
        self.get_bytes(&[ATTACHMENTS, id, PREVIEW]).await
    }

    /// An attached file's content as uploaded.
    pub async fn attachment_content(&self, id: &str) -> Result<Vec<u8>, NomiError> {
        self.get_bytes(&[ATTACHMENTS, id, CONTENT]).await
    }
}

#[cfg(test)]
mod tests {
    use super::encode_uri_component;

    #[test]
    fn encodes_a_name_as_encode_uri_component_does() {
        assert_eq!(
            encode_uri_component("Struk Kopi #3 (ok)!.jpg"),
            "Struk%20Kopi%20%233%20(ok)!.jpg"
        );
        assert_eq!(
            encode_uri_component("café–1.pdf"),
            "caf%C3%A9%E2%80%931.pdf"
        );
        assert_eq!(encode_uri_component("a/b?c=d&e"), "a%2Fb%3Fc%3Dd%26e");
    }
}
