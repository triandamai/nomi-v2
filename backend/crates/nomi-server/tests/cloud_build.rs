//! Building apps on Google Cloud Build. The stand-in keeps the bucket and runs each step's real
//! script in bash, in a folder of its own, with an `npm` that does what the test says.

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::{Method, StatusCode};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use nomi_server::build_runner::{AppBuildRunner, BuildError, BuildRequest};
use nomi_server::cloud_build::CloudBuildRunner;
use nomi_test_support::TEST_SETTINGS_KEY;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
struct Google {
    bucket: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    asked: Arc<Mutex<Vec<Value>>>,
    folder: Arc<std::path::PathBuf>,
}

async fn object(State(google): State<Google>, method: Method, Path(name): Path<String>, RawQuery(query): RawQuery, body: Bytes) -> (StatusCode, Vec<u8>) {
    if !query.unwrap_or_default().contains("X-Goog-Signature=") {
        return (StatusCode::FORBIDDEN, Vec::new());
    }
    let mut bucket = google.bucket.lock().unwrap();
    match method.as_str() {
        "PUT" => (StatusCode::OK, bucket.insert(name, body.to_vec()).map(|_| Vec::new()).unwrap_or_default()),
        "DELETE" => (StatusCode::NO_CONTENT, bucket.remove(&name).map(|_| Vec::new()).unwrap_or_default()),
        _ => bucket.get(&name).map_or((StatusCode::NOT_FOUND, Vec::new()), |found| (StatusCode::OK, found.clone())),
    }
}

async fn start(State(google): State<Google>, Json(build): Json<Value>) -> Json<Value> {
    google.asked.lock().unwrap().push(build.clone());
    let folder = google.folder.to_str().unwrap();
    for step in build["steps"].as_array().unwrap() {
        let script = step["script"].as_str().unwrap().replace("/tmp/", &format!("{folder}/")).replace("/workspace", folder);
        let env = step["env"].as_array().unwrap().iter().map(|pair| pair.as_str().unwrap().split_once('=').unwrap());
        let path = format!("{folder}/bin:{}", std::env::var("PATH").unwrap());
        let ran = tokio::process::Command::new("bash").arg("-c").arg(script).env_clear().env("PATH", path).envs(env).output().await.unwrap();
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    }
    Json(json!({ "metadata": { "build": { "id": "b1" } } }))
}

struct World {
    google: Google,
    runner: CloudBuildRunner,
    _folder: tempfile::TempDir,
}

async fn world(pool: &PgPool, npm: &str, bucket: Option<&str>) -> World {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("bin")).unwrap();
    let fake = folder.path().join("bin/npm");
    std::fs::write(&fake, format!("#!/bin/bash\n{npm}\n")).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let google = Google { bucket: Default::default(), asked: Default::default(), folder: Arc::new(folder.path().to_path_buf()) };
    let router = Router::new()
        .route("/token", post(|| async { Json(json!({ "access_token": "t" })) }))
        .route("/v1/projects/nomi-prod/locations/asia-southeast1/builds", post(start).get(|| async { Json(json!({})) }))
        .route("/v1/projects/nomi-prod/serviceAccounts/:email", get(|Path(email): Path<String>| async move { if email.starts_with("nomi-builder@") { StatusCode::OK } else { StatusCode::NOT_FOUND } }))
        .route("/v1/projects/nomi-prod/locations/asia-southeast1/builds/b1", get(|| async { Json(json!({ "status": "SUCCESS" })) }))
        .route("/nomi-builds/*name", any(object))
        .with_state(google.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let key = json!({
        "type": "service_account", "project_id": "nomi-prod", "private_key": nomi_test_support::rsa_private_key_pem(),
        "client_email": "deployer@nomi-prod.iam.gserviceaccount.com", "token_uri": format!("{base}/token"),
    });
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let keep = |section, values: Vec<(&str, String)>| {
        let values: BTreeMap<String, String> = values.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
        async move { nomi_settings::config::save(pool, &TEST_SETTINGS_KEY, section, &values, user).await.unwrap() }
    };
    keep(&nomi_settings::config::HOSTING, vec![("gcp_service_account_key", key.to_string()), ("gcp_image_repository", "r-docker.pkg.dev/p/r".into()), ("gcp_api_base", base)]).await;
    if let Some(bucket) = bucket {
        keep(&nomi_settings::config::BUILD_RUNNER, vec![("primary", "cloud_build".into()), ("cloud_build_bucket", bucket.into()), ("cloud_build_region", "asia-southeast1".into())]).await;
    }
    World { google, runner: CloudBuildRunner::new(pool.clone(), Some(TEST_SETTINGS_KEY), reqwest::Client::new()), _folder: folder }
}

fn request() -> BuildRequest {
    BuildRequest {
        project_id: Uuid::new_v4(),
        stack: "sveltekit".into(),
        files: vec![("package.json".into(), br#"{"name":"kopi"}"#.to_vec()), ("src/app.html".into(), b"<html>".to_vec())],
        public_env: vec![("PUBLIC_NAME".into(), "Kopi 'Senja' $HOME".into())],
        timeout: Duration::from_secs(60),
    }
}

/// An install that only works when forced, and a build that says what it was given.
const NPM: &str = r#"case "$1" in
install) if [[ "$*" == *--force* ]]; then mkdir -p node_modules/kit; echo hi > node_modules/kit/index.js; else echo EBADPLATFORM; exit 1; fi;;
run) env | grep _URL= && exit 9; mkdir -p build; echo "$DEPLOY_TARGET|$PUBLIC_NAME" > build/index.js;;
esac"#;

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_is_built_at_google_and_leaves_nothing_behind(pool: PgPool) {
    let world = world(&pool, NPM, Some("nomi-builds")).await;
    let artifact = world.runner.build_node(&request()).await.unwrap();
    assert_eq!(artifact.runner_used.as_deref(), Some("cloud_build"));
    assert_eq!(std::fs::read_to_string(world.google.folder.join("app/build/index.js")).unwrap(), "node|Kopi 'Senja' $HOME\n");
    assert!(world.google.bucket.lock().unwrap().is_empty(), "the source and the result are gone from the bucket");

    let asked = world.google.asked.lock().unwrap();
    assert_eq!(asked[0]["serviceAccount"], "projects/nomi-prod/serviceAccounts/nomi-builder@nomi-prod.iam.gserviceaccount.com");
    assert_eq!(asked[0]["steps"][1]["env"], json!([]), "the app's own code doesn't get the bucket's addresses");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_that_fails_says_what_it_printed(pool: PgPool) {
    let world = world(&pool, r#"[ "$1" = run ] && { echo "Unexpected token in Menu.svelte"; exit 3; }; exit 0"#, Some("nomi-builds")).await;
    let BuildError::CompileFailed { runner, message, log_tail } = world.runner.build_node(&request()).await.unwrap_err() else { panic!("it's the app's own fault") };
    assert_eq!((runner, message.as_str()), ("cloud_build", "npm run build exited with code 3"));
    assert_eq!(log_tail, ["Unexpected token in Menu.svelte"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_check_tries_the_bucket_and_leaves_nothing_in_it(pool: PgPool) {
    let good = world(&pool, NPM, Some("nomi-builds")).await;
    good.runner.check().await.unwrap();
    assert!(good.google.bucket.lock().unwrap().is_empty());
    let values = BTreeMap::from([("cloud_build_bucket".to_string(), "someone-elses".to_string())]);
    let user: Uuid = sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_one(&pool).await.unwrap();
    nomi_settings::config::save(&pool, &TEST_SETTINGS_KEY, &nomi_settings::config::BUILD_RUNNER, &values, user).await.unwrap();
    let why = good.runner.check().await.unwrap_err();
    assert!(why.contains("someone-elses"), "{why}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_bucket_the_next_builder_gets_it(pool: PgPool) {
    let world = world(&pool, NPM, None).await;
    assert!(matches!(world.runner.build_node(&request()).await, Err(BuildError::Unavailable(_))));
}
