use nomi_server::bootstrap::resolve_llm_model_config;
use nomi_llm::ProviderKind;
use nomi_settings::crypto;
use nomi_settings::llm_models::{
    create_admin_llm_model, delete_admin_llm_model, set_user_llm_selection_admin, set_user_llm_selection_custom,
    CustomLlmSelection, NewAdminLlmModel,
};
use sqlx::PgPool;
use uuid::Uuid;

const SETTINGS_KEY: [u8; 32] = [7u8; 32];
const OTHER_KEY: [u8; 32] = [9u8; 32];

// `cargo test` runs the tests in this binary concurrently on separate threads, but
// `std::env::set_var`/`remove_var` mutate whole-process state. Two tests below exercise the
// LLM_PROVIDER env-var fallback path; without serializing them they can race (one test's
// `remove_var` firing between another's `set_var` and its `resolve_llm_model_config` call),
// causing an intermittent "LLM_PROVIDER must be set" panic unrelated to the behavior under test.
static ENV_VAR_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn insert_user(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn resolves_to_the_users_admin_selection_when_set(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Picked",
            provider: "anthropic",
            model_id: "claude-haiku-4-5",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-picked"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    set_user_llm_selection_admin(&pool, user_id, model.id).await.unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Anthropic);
    assert_eq!(config.model_id, "claude-haiku-4-5");
    assert_eq!(config.api_key, "sk-picked");
}

#[sqlx::test(migrations = "../../migrations")]
async fn resolves_to_the_users_custom_selection_when_set(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    set_user_llm_selection_custom(
        &pool,
        user_id,
        CustomLlmSelection {
            label: "Mine",
            provider: "openai",
            model_id: "gpt-4o",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-mine"),
            base_url: Some("https://api.openai.com/v1"),
        },
    )
    .await
    .unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::OpenAi);
    assert_eq!(config.model_id, "gpt-4o");
    assert_eq!(config.api_key, "sk-mine");
    assert_eq!(config.base_url, Some("https://api.openai.com/v1".to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_admin_default_when_the_user_has_no_selection(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Default",
            provider: "gemini",
            model_id: "gemini-2.5-flash",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-default"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Gemini);
    assert_eq!(config.api_key, "sk-default");
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_admin_default_when_the_referenced_model_was_deleted(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Default",
            provider: "gemini",
            model_id: "gemini-2.5-flash",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-default"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    let picked = create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Picked",
            provider: "anthropic",
            model_id: "claude-haiku-4-5",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-picked"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    set_user_llm_selection_admin(&pool, user_id, picked.id).await.unwrap();
    delete_admin_llm_model(&pool, picked.id).await.unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Gemini);
    assert_eq!(config.api_key, "sk-default");
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_env_var_config_when_no_admin_models_exist_at_all(pool: PgPool) {
    let _guard = ENV_VAR_LOCK.lock().await;
    let user_id = insert_user(&pool).await;
    std::env::set_var("LLM_PROVIDER", "fake");

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Fake);

    std::env::remove_var("LLM_PROVIDER");
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_admin_default_when_the_users_admin_selection_key_cannot_be_decrypted(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Default",
            provider: "gemini",
            model_id: "gemini-2.5-flash",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-default"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    let picked = create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Picked (undecryptable)",
            provider: "anthropic",
            model_id: "claude-haiku-4-5",
            api_key_encrypted: crypto::encrypt(&OTHER_KEY, "sk-picked"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    set_user_llm_selection_admin(&pool, user_id, picked.id).await.unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Gemini);
    assert_eq!(config.api_key, "sk-default");
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_admin_default_when_the_users_custom_key_cannot_be_decrypted(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Default",
            provider: "gemini",
            model_id: "gemini-2.5-flash",
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-default"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    set_user_llm_selection_custom(
        &pool,
        user_id,
        CustomLlmSelection {
            label: "Mine (undecryptable)",
            provider: "openai",
            model_id: "gpt-4o",
            api_key_encrypted: crypto::encrypt(&OTHER_KEY, "sk-mine"),
            base_url: None,
        },
    )
    .await
    .unwrap();

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Gemini);
    assert_eq!(config.api_key, "sk-default");
}

#[sqlx::test(migrations = "../../migrations")]
async fn falls_back_to_the_env_config_when_the_default_admin_models_key_cannot_be_decrypted(pool: PgPool) {
    let _guard = ENV_VAR_LOCK.lock().await;
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(
        &pool,
        NewAdminLlmModel {
            label: "Default (undecryptable)",
            provider: "gemini",
            model_id: "gemini-2.5-flash",
            api_key_encrypted: crypto::encrypt(&OTHER_KEY, "sk-default"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap();
    std::env::set_var("LLM_PROVIDER", "fake");

    let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
    assert_eq!(config.provider, ProviderKind::Fake);

    std::env::remove_var("LLM_PROVIDER");
}

async fn admin_model(pool: &PgPool, by: Uuid, label: &str, model_id: &str) -> Uuid {
    create_admin_llm_model(
        pool,
        NewAdminLlmModel {
            label,
            provider: "anthropic",
            model_id,
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: by,
        },
    )
    .await
    .unwrap()
    .id
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_builds_with_the_coding_model_unless_the_person_picks_another(pool: PgPool) {
    use nomi_server::bootstrap::{resolve_llm_model_config_for, ModelPurpose};
    use nomi_settings::llm_models::{set_admin_model_role, set_user_coding_choice, CodingChoice, ModelRole};

    let user_id = insert_user(&pool).await;
    let chat = admin_model(&pool, user_id, "Chat", "claude-haiku-4-5").await;
    let coding = admin_model(&pool, user_id, "Coding", "claude-opus-5-5").await;
    let other = admin_model(&pool, user_id, "Other", "claude-sonnet-5-5").await;
    set_user_llm_selection_admin(&pool, user_id, chat).await.unwrap();
    let model_for = |purpose| {
        let pool = pool.clone();
        async move { resolve_llm_model_config_for(&pool, user_id, &SETTINGS_KEY, purpose).await.model_id }
    };

    // No coding model yet: Koda uses the chat model.
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-haiku-4-5");

    // An admin picks one: Koda uses it, chats don't.
    assert!(set_admin_model_role(&pool, ModelRole::Coding, Some(coding)).await.unwrap());
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-opus-5-5");
    assert_eq!(model_for(ModelPurpose::Chat).await, "claude-haiku-4-5");

    // The person picks another, or the same as their chats.
    set_user_coding_choice(&pool, user_id, CodingChoice::Admin(other)).await.unwrap();
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-sonnet-5-5");
    set_user_coding_choice(&pool, user_id, CodingChoice::SameAsChat).await.unwrap();
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-haiku-4-5");

    // Their pick is deleted: back to the admin's coding model.
    set_user_coding_choice(&pool, user_id, CodingChoice::Admin(other)).await.unwrap();
    delete_admin_llm_model(&pool, other).await.unwrap();
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-opus-5-5");
}

#[sqlx::test(migrations = "../../migrations")]
async fn sora_designs_with_the_model_an_admin_picked_for_her(pool: PgPool) {
    use nomi_server::bootstrap::{resolve_llm_model_config_for, ModelPurpose};
    use nomi_settings::llm_models::{set_admin_model_role, ModelRole};

    let user_id = insert_user(&pool).await;
    let chat = admin_model(&pool, user_id, "Chat", "claude-haiku-4-5").await;
    let design = admin_model(&pool, user_id, "Design", "claude-opus-5-5").await;
    set_user_llm_selection_admin(&pool, user_id, chat).await.unwrap();
    let model_for = |purpose| {
        let pool = pool.clone();
        async move { resolve_llm_model_config_for(&pool, user_id, &SETTINGS_KEY, purpose).await.model_id }
    };
    assert_eq!(model_for(ModelPurpose::Design).await, "claude-haiku-4-5");

    assert!(set_admin_model_role(&pool, ModelRole::Design, Some(design)).await.unwrap());
    assert_eq!(model_for(ModelPurpose::Design).await, "claude-opus-5-5");
    assert_eq!(model_for(ModelPurpose::Chat).await, "claude-haiku-4-5");
    assert_eq!(model_for(ModelPurpose::Coding).await, "claude-haiku-4-5");

    let own = CustomLlmSelection {
        label: "Mine",
        provider: "openai",
        model_id: "gpt-5",
        api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk-own"),
        base_url: None,
    };
    set_user_llm_selection_custom(&pool, user_id, own).await.unwrap();
    assert_eq!(model_for(ModelPurpose::Design).await, "gpt-5", "someone on their own key stays on it");
}

#[sqlx::test(migrations = "../../migrations")]
async fn in_a_chat_sora_draws_with_her_model_from_what_her_picture_model_saw(pool: PgPool) {
    use nomi_llm::{ContentBlock, LlmMessage, LlmRequest, LlmRole};
    use nomi_settings::llm_models::{set_admin_model_role, ModelRole};
    use wiremock::{matchers::method, Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let reply = |request: &wiremock::Request| {
        let body: serde_json::Value = request.body_json().unwrap();
        let says = format!("reply from {}", body["model"].as_str().unwrap());
        let chunk = serde_json::json!({ "choices": [{ "index": 0, "delta": { "content": says }, "finish_reason": "stop" }], "usage": { "prompt_tokens": 5, "completion_tokens": 3 } });
        ResponseTemplate::new(200).set_body_raw(format!("data: {chunk}\n\ndata: [DONE]\n\n"), "text/event-stream")
    };
    Mock::given(method("POST")).respond_with(reply).mount(&server).await;

    let user_id = insert_user(&pool).await;
    let session_id = chat_model::chat(&pool).await;
    let mut ids = Vec::new();
    for (label, provider, model_id) in [("Chat", "openai", "chat-model"), ("Draws", "deepseek", "design-model"), ("Sees", "openai", "gpt-4o")] {
        let base_url = server.uri();
        let model = NewAdminLlmModel {
            label,
            provider,
            model_id,
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk"),
            base_url: Some(&base_url),
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        };
        ids.push(create_admin_llm_model(&pool, model).await.unwrap().id);
    }
    set_admin_model_role(&pool, ModelRole::Design, Some(ids[1])).await.unwrap();
    set_admin_model_role(&pool, ModelRole::DesignPictures, Some(ids[2])).await.unwrap();

    let turn = nomi_server::bootstrap::build_llm_provider_for_turn(&pool, user_id, session_id, &SETTINGS_KEY, reqwest::Client::new(), nomi_server::bootstrap::Work::New).await;
    assert!(turn.for_agent("chitchat").await.is_none());
    assert!(turn.for_agent("coding").await.is_none(), "in the old order Koda builds in the background, on his own model there");
    sqlx::query("INSERT INTO projects (user_id, session_id, name, build_order) VALUES ($1, $2, 'Kasir', 'build_first')").bind(user_id).bind(session_id).execute(&pool).await.unwrap();
    assert!(turn.for_agent("coding").await.is_some(), "building in the chat still takes the building model");
    let sora = turn.for_agent(nomi_agent_core::crew::DESIGN_AGENT_TYPE).await.expect("Sora has a model of her own");
    let picture = ContentBlock::Media { media_type: "image/png".into(), data: "QUJD".into(), name: "menu.png".into() };
    let request = LlmRequest {
        system: None,
        messages: vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "Make it like this".into() }, picture] }],
        tools: vec![],
        max_tokens: 10,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };
    let answer = nomi_llm::complete(sora.as_ref(), request).await.unwrap();
    assert!(matches!(&answer.content[0], ContentBlock::Text { text } if text == "reply from design-model"), "{answer:?}");

    let sent: Vec<serde_json::Value> = server.received_requests().await.unwrap().iter().map(|r| r.body_json().unwrap()).collect();
    let models: Vec<&str> = sent.iter().map(|body| body["model"].as_str().unwrap()).collect();
    assert_eq!(models, ["gpt-4o", "design-model"]);
    assert!(sent[0].to_string().contains("data:image/png;base64,QUJD"));
    assert!(sent[1].to_string().contains("reply from gpt-4o") && !sent[1].to_string().contains("QUJD"));
    let billed: Vec<String> = sqlx::query_scalar("SELECT model_label FROM llm_usage WHERE user_id = $1 ORDER BY model_label").bind(user_id).fetch_all(&pool).await.unwrap();
    assert_eq!(billed, ["Draws", "Sees"]);
}

mod connections {
    use super::*;
    use nomi_server::bootstrap::resolve_llm_model;
    use nomi_settings::llm_models::{create_connection_model, set_user_llm_selection_connection, NewConnectionModel};
    use nomi_settings::provider_connections::{create_connection, NewConnection, Scope};

    async fn gateway(pool: &PgPool, scope: Scope, by: Uuid) -> Uuid {
        let headers = crypto::encrypt(&SETTINGS_KEY, r#"[{"name":"X-Team","value":"nomi"}]"#);
        create_connection(
            pool,
            scope,
            NewConnection {
                provider_id: "custom",
                label: "Gateway",
                kind: "openai_compatible",
                auth_type: "custom_endpoint",
                api_key_encrypted: Some(crypto::encrypt(&SETTINGS_KEY, "gw-key")),
                base_url: Some("https://gw.example.com/v1"),
                headers_encrypted: Some(headers),
                updated_by: by,
            },
        )
        .await
        .unwrap()
        .id
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn an_admin_model_from_a_connection_uses_the_connections_key_url_and_headers(pool: PgPool) {
        let user_id = insert_user(&pool).await;
        let connection_id = gateway(&pool, Scope::Admin, user_id).await;
        let model = create_connection_model(
            &pool,
            NewConnectionModel { label: "Llama", connection_id, model_id: "meta/llama-4", input_usd_per_mtok: None, output_usd_per_mtok: None, cached_input_usd_per_mtok: None, media_inputs: None, updated_by: user_id },
        )
        .await
        .unwrap();
        set_user_llm_selection_admin(&pool, user_id, model.id).await.unwrap();

        let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
        assert_eq!(config.provider, ProviderKind::OpenAiCompatible);
        assert_eq!(config.model_id, "meta/llama-4");
        assert_eq!(config.api_key, "gw-key");
        assert_eq!(config.base_url.as_deref(), Some("https://gw.example.com/v1"));
        assert_eq!(config.extra_headers, vec![("X-Team".to_string(), "nomi".to_string())]);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_model_that_still_has_its_own_key_keeps_using_it(pool: PgPool) {
        let user_id = insert_user(&pool).await;
        let connection_id = gateway(&pool, Scope::Admin, user_id).await;
        let model = admin_model(&pool, user_id, "Old", "claude-haiku-4-5").await;
        sqlx::query("UPDATE admin_llm_models SET connection_id = $1 WHERE id = $2").bind(connection_id).bind(model).execute(&pool).await.unwrap();
        set_user_llm_selection_admin(&pool, user_id, model).await.unwrap();

        let config = resolve_llm_model_config(&pool, user_id, &SETTINGS_KEY).await;
        assert_eq!(config.provider, ProviderKind::Anthropic);
        assert_eq!(config.api_key, "sk");
        assert!(config.extra_headers.is_empty());
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_person_can_run_on_a_model_from_their_own_connection(pool: PgPool) {
        let user_id = insert_user(&pool).await;
        let connection_id = gateway(&pool, Scope::User(user_id), user_id).await;
        set_user_llm_selection_connection(&pool, user_id, connection_id, "meta/llama-4", "Llama").await.unwrap();

        let (config, tag) = resolve_llm_model(&pool, user_id, &SETTINGS_KEY).await;
        assert_eq!(config.provider, ProviderKind::OpenAiCompatible);
        assert_eq!(config.api_key, "gw-key");
        assert_eq!(config.model_id, "meta/llama-4");
        assert!(tag.own_key, "their own provider is never billed to their plan");
        assert_eq!(tag.label, "Llama");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn someone_elses_connection_is_never_used(pool: PgPool) {
        let owner = insert_user(&pool).await;
        let other = insert_user(&pool).await;
        let connection_id = gateway(&pool, Scope::User(owner), owner).await;
        // Written directly: the API refuses this, but resolution must not trust the row either.
        sqlx::query("INSERT INTO user_llm_selections (user_id, custom_provider, custom_model_id, custom_connection_id) VALUES ($1, 'openai_compatible', 'm', $2)")
            .bind(other)
            .bind(connection_id)
            .execute(&pool)
            .await
            .unwrap();
        admin_model(&pool, other, "Default", "claude-haiku-4-5").await;

        let config = resolve_llm_model_config(&pool, other, &SETTINGS_KEY).await;
        assert_eq!(config.provider, ProviderKind::Anthropic, "falls back to Nomi's default");
    }
}

mod chat_model {
    use super::*;
    use nomi_server::bootstrap::resolve_llm_model_in_session;
    use nomi_settings::model_choices::{set_session_model, ModelKey};
    use nomi_settings::provider_connections::{create_connection, NewConnection, Scope};

    pub async fn chat(pool: &PgPool) -> Uuid {
        let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
        sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', $2) RETURNING id")
            .bind(org_id)
            .bind(Uuid::new_v4().to_string())
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn own_gateway(pool: &PgPool, owner: Uuid) -> Uuid {
        create_connection(
            pool,
            Scope::User(owner),
            NewConnection {
                provider_id: "custom",
                label: "Mine",
                kind: "openai_compatible",
                auth_type: "custom_endpoint",
                api_key_encrypted: Some(crypto::encrypt(&SETTINGS_KEY, "owner-key")),
                base_url: Some("https://gw.example.com/v1"),
                headers_encrypted: None,
                updated_by: owner,
            },
        )
        .await
        .unwrap()
        .id
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_chat_runs_on_the_nomi_model_picked_for_it(pool: PgPool) {
        let user_id = insert_user(&pool).await;
        admin_model(&pool, user_id, "Default", "claude-haiku-4-5").await;
        let opus = admin_model(&pool, user_id, "Opus", "claude-opus-5-5").await;
        let session = chat(&pool).await;
        set_session_model(&pool, session, &ModelKey::Admin(opus), None, user_id).await.unwrap();

        let (config, tag) = resolve_llm_model_in_session(&pool, user_id, session, &SETTINGS_KEY).await;
        assert_eq!(config.model_id, "claude-opus-5-5");
        assert_eq!((tag.admin_model_id, tag.own_key), (Some(opus), false));

        // Other chats keep the person's default.
        let (config, _) = resolve_llm_model_in_session(&pool, user_id, chat(&pool).await, &SETTINGS_KEY).await;
        assert_eq!(config.model_id, "claude-haiku-4-5");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_chat_runs_on_a_model_from_the_pickers_own_provider(pool: PgPool) {
        let owner = insert_user(&pool).await;
        admin_model(&pool, owner, "Default", "claude-haiku-4-5").await;
        let gateway = own_gateway(&pool, owner).await;
        let session = chat(&pool).await;
        set_session_model(&pool, session, &ModelKey::Connection { connection_id: gateway, model_id: "meta/llama-4".to_string() }, Some("Llama"), owner).await.unwrap();

        let (config, tag) = resolve_llm_model_in_session(&pool, owner, session, &SETTINGS_KEY).await;
        assert_eq!((config.provider, config.model_id.as_str(), config.api_key.as_str()), (ProviderKind::OpenAiCompatible, "meta/llama-4", "owner-key"));
        assert!(tag.own_key, "their own provider is never billed to their plan");
        assert_eq!(tag.label, "Llama");

        // Someone else writing in the same chat (a shared project) never runs on the owner's key.
        let collaborator = insert_user(&pool).await;
        let (config, tag) = resolve_llm_model_in_session(&pool, collaborator, session, &SETTINGS_KEY).await;
        assert_eq!(config.model_id, "claude-haiku-4-5");
        assert!(!tag.own_key);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn koda_builds_with_the_model_picked_for_the_chat(pool: PgPool) {
        use nomi_server::bootstrap::{resolve_llm_model_config_in_session_for, ModelPurpose};
        use nomi_settings::llm_models::{set_admin_model_role, ModelRole};

        let user_id = insert_user(&pool).await;
        admin_model(&pool, user_id, "Default", "claude-haiku-4-5").await;
        let coding = admin_model(&pool, user_id, "Coding", "claude-sonnet-5-5").await;
        let opus = admin_model(&pool, user_id, "Opus", "claude-opus-5-5").await;
        set_admin_model_role(&pool, ModelRole::Coding, Some(coding)).await.unwrap();
        let project_chat = chat(&pool).await;
        set_session_model(&pool, project_chat, &ModelKey::Admin(opus), None, user_id).await.unwrap();

        // An explicit pick in a chat is what everything in that chat runs on, Koda included.
        let config = resolve_llm_model_config_in_session_for(&pool, user_id, project_chat, &SETTINGS_KEY, ModelPurpose::Coding).await;
        assert_eq!(config.model_id, "claude-opus-5-5");
        // Without a pick, Koda keeps the coding model.
        let config = resolve_llm_model_config_in_session_for(&pool, user_id, chat(&pool).await, &SETTINGS_KEY, ModelPurpose::Coding).await;
        assert_eq!(config.model_id, "claude-sonnet-5-5");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_picked_model_an_admin_switched_off_falls_back_to_the_default(pool: PgPool) {
        let user_id = insert_user(&pool).await;
        admin_model(&pool, user_id, "Default", "claude-haiku-4-5").await;
        let opus = admin_model(&pool, user_id, "Opus", "claude-opus-5-5").await;
        let session = chat(&pool).await;
        set_session_model(&pool, session, &ModelKey::Admin(opus), None, user_id).await.unwrap();
        sqlx::query("UPDATE admin_llm_models SET enabled = false WHERE id = $1").bind(opus).execute(&pool).await.unwrap();

        let (config, _) = resolve_llm_model_in_session(&pool, user_id, session, &SETTINGS_KEY).await;
        assert_eq!(config.model_id, "claude-haiku-4-5");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn sora_routes_away_from_avoid_models_to_best_ranked_design_model(pool: PgPool) {
        use nomi_server::bootstrap::{purpose_for_agent, resolve_llm_model_config_for, ModelPurpose};

        assert_eq!(purpose_for_agent(nomi_agent_core::crew::DESIGN_AGENT_TYPE), ModelPurpose::Design);

        let user_id = insert_user(&pool).await;
        // Default chat model is an Avoid-tier model for .pen design generation.
        admin_model(&pool, user_id, "Default", "zai-org/GLM-5.4").await;
        admin_model(&pool, user_id, "DeepSeek Fast", "deepseek/deepseek-v4.1-flash-fast").await;
        admin_model(&pool, user_id, "Qwen4 Max", "Qwen/Qwen4-Max").await;
        admin_model(&pool, user_id, "Sonnet", "claude-sonnet-5-5").await;

        // Regular chat keeps the default; Sora automatically routes to Qwen/Qwen4-Max (priority 100).
        let chat_cfg = resolve_llm_model_config_for(&pool, user_id, &SETTINGS_KEY, ModelPurpose::Chat).await;
        assert_eq!(chat_cfg.model_id, "zai-org/GLM-5.4");
        let design_cfg = resolve_llm_model_config_for(&pool, user_id, &SETTINGS_KEY, ModelPurpose::Design).await;
        assert_eq!(design_cfg.model_id, "Qwen/Qwen4-Max");
    }
}

mod plan_models {
    use super::*;
    use nomi_server::bootstrap::{resolve_llm_model_config_for, resolve_llm_model_config_in_session_for, ModelPurpose};
    use nomi_settings::llm_models::{set_admin_llm_model_enabled, set_admin_model_role, ModelRole};
    use nomi_usage::plans::{self, PlanInput, PlanModels, SubscriptionChange};

    async fn model(pool: &PgPool, by: Uuid, model_id: &str) -> Uuid {
        let model = NewAdminLlmModel {
            label: model_id,
            provider: "openai",
            model_id,
            api_key_encrypted: crypto::encrypt(&SETTINGS_KEY, "sk"),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: by,
        };
        create_admin_llm_model(pool, model).await.unwrap().id
    }

    async fn put_on(pool: &PgPool, user: Uuid, slug: &str, models: PlanModels) {
        let input: PlanInput = serde_json::from_value(serde_json::json!({ "slug": slug, "name": slug, "monthly_tokens": 1_000_000, "all_models": false, "models": models })).unwrap();
        let plan = plans::create_plan(pool, &input.validate().unwrap()).await.unwrap();
        plans::change_subscription(pool, user, &SubscriptionChange { plan_id: plan.id, quota_override: None, override_until: None, note: None }, user).await.unwrap();
    }

    async fn runs_on(pool: &PgPool, user: Uuid, purpose: ModelPurpose) -> String {
        resolve_llm_model_config_for(pool, user, &SETTINGS_KEY, purpose).await.model_id
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn each_plan_runs_each_job_on_its_own_model(pool: PgPool) {
        let (free, paid) = (insert_user(&pool).await, insert_user(&pool).await);
        let _everyones = model(&pool, free, "everyones-chat").await;
        let coder = model(&pool, free, "everyones-coder").await;
        set_admin_model_role(&pool, ModelRole::Coding, Some(coder)).await.unwrap();
        let (chat, coding, design) = (model(&pool, free, "paid-chat").await, model(&pool, free, "paid-coder").await, model(&pool, free, "paid-design").await);
        put_on(&pool, paid, "paid", PlanModels { chat: Some(chat), coding: Some(coding), design: Some(design), ..PlanModels::default() }).await;

        assert_eq!(runs_on(&pool, paid, ModelPurpose::Chat).await, "paid-chat", "the plan's own model needs no place in its list");
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Memory).await, "paid-chat");
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Coding).await, "paid-coder");
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Design).await, "paid-design");
        assert_eq!(runs_on(&pool, free, ModelPurpose::Chat).await, "everyones-chat");
        assert_eq!(runs_on(&pool, free, ModelPurpose::Coding).await, "everyones-coder");

        set_user_llm_selection_admin(&pool, paid, chat).await.unwrap();
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Chat).await, "paid-chat", "they may pick it too");

        set_admin_llm_model_enabled(&pool, chat, false).await.unwrap().unwrap().unwrap();
        delete_admin_llm_model(&pool, coding).await.unwrap();
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Chat).await, "everyones-chat", "one that's switched off leaves the default");
        assert_eq!(runs_on(&pool, paid, ModelPurpose::Coding).await, "everyones-coder", "and so does a deleted one");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn in_a_shared_project_the_owners_plan_decides(pool: PgPool) {
        let (owner, guest) = (insert_user(&pool).await, insert_user(&pool).await);
        model(&pool, owner, "everyones-chat").await;
        let (chat, coding) = (model(&pool, owner, "owners-chat").await, model(&pool, owner, "owners-coder").await);
        put_on(&pool, owner, "paid", PlanModels { chat: Some(chat), coding: Some(coding), ..PlanModels::default() }).await;
        let session = chat_model::chat(&pool).await;
        sqlx::query("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Kasir')").bind(owner).bind(session).execute(&pool).await.unwrap();

        for (purpose, model) in [(ModelPurpose::Chat, "owners-chat"), (ModelPurpose::Coding, "owners-coder")] {
            assert_eq!(resolve_llm_model_config_in_session_for(&pool, guest, session, &SETTINGS_KEY, purpose).await.model_id, model);
        }
        assert_eq!(runs_on(&pool, guest, ModelPurpose::Chat).await, "everyones-chat");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_plans_files_model_opens_what_the_default_one_cant(pool: PgPool) {
        let (free, paid) = (insert_user(&pool).await, insert_user(&pool).await);
        model(&pool, free, "text-only").await;
        let reader = model(&pool, free, "gpt-4o").await;
        put_on(&pool, paid, "paid", PlanModels { files: Some(reader), ..PlanModels::default() }).await;
        let opens = |user| nomi_server::bootstrap::can_open_for_user(&pool, user, &SETTINGS_KEY, "image/png");
        assert!(opens(paid).await);
        assert!(!opens(free).await);
    }
}
