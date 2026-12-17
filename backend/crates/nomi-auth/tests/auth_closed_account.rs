//! A closed account can be restored by signing in within 30 days; after that it can't sign in
//! and its address (and Google account) can make a new account.

use nomi_auth::closed_account::{self, Standing, GRACE_DAYS};
use nomi_auth::login::{check_password, issue_sign_in_token, LoginError};
use nomi_auth::registration::{register_user, OrgMode, RegistrationError};
use sqlx::PgPool;
use uuid::Uuid;

const PASSWORD: &str = "correct-password";
const SECRET: &str = "test-secret";

async fn person(pool: &PgPool, email: &str) -> Uuid {
    register_user(pool, email, PASSWORD, OrgMode::Create { name: "Warung".into() }, &nomi_auth::onboarding::Attribution::default()).await.unwrap()
}

/// What closing records, `days_ago`: the workspace closes with the account, memberships end.
async fn close(pool: &PgPool, user: Uuid, days_ago: i32) {
    sqlx::query("UPDATE organizations SET deleted_at = now(), closed_with_account = $1 WHERE id IN (SELECT org_id FROM memberships WHERE user_id = $1)")
        .bind(user)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("UPDATE memberships SET status = 'removed', removed_with_account = true WHERE user_id = $1").bind(user).execute(pool).await.unwrap();
    sqlx::query("UPDATE users SET deleted_at = now() - make_interval(days => $2) WHERE id = $1").bind(user).bind(days_ago).execute(pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_account_stands_open_restorable_or_expired(pool: PgPool) {
    let open = person(&pool, "open@example.co.id").await;
    let recent = person(&pool, "recent@example.co.id").await;
    let old = person(&pool, "old@example.co.id").await;
    close(&pool, recent, GRACE_DAYS - 1).await;
    close(&pool, old, GRACE_DAYS + 1).await;
    assert_eq!(closed_account::standing(&pool, open).await.unwrap(), Standing::Open);
    assert_eq!(closed_account::standing(&pool, recent).await.unwrap(), Standing::Restorable);
    assert_eq!(closed_account::standing(&pool, old).await.unwrap(), Standing::Expired);
    assert_eq!(closed_account::standing(&pool, Uuid::new_v4()).await.unwrap(), Standing::Open);
    assert_eq!(closed_account::restorable_by_email(&pool, "RECENT@example.co.id").await.unwrap(), Some(recent));
    assert_eq!(closed_account::restorable_by_email(&pool, "old@example.co.id").await.unwrap(), None);
    assert_eq!(closed_account::restorable_by_email(&pool, "open@example.co.id").await.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn restoring_reopens_the_workspaces_and_memberships_closed_with_it(pool: PgPool) {
    let budi = person(&pool, "budi@example.co.id").await;
    let org: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1").bind(budi).fetch_one(&pool).await.unwrap();
    close(&pool, budi, 5).await;
    // A membership that had already ended before closing stays ended.
    let siti = person(&pool, "siti@example.co.id").await;
    let left: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1").bind(siti).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, 'member', 'removed')").bind(left).bind(budi).execute(&pool).await.unwrap();

    assert!(closed_account::restore(&pool, budi).await.unwrap());
    let (closed, org_open, marked, active, removed): (bool, bool, bool, i64, i64) = sqlx::query_as(
        "SELECT (SELECT deleted_at IS NOT NULL FROM users WHERE id = $1), \
                (SELECT deleted_at IS NULL FROM organizations WHERE id = $2), \
                (SELECT closed_with_account IS NOT NULL FROM organizations WHERE id = $2), \
                (SELECT count(*) FROM memberships WHERE user_id = $1 AND status = 'active' AND NOT removed_with_account), \
                (SELECT count(*) FROM memberships WHERE user_id = $1 AND status = 'removed')",
    )
    .bind(budi)
    .bind(org)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((closed, org_open, marked, active, removed), (false, true, false, 1, 1));
    // Nothing to restore now, or for an account past its grace.
    assert!(!closed_account::restore(&pool, budi).await.unwrap());
    close(&pool, budi, GRACE_DAYS + 1).await;
    assert!(!closed_account::restore(&pool, budi).await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_in_restores_within_the_grace_and_fails_after_it(pool: PgPool) {
    let budi = person(&pool, "budi@example.co.id").await;
    let first = issue_sign_in_token(&pool, budi, SECRET).await.unwrap();
    assert!(!first.restored && !first.access_token.is_empty());

    close(&pool, budi, 29).await;
    assert_eq!(check_password(&pool, "budi@example.co.id", PASSWORD).await.unwrap(), budi);
    let back = issue_sign_in_token(&pool, budi, SECRET).await.unwrap();
    assert!(back.restored);
    assert_eq!(closed_account::standing(&pool, budi).await.unwrap(), Standing::Open);

    close(&pool, budi, 31).await;
    assert!(matches!(check_password(&pool, "budi@example.co.id", PASSWORD).await, Err(LoginError::InvalidCredentials)));
    assert!(matches!(issue_sign_in_token(&pool, budi, SECRET).await, Err(LoginError::InvalidCredentials)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_expired_account_frees_its_address_and_google_account(pool: PgPool) {
    let old = person(&pool, "budi@example.co.id").await;
    let recent = person(&pool, "ani@example.co.id").await;
    // Each signs in with a Google account under another address.
    for (user, sub) in [(old, "g-budi"), (recent, "g-ani")] {
        sqlx::query("INSERT INTO google_identities (user_id, google_sub, email) VALUES ($1, $2, $2 || '@gmail.test')")
            .bind(user)
            .bind(sub)
            .execute(&pool)
            .await
            .unwrap();
    }
    close(&pool, old, 31).await;
    close(&pool, recent, 2).await;

    // Still in its grace: the address is taken.
    assert!(matches!(
        register_user(&pool, "ani@example.co.id", PASSWORD, OrgMode::Create { name: "Lain".into() }, &nomi_auth::onboarding::Attribution::default()).await,
        Err(RegistrationError::EmailTaken)
    ));
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(closed_account::release_expired(&mut conn, "ani@example.co.id", Some("g-ani")).await.unwrap(), 0);
    // Past it: registering takes the address over, and the Google account is let go.
    let fresh = register_user(&pool, "Budi@example.co.id", PASSWORD, OrgMode::Create { name: "Baru".into() }, &nomi_auth::onboarding::Attribution::default()).await.unwrap();
    assert_ne!(fresh, old);
    assert_eq!(closed_account::release_expired(&mut conn, "nobody@example.co.id", Some("g-budi")).await.unwrap(), 1);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM google_identities WHERE user_id = $1").bind(old).fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
    let ani_kept: i64 = sqlx::query_scalar("SELECT count(*) FROM google_identities WHERE user_id = $1").bind(recent).fetch_one(&pool).await.unwrap();
    assert_eq!(ani_kept, 1);
}
