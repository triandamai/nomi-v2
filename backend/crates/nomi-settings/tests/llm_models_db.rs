use nomi_settings::llm_models::{
    create_admin_llm_model, delete_admin_llm_model, get_admin_llm_model, get_default_admin_llm_model,
    get_user_llm_selection, list_admin_llm_models, set_default_admin_llm_model, set_user_llm_selection_admin,
    set_user_llm_selection_custom, update_admin_llm_model, CustomLlmSelection,
    NewAdminLlmModel, SetDefaultAdminLlmModelError, UpdateAdminLlmModel,
};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_user(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

fn new_model_input(label: &str, updated_by: Uuid) -> NewAdminLlmModel<'_> {
    NewAdminLlmModel {
        label,
        provider: "anthropic",
        model_id: "claude-haiku-4-5",
        api_key_encrypted: vec![1, 2, 3],
        base_url: None,
        input_usd_per_mtok: None,
        output_usd_per_mtok: None,
        cached_input_usd_per_mtok: None,
        media_inputs: None,
        updated_by,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_model_created_becomes_the_default(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    assert!(model.is_default);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_second_model_created_is_not_the_default(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    let second = create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();
    assert!(!second.is_default);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_returns_all_models_in_creation_order(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();

    let models = list_admin_llm_models(&pool).await.unwrap();
    assert_eq!(models.len(), 2);
    assert_eq!(models[0].label, "First");
    assert_eq!(models[1].label, "Second");
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_default_admin_llm_model_returns_none_when_no_models_exist(pool: PgPool) {
    assert!(get_default_admin_llm_model(&pool).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_changes_fields_and_keeps_existing_key_when_none_given(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();

    let updated = update_admin_llm_model(
        &pool,
        model.id,
        UpdateAdminLlmModel {
            label: "Renamed",
            provider: "openai",
            model_id: "gpt-4o",
            api_key_encrypted: None,
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap()
    .unwrap();

    assert_eq!(updated.label, "Renamed");
    assert_eq!(updated.provider, "openai");
    assert_eq!(updated.model_id, "gpt-4o");
    assert_eq!(updated.api_key_encrypted, Some(vec![1, 2, 3]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_replaces_the_key_when_one_is_given(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();

    let updated = update_admin_llm_model(
        &pool,
        model.id,
        UpdateAdminLlmModel {
            label: "First",
            provider: "anthropic",
            model_id: "claude-haiku-4-5",
            api_key_encrypted: Some(vec![9, 9, 9]),
            base_url: None,
            input_usd_per_mtok: None,
            output_usd_per_mtok: None,
            cached_input_usd_per_mtok: None,
            media_inputs: None,
            updated_by: user_id,
        },
    )
    .await
    .unwrap()
    .unwrap();

    assert_eq!(updated.api_key_encrypted, Some(vec![9, 9, 9]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_of_a_nonexistent_model_returns_none(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let result = update_admin_llm_model(
        &pool,
        Uuid::new_v4(),
        UpdateAdminLlmModel {
            label: "X",
            provider: "anthropic",
            model_id: "x",
            api_key_encrypted: None,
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
    assert!(result.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn delete_removes_the_only_model_though_it_is_the_default(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("Only", user_id)).await.unwrap();

    delete_admin_llm_model(&pool, model.id).await.unwrap();
    assert!(list_admin_llm_models(&pool).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_the_default_makes_the_oldest_remaining_model_the_default(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let first = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    let second = create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();
    create_admin_llm_model(&pool, new_model_input("Third", user_id)).await.unwrap();

    delete_admin_llm_model(&pool, first.id).await.unwrap();
    let defaults: Vec<_> = list_admin_llm_models(&pool).await.unwrap().into_iter().filter(|m| m.is_default).map(|m| m.id).collect();
    assert_eq!(defaults, [second.id]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn delete_succeeds_for_a_non_default_model_when_others_remain(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    let second = create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();

    delete_admin_llm_model(&pool, second.id).await.unwrap();
    assert!(get_admin_llm_model(&pool, second.id).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn set_default_swaps_the_default_flag_to_exactly_the_new_model(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let first = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();
    let second = create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();

    set_default_admin_llm_model(&pool, second.id).await.unwrap();

    let first = get_admin_llm_model(&pool, first.id).await.unwrap().unwrap();
    let second = get_admin_llm_model(&pool, second.id).await.unwrap().unwrap();
    assert!(!first.is_default);
    assert!(second.is_default);
}

#[sqlx::test(migrations = "../../migrations")]
async fn set_default_of_a_nonexistent_model_returns_not_found(pool: PgPool) {
    let result = set_default_admin_llm_model(&pool, Uuid::new_v4()).await;
    assert!(matches!(result, Err(SetDefaultAdminLlmModelError::NotFound)));
}

/// admin_llm_models.provider carries a DB-level CHECK constraint independent of any
/// application-level allow-list (ALLOWED_PROVIDERS, ProviderKind) — OpenRouter and DeepSeek
/// were both silently rejected here (a 500 at the INSERT, surfaced through create_admin_model
/// as "failed to create model") despite being fully wired through every other layer, because no
/// test ever created a real admin model for either provider against a real Postgres instance.
#[sqlx::test(migrations = "../../migrations")]
async fn create_admin_llm_model_accepts_every_supported_provider(pool: PgPool) {
    let user_id = insert_user(&pool).await;

    for provider in ["anthropic", "openai", "openrouter", "gemini", "deepseek", "fake"] {
        let model = create_admin_llm_model(
            &pool,
            NewAdminLlmModel {
                label: provider,
                provider,
                model_id: "some-model",
                api_key_encrypted: vec![1, 2, 3],
                base_url: None,
                input_usd_per_mtok: None,
                output_usd_per_mtok: None,
                cached_input_usd_per_mtok: None,
                media_inputs: None,
                updated_by: user_id,
            },
        )
        .await
        .unwrap_or_else(|e| panic!("provider {provider} failed to create: {e}"));
        assert_eq!(model.provider, provider);
    }
}

/// Mirrors create_admin_llm_model_accepts_every_supported_provider above:
/// user_llm_selections.custom_provider carries the same kind of independent CHECK constraint.
#[sqlx::test(migrations = "../../migrations")]
async fn set_user_llm_selection_custom_accepts_every_supported_provider(pool: PgPool) {
    let user_id = insert_user(&pool).await;

    for provider in ["anthropic", "openai", "openrouter", "gemini", "deepseek", "fake"] {
        set_user_llm_selection_custom(
            &pool,
            user_id,
            CustomLlmSelection {
                label: provider,
                provider,
                model_id: "some-model",
                api_key_encrypted: vec![4, 5, 6],
                base_url: None,
            },
        )
        .await
        .unwrap_or_else(|e| panic!("provider {provider} failed to save: {e}"));

        let row = get_user_llm_selection(&pool, user_id).await.unwrap().unwrap();
        assert_eq!(row.custom_provider, Some(provider.to_string()));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_user_with_no_selection_row_resolves_to_none(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    assert!(get_user_llm_selection(&pool, user_id).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn setting_an_admin_selection_then_a_custom_one_clears_the_admin_reference(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();

    set_user_llm_selection_admin(&pool, user_id, model.id).await.unwrap();
    let row = get_user_llm_selection(&pool, user_id).await.unwrap().unwrap();
    assert_eq!(row.admin_model_id, Some(model.id));

    set_user_llm_selection_custom(
        &pool,
        user_id,
        CustomLlmSelection {
            label: "My key",
            provider: "openai",
            model_id: "gpt-4o",
            api_key_encrypted: vec![4, 5, 6],
            base_url: None,
        },
    )
    .await
    .unwrap();

    let row = get_user_llm_selection(&pool, user_id).await.unwrap().unwrap();
    assert_eq!(row.admin_model_id, None);
    assert_eq!(row.custom_provider, Some("openai".to_string()));
    assert_eq!(row.custom_model_id, Some("gpt-4o".to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn switching_to_an_admin_model_keeps_the_saved_own_key(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    let model = create_admin_llm_model(&pool, new_model_input("First", user_id)).await.unwrap();

    set_user_llm_selection_custom(
        &pool,
        user_id,
        CustomLlmSelection {
            label: "My key",
            provider: "openai",
            model_id: "gpt-4o",
            api_key_encrypted: vec![4, 5, 6],
            base_url: None,
        },
    )
    .await
    .unwrap();

    set_user_llm_selection_admin(&pool, user_id, model.id).await.unwrap();

    let row = get_user_llm_selection(&pool, user_id).await.unwrap().unwrap();
    // The key stays saved so Nomi can fall back to it once the plan's tokens run out.
    assert_eq!(row.admin_model_id, Some(model.id));
    assert_eq!(row.custom_provider, Some("openai".to_string()));
    assert_eq!(row.custom_model_id, Some("gpt-4o".to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_a_referenced_admin_model_clears_the_users_reference(pool: PgPool) {
    let user_id = insert_user(&pool).await;
    create_admin_llm_model(&pool, new_model_input("Default", user_id)).await.unwrap();
    let second = create_admin_llm_model(&pool, new_model_input("Second", user_id)).await.unwrap();

    set_user_llm_selection_admin(&pool, user_id, second.id).await.unwrap();
    delete_admin_llm_model(&pool, second.id).await.unwrap();

    let row = get_user_llm_selection(&pool, user_id).await.unwrap().unwrap();
    assert_eq!(row.admin_model_id, None);
}
