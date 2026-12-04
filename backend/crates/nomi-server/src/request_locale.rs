//! The language a device asks for (`Accept-Language`, sent by the native apps), for the request it
//! sends. Someone who picked a language in Account → Language keeps it; for everyone else the
//! backend writes this request's notices and errors in their device's language instead of English
//! (see `nomi_i18n::Locale::preferred`).

use axum::extract::Request;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::middleware::Next;
use axum::response::Response;
use nomi_i18n::Locale;

pub async fn accept_language(request: Request, next: Next) -> Response {
    let locale = request
        .headers()
        .get(ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .and_then(Locale::from_accept_language);
    nomi_i18n::with_request_locale(locale, next.run(request)).await
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use axum::routing::get;
    use axum::Router;
    use http_body_util::BodyExt;
    use nomi_i18n::Locale;
    use tower::ServiceExt;

    async fn answer(accept_language: Option<&str>) -> String {
        let app = Router::new()
            .route("/", get(|| async { Locale::preferred(None).code() }))
            .layer(axum::middleware::from_fn(super::accept_language));
        let mut request = Request::builder().uri("/");
        if let Some(value) = accept_language {
            request = request.header("accept-language", value);
        }
        let response = app.oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
        String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    #[tokio::test]
    async fn a_request_is_answered_in_the_language_its_device_asks_for() {
        assert_eq!(answer(Some("id")).await, "id");
        assert_eq!(answer(Some("id-ID,id;q=0.9,en;q=0.8")).await, "id");
        assert_eq!(answer(Some("fr")).await, "en");
        assert_eq!(answer(None).await, "en");
    }
}
