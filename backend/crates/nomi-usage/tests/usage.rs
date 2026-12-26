use std::sync::Arc;

use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_llm::{ContentBlock, LlmProvider, LlmRequest, LlmResponse, StopReason};
use nomi_test_support::FakeLlmProvider;
use nomi_usage::{MeteredProvider, ModelTag};

async fn person(pool: &PgPool, timezone: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO user_preferences (user_id, timezone) VALUES ($1, $2)").bind(id).bind(timezone).execute(pool).await.unwrap();
    id
}

/// An admin model at $3 / $15 per million input / output tokens.
async fn priced_model(pool: &PgPool, admin: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, is_default, updated_by, input_usd_per_mtok, output_usd_per_mtok) \
         VALUES ('Nomi Standard', 'anthropic', 'claude-x', '\\x00', true, $1, 3, 15) RETURNING id",
    )
    .bind(admin)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn reply(input_tokens: u32, output_tokens: u32) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: "hi".into() }], stop_reason: StopReason::EndTurn, input_tokens, output_tokens }
}

fn request() -> LlmRequest {
    LlmRequest { system: None, messages: vec![], tools: vec![], max_tokens: 100, enable_reasoning: false, reasoning_effort: Default::default() }
}

/// Runs one call through the metered provider, reading the whole stream as the engine does.
async fn call(provider: &MeteredProvider) {
    let mut events = provider.complete_stream(request()).await.unwrap();
    while events.next().await.is_some() {}
}

fn tag(admin_model_id: Option<Uuid>, own_key: bool) -> ModelTag {
    ModelTag { admin_model_id, own_key, label: "Nomi Standard".into(), provider: "anthropic".into(), model_id: "claude-x".into(), connection_id: None }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_metered_provider_names_its_model_as_the_person_picks_it(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let provider = MeteredProvider::new(Arc::new(FakeLlmProvider::sequence(vec![])), pool.clone(), ana, tag(None, true));
    assert_eq!(provider.model_label().as_deref(), Some("Nomi Standard"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_call_is_metered_and_priced_by_its_model(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    allowance(&pool, ana, 10_000_000).await;
    let inner = Arc::new(FakeLlmProvider::sequence(vec![reply(1_000_000, 100_000), reply(200_000, 0)]));
    let provider = MeteredProvider::new(inner, pool.clone(), ana, tag(Some(model), false));
    call(&provider).await;
    call(&provider).await;

    let usage = nomi_usage::month(&pool, ana, None).await.unwrap();
    assert_eq!(usage.tokens_used, 1_300_000);
    assert_eq!((usage.input_tokens, usage.output_tokens, usage.calls), (1_200_000, 100_000, 2));
    // 1.2M in at $3 + 0.1M out at $15
    assert!((usage.spend_usd - 5.1).abs() < 1e-9, "{}", usage.spend_usd);
    assert_eq!(usage.by_model.len(), 1);
    assert_eq!(usage.by_model[0].label, "Nomi Standard");
    assert_eq!(usage.by_day.len(), 1);
    assert_eq!(nomi_usage::brief(&pool, ana).await.unwrap().tokens_used, 1_300_000);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_persons_own_key_counts_as_usage_but_not_spend_or_allowance(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let inner = Arc::new(FakeLlmProvider::success(reply(5_000, 1_000)));
    call(&MeteredProvider::new(inner, pool.clone(), ana, tag(None, true))).await;

    let usage = nomi_usage::month(&pool, ana, None).await.unwrap();
    assert_eq!((usage.tokens_used, usage.own_key_tokens, usage.spend_usd), (0, 6_000, 0.0));
    assert_eq!(usage.by_model[0].source, "own_key");
}

#[sqlx::test(migrations = "../../migrations")]
async fn months_follow_the_persons_timezone_and_stay_private(pool: PgPool) {
    let ana = person(&pool, "Asia/Jakarta").await;
    let budi = person(&pool, "UTC").await;
    // 20:00 UTC on 31 January is already 1 February in Jakarta (UTC+7).
    sqlx::query(
        "INSERT INTO llm_usage (user_id, source, model_label, provider, model_id, input_tokens, output_tokens, created_at) \
         VALUES ($1, 'nomi', 'M', 'fake', 'm', 10, 5, '2026-01-31T20:00:00Z')",
    )
    .bind(ana)
    .execute(&pool)
    .await
    .unwrap();

    let february = nomi_usage::month(&pool, ana, Some("2026-02")).await.unwrap();
    assert_eq!((february.month.as_str(), february.tokens_used), ("2026-02", 15));
    assert_eq!(february.by_day[0].date, "2026-02-01");
    assert_eq!(nomi_usage::month(&pool, ana, Some("2026-01")).await.unwrap().tokens_used, 0);
    assert_eq!(nomi_usage::month(&pool, budi, Some("2026-02")).await.unwrap().tokens_used, 0, "only your own usage");
    // Anything that isn't YYYY-MM falls back to this month.
    let current = nomi_usage::month(&pool, ana, Some("Feb")).await.unwrap();
    assert_eq!(current.month, current.current_month);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_call_records_nothing(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let provider = MeteredProvider::new(Arc::new(FakeLlmProvider::failure("down")), pool.clone(), ana, tag(None, false));
    assert!(provider.complete_stream(request()).await.is_err());
    assert_eq!(nomi_usage::month(&pool, ana, None).await.unwrap().calls, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_renamed_model_keeps_its_usage_together_under_its_new_name(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    let inner = Arc::new(FakeLlmProvider::sequence(vec![reply(100, 10), reply(200, 20)]));
    let provider = MeteredProvider::new(inner, pool.clone(), ana, tag(Some(model), false));
    call(&provider).await;
    sqlx::query("UPDATE admin_llm_models SET label = 'Nomi Fast' WHERE id = $1").bind(model).execute(&pool).await.unwrap();
    // The tag a later turn builds carries the new name.
    let inner = Arc::new(FakeLlmProvider::success(reply(200, 20)));
    let renamed = ModelTag { label: "Nomi Fast".into(), ..tag(Some(model), false) };
    call(&MeteredProvider::new(inner, pool.clone(), ana, renamed)).await;

    let usage = nomi_usage::month(&pool, ana, None).await.unwrap();
    assert_eq!(usage.by_model.len(), 1, "{:?}", usage.by_model);
    assert_eq!(usage.by_model[0].admin_model_id, Some(model));
    assert_eq!(usage.by_model[0].label, "Nomi Fast");
    assert_eq!((usage.by_model[0].tokens, usage.by_model[0].calls), (330, 2));
}

#[sqlx::test(migrations = "../../migrations")]
async fn switching_models_shows_each_one_and_a_deleted_model_keeps_its_rows(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let gemini = priced_model(&pool, ana).await;
    let deepseek: Uuid = sqlx::query_scalar(
        "INSERT INTO admin_llm_models (label, provider, model_id, api_key_encrypted, is_default, updated_by) \
         VALUES ('DeepSeek', 'deepseek', 'deepseek-chat', '\\x00', false, $1) RETURNING id",
    )
    .bind(ana)
    .fetch_one(&pool)
    .await
    .unwrap();
    call(&MeteredProvider::new(Arc::new(FakeLlmProvider::success(reply(100, 10))), pool.clone(), ana, tag(Some(gemini), false))).await;
    let deepseek_tag = ModelTag { admin_model_id: Some(deepseek), own_key: false, label: "DeepSeek".into(), provider: "deepseek".into(), model_id: "deepseek-chat".into(), connection_id: None };
    call(&MeteredProvider::new(Arc::new(FakeLlmProvider::success(reply(500, 50))), pool.clone(), ana, deepseek_tag)).await;

    let usage = nomi_usage::month(&pool, ana, None).await.unwrap();
    let labels: Vec<&str> = usage.by_model.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels, ["DeepSeek", "Nomi Standard"]);

    sqlx::query("DELETE FROM admin_llm_models WHERE id = $1").bind(deepseek).execute(&pool).await.unwrap();
    let report = nomi_usage::admin::report(&pool, None, None).await.unwrap();
    let gone = report.models.iter().find(|m| m.admin_model_id == Some(deepseek)).expect("a deleted model's usage stays");
    assert!(gone.deleted);
    assert_eq!((gone.label.as_str(), gone.tokens, gone.people), ("DeepSeek", 550, 1));
    assert_eq!(report.chat.tokens, 660);
    assert_eq!(report.chat.people, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn embeddings_are_metered_with_the_providers_count_or_an_estimate(pool: PgPool) {
    use nomi_embedding::EmbeddingProvider;
    let ana = person(&pool, "UTC").await;
    let fake: Arc<dyn EmbeddingProvider> = Arc::new(nomi_embedding::fake::FakeEmbeddingProvider);
    let metered = nomi_usage::MeteredEmbeddingProvider::new(fake, pool.clone(), Some(ana));
    metered.embed("twelve chars").await.unwrap();
    metered.embed_for_query("hi").await.unwrap();
    nomi_usage::embedding::record(&pool, None, "openai", "text-embedding-3-small", 42, false).await.unwrap();

    let report = nomi_usage::admin::report(&pool, None, Some(("openai", "text-embedding-3-small"))).await.unwrap();
    // The fake provider reports no count: 12 chars ≈ 3 tokens, 2 chars ≈ 1.
    assert_eq!((report.embedding.tokens, report.embedding.calls, report.embedding.estimated_calls), (46, 3, 2));
    let openai = report.embedding_models.iter().find(|m| m.provider == "openai").unwrap();
    assert!(openai.current);
    assert_eq!((openai.tokens, openai.estimated_calls), (42, 0));
    assert!(!report.embedding_models.iter().find(|m| m.provider == "fake").unwrap().current);
    assert_eq!(report.by_day.iter().map(|d| d.embedding_tokens).sum::<i64>(), 46);
    // Embeddings never count toward a person's chat allowance.
    assert_eq!(nomi_usage::brief(&pool, ana).await.unwrap().tokens_used, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn cached_input_is_priced_at_the_cached_price(pool: PgPool) {
    use nomi_llm::{LlmEventStream, StreamEvent};
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    sqlx::query("UPDATE admin_llm_models SET cached_input_usd_per_mtok = 0.3 WHERE id = $1").bind(model).execute(&pool).await.unwrap();

    /// Streams a reply whose input was mostly served from the prompt cache.
    struct Cached;
    #[async_trait::async_trait]
    impl LlmProvider for Cached {
        async fn complete_stream(&self, _request: LlmRequest) -> Result<LlmEventStream, nomi_llm::LlmError> {
            Ok(Box::pin(futures_util::stream::iter(vec![
                Ok(StreamEvent::CacheUsage { cached_input_tokens: 800_000 }),
                Ok(StreamEvent::Done { stop_reason: StopReason::EndTurn, input_tokens: 1_000_000, output_tokens: 0 }),
            ])))
        }
    }
    call(&MeteredProvider::new(Arc::new(Cached), pool.clone(), ana, tag(Some(model), false))).await;

    let (cached, cost): (i32, f64) = sqlx::query_as("SELECT cached_input_tokens, cost_usd::float8 FROM llm_usage").fetch_one(&pool).await.unwrap();
    assert_eq!(cached, 800_000);
    // 0.2M uncached at $3 + 0.8M cached at $0.30
    assert!((cost - 0.84).abs() < 1e-9, "{cost}");
    // Toward the allowance, cached input counts at a tenth: 0.2M + 0.8M × 0.1.
    assert_eq!(nomi_usage::brief(&pool, ana).await.unwrap().tokens_used, 280_000);
    let month = nomi_usage::month(&pool, ana, None).await.unwrap();
    assert_eq!((month.tokens_used, month.input_tokens, month.cached_input_tokens), (280_000, 1_000_000, 800_000));
    assert_eq!(month.by_day[0].tokens, 280_000);
    assert_eq!(month.by_model[0].tokens, 280_000);
}

/// Gives `user_id` an allowance of `tokens` a month on the default plan.
async fn allowance(pool: &PgPool, user_id: Uuid, tokens: i64) {
    sqlx::query("INSERT INTO user_subscriptions (user_id, plan_id, quota_override) SELECT $1, id, $2 FROM plans ORDER BY sort_order LIMIT 1")
        .bind(user_id)
        .bind(tokens)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_call_past_the_allowance_is_refused_even_mid_turn(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    allowance(&pool, ana, 1_000).await;
    // One provider for the whole turn, as the engine holds it: the first call uses it all up.
    let inner = Arc::new(FakeLlmProvider::sequence(vec![reply(900, 200), reply(10, 10)]));
    let provider = MeteredProvider::new(inner, pool.clone(), ana, tag(Some(model), false));
    call(&provider).await;

    let next = provider.complete_stream(request()).await;
    assert!(matches!(next, Err(nomi_llm::LlmError::QuotaExceeded)), "the next round of the same turn stops");
}

#[sqlx::test(migrations = "../../migrations")]
async fn their_own_key_is_never_stopped_by_the_allowance(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    allowance(&pool, ana, 0).await;
    let inner = Arc::new(FakeLlmProvider::sequence(vec![reply(10, 10)]));
    let provider = MeteredProvider::new(inner, pool.clone(), ana, tag(None, true));
    assert!(provider.complete_stream(request()).await.is_ok());
}

async fn key_status(pool: &PgPool, connection: Uuid) -> (String, bool) {
    sqlx::query_as("SELECT key_status, key_checked_at IS NOT NULL FROM llm_provider_connections WHERE id = $1").bind(connection).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_call_keeps_how_its_connections_key_fared(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let connection: Uuid = sqlx::query_scalar(
        "INSERT INTO llm_provider_connections (user_id, provider_id, label, kind, auth_type) VALUES ($1, 'openrouter', 'OpenRouter', 'openrouter', 'api_key') RETURNING id",
    )
    .bind(ana)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(key_status(&pool, connection).await, ("ok".to_string(), false));
    let own = ModelTag { connection_id: Some(connection), ..tag(None, true) };

    let fails = |text: &str| MeteredProvider::new(Arc::new(FakeLlmProvider::failure(text)), pool.clone(), ana, own.clone());
    assert!(fails(r#"openrouter returned 402 Payment Required: {"error":{"message":"more credits"}}"#).complete_stream(request()).await.is_err());
    assert_eq!(key_status(&pool, connection).await, ("balance_empty".to_string(), true));

    // An outage says nothing about the key.
    assert!(fails("openrouter returned 503 Service Unavailable: down").complete_stream(request()).await.is_err());
    assert_eq!(key_status(&pool, connection).await.0, "balance_empty");

    assert!(fails("openrouter returned 401 Unauthorized: no auth").complete_stream(request()).await.is_err());
    assert_eq!(key_status(&pool, connection).await.0, "rejected");

    call(&MeteredProvider::new(Arc::new(FakeLlmProvider::success(reply(10, 5))), pool.clone(), ana, own)).await;
    assert_eq!(key_status(&pool, connection).await, ("ok".to_string(), true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_image_counts_as_a_picture_and_never_as_tokens(pool: PgPool) {
    let ada = person(&pool, "Asia/Jakarta").await;
    let mut conn = pool.acquire().await.unwrap();
    assert!(!nomi_usage::allowance_used_up_in(&mut conn, ada).await.unwrap());

    nomi_usage::record_image(&mut conn, ada, None, "google", "gemini-nano-banana-2.1", 1120, 0.0336).await.unwrap();
    let (provider, model, output, cost, source): (String, String, i32, f64, String) =
        sqlx::query_as("SELECT provider, model_id, output_tokens, cost_usd::float8, source FROM llm_usage WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!((provider.as_str(), model.as_str(), output, source.as_str()), ("google", "gemini-nano-banana-2.1", 1120, "nomi"));
    assert!((cost - 0.0336).abs() < 1e-9, "the image's own price: {cost}");

    let month = nomi_usage::month(&pool, ada, None).await.unwrap();
    assert_eq!(month.tokens_used, 0, "building goes on, whatever the pictures used");
    let pictures = nomi_usage::pictures::this_month(&mut conn, ada).await.unwrap();
    assert_eq!((pictures.used, pictures.left()), (1, i64::from(pictures.limit) - 1));

    let quota = nomi_usage::plans::subscription_for(&pool, ada).await.unwrap().monthly_tokens;
    nomi_usage::record_image(&mut conn, ada, None, "google", "gemini-nano-banana-2.1", quota, 1.0).await.unwrap();
    assert!(!nomi_usage::allowance_used_up_in(&mut conn, ada).await.unwrap());
    assert_eq!(nomi_usage::allowance_used_up(&pool, ada).await.unwrap(), nomi_usage::allowance_used_up_in(&mut conn, ada).await.unwrap(), "both ways of asking agree");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_month_shows_which_crew_member_used_the_tokens(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    let inner = Arc::new(FakeLlmProvider::sequence(vec![reply(100, 10), reply(400, 40), reply(200, 20), reply(5, 5)]));
    let provider = MeteredProvider::new(inner, pool.clone(), ana, tag(Some(model), false));
    nomi_llm::asked_by("chitchat", call(&provider)).await;
    nomi_llm::asked_by("coding", call(&provider)).await;
    nomi_llm::asked_by("coding", call(&provider)).await;
    call(&provider).await;

    let usage = nomi_usage::month(&pool, ana, None).await.unwrap();
    let crew: Vec<(Option<&str>, i64, i64)> = usage.by_crew.iter().map(|c| (c.agent_type.as_deref(), c.tokens, c.calls)).collect();
    assert_eq!(crew, [(Some("coding"), 660, 2), (Some("chitchat"), 110, 1), (None, 10, 1)]);
    let spent: f64 = usage.by_crew.iter().map(|c| c.spend_usd).sum();
    assert!((spent - usage.spend_usd).abs() < 1e-9);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_fix_of_our_own_error_uses_no_allowance(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    allowance(&pool, ana, 100).await;
    let replies = (0..3).map(|_| reply(90, 10)).collect();
    let provider = MeteredProvider::new(Arc::new(FakeLlmProvider::sequence(replies)), pool.clone(), ana, tag(Some(model), false));
    nomi_usage::not_charged(call(&provider)).await;
    assert_eq!(nomi_usage::brief(&pool, ana).await.unwrap().tokens_used, 0);
    assert_eq!(nomi_usage::month(&pool, ana, None).await.unwrap().calls, 0, "it isn't on the person's own page either");
    call(&provider).await;
    assert!(provider.complete_stream(request()).await.is_err(), "the allowance is used up");
    nomi_usage::not_charged(call(&provider)).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn our_cost_report_still_shows_it(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    let provider = MeteredProvider::new(Arc::new(FakeLlmProvider::success(reply(1_000_000, 0))), pool.clone(), ana, tag(Some(model), false));
    nomi_usage::not_charged(call(&provider)).await;
    let report = nomi_usage::admin::report(&pool, None, None).await.unwrap();
    assert_eq!((report.chat.calls, report.chat.spend_usd), (1, 3.0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_free_fix_is_charged_from_where_the_person_asks_for_more(pool: PgPool) {
    let ana = person(&pool, "UTC").await;
    let model = priced_model(&pool, ana).await;
    let provider = MeteredProvider::new(Arc::new(FakeLlmProvider::sequence(vec![reply(90, 10), reply(40, 10)])), pool.clone(), ana, tag(Some(model), false));
    nomi_usage::not_charged(async {
        call(&provider).await;
        nomi_usage::charge_from_here();
        call(&provider).await;
    })
    .await;
    assert_eq!(nomi_usage::brief(&pool, ana).await.unwrap().tokens_used, 50);
}
