use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use chrono::{DateTime, Utc};
use nomi_agent_core::design_library::{DesignLibrary, DesignNote, SharedDesignLibrary, TasteCard};
use nomi_agent_core::ToolMedia;
use nomi_agent_design::library::{closest_reference, taste_fonts, Mode};
use reqwest::header::{ETAG, IF_NONE_MATCH};
use reqwest::StatusCode;
use serde::Deserialize;
use sqlx::types::Json;
use sqlx::PgPool;

use crate::mcp_ops::ReferenceSite;

const LOOK_AGAIN_AFTER_MINUTES: i32 = 60;
const TRY_AGAIN_AFTER_MINUTES: i32 = 5;
const PICTURE_SIDE: u32 = 1024;

type Designs = Arc<Vec<DesignNote>>;

#[derive(Deserialize)]
struct Answer {
    designs: Vec<DesignNote>,
}

#[derive(Clone)]
pub struct KeptDesignLibrary {
    pool: PgPool,
    site: Option<ReferenceSite>,
    http: reqwest::Client,
    in_memory: Arc<Mutex<Option<(DateTime<Utc>, Designs)>>>,
}

impl KeptDesignLibrary {
    pub fn new(pool: PgPool, site: Option<ReferenceSite>) -> Self {
        Self { pool, site, http: reqwest::Client::new(), in_memory: Arc::default() }
    }

    pub fn shared(pool: PgPool) -> SharedDesignLibrary {
        Arc::new(Self::new(pool, ReferenceSite::from_env()))
    }

    async fn kept(&self) -> Result<(Designs, bool), sqlx::Error> {
        let (kept_at, is_due): (Option<DateTime<Utc>>, bool) = sqlx::query_as("SELECT kept_at, next_look_at <= now() FROM design_library").fetch_one(&self.pool).await?;
        let Some(kept_at) = kept_at else { return Ok((Designs::default(), is_due)) };
        let remembered = self.in_memory.lock().unwrap().clone().filter(|(at, _)| *at == kept_at);
        if let Some((_, designs)) = remembered {
            return Ok((designs, is_due));
        }
        let (kept_at, Json(designs)): (DateTime<Utc>, Json<Vec<DesignNote>>) = sqlx::query_as("SELECT kept_at, designs FROM design_library").fetch_one(&self.pool).await?;
        let designs = Arc::new(designs);
        *self.in_memory.lock().unwrap() = Some((kept_at, designs.clone()));
        Ok((designs, is_due))
    }

    pub async fn look_again(&self) -> Result<(), String> {
        let Some(site) = &self.site else { return Ok(()) };
        let my_turn: Option<Option<String>> =
            sqlx::query_scalar("UPDATE design_library SET next_look_at = now() + make_interval(mins => $1) WHERE next_look_at <= now() RETURNING etag")
                .bind(TRY_AGAIN_AFTER_MINUTES)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        let Some(etag) = my_turn else { return Ok(()) };
        let changed = self.ask(site, etag).await?;
        let (designs, etag) = changed.unzip();
        sqlx::query(
            "UPDATE design_library SET next_look_at = now() + make_interval(mins => $1), designs = COALESCE($2, designs), \
             etag = CASE WHEN $2 IS NULL THEN etag ELSE $3 END, kept_at = CASE WHEN $2 IS NULL THEN kept_at ELSE now() END",
        )
        .bind(LOOK_AGAIN_AFTER_MINUTES)
        .bind(designs.map(Json))
        .bind(etag.flatten())
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn ask(&self, site: &ReferenceSite, etag: Option<String>) -> Result<Option<(Vec<DesignNote>, Option<String>)>, String> {
        let mut request = self.http.get(site.notes_url()).bearer_auth(&site.key).timeout(site.answers_within);
        if let Some(etag) = etag {
            request = request.header(IF_NONE_MATCH, etag);
        }
        let response = request.send().await.map_err(|e| e.without_url().to_string())?;
        if response.status() == StatusCode::NOT_MODIFIED {
            return Ok(None);
        }
        let response = response.error_for_status().map_err(|e| e.without_url().to_string())?;
        let etag = response.headers().get(ETAG).and_then(|etag| etag.to_str().ok()).map(str::to_string);
        let Answer { designs } = response.json().await.map_err(|e| e.without_url().to_string())?;
        if designs.is_empty() {
            return Err("the library sent no designs".to_string());
        }
        Ok(Some((designs, etag)))
    }

    async fn ask_for_picture(&self, site: &ReferenceSite, design_id: &str) -> Result<Vec<u8>, String> {
        let request = self.http.get(site.picture_url(design_id)).bearer_auth(&site.key).timeout(site.answers_within);
        let response = request.send().await.and_then(|response| response.error_for_status()).map_err(|e| e.without_url().to_string())?;
        let bytes = response.bytes().await.map_err(|e| e.without_url().to_string())?;
        let made_ready = tokio::task::spawn_blocking(move || nomi_attachments::small_jpeg(&bytes, PICTURE_SIDE)).await.map_err(|e| e.to_string())?;
        made_ready.ok_or_else(|| "it is not a picture".to_string())
    }

    async fn look_again_or_say_why(&self) {
        if let Err(problem) = self.look_again().await {
            tracing::warn!(%problem, "the design library could not be copied");
        }
    }
}

fn is_design_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
}

#[async_trait]
impl DesignLibrary for KeptDesignLibrary {
    async fn designs(&self) -> Designs {
        let kept = async {
            let (designs, is_due) = self.kept().await?;
            if is_due && designs.is_empty() {
                self.look_again_or_say_why().await;
                return Ok(self.kept().await?.0);
            }
            if is_due {
                let library = self.clone();
                tokio::spawn(async move { library.look_again_or_say_why().await });
            }
            Ok::<_, sqlx::Error>(designs)
        };
        kept.await.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "the kept design library could not be read");
            Designs::default()
        })
    }

    fn closest_card(&self, about: &str, seen: &[String]) -> Option<TasteCard> {
        let seen: Vec<&str> = seen.iter().map(String::as_str).collect();
        closest_reference(about, "", Mode::Light, &seen).map(|card| TasteCard { name: card.name.to_string(), text: card.text.to_string() })
    }

    fn fonts(&self) -> Vec<String> {
        taste_fonts()
    }

    async fn picture(&self, design_id: &str, name: String) -> Option<ToolMedia> {
        let site = self.site.as_ref().filter(|_| is_design_id(design_id))?;
        match self.ask_for_picture(site, design_id).await {
            Ok(jpeg) => Some(ToolMedia { media_type: "image/jpeg".to_string(), data: STANDARD.encode(jpeg), name }),
            Err(problem) => {
                tracing::warn!(%design_id, %problem, "a design came without its picture");
                None
            }
        }
    }
}
