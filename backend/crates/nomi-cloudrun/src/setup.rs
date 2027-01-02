//! What a Google Cloud project needs before apps can be published to it: a bucket for builds
//! and a repository that reads Nomi's registry. Everything here
//! looks first and only makes what isn't there, so it can be repeated.

use std::time::Duration;

use reqwest::Method;
use serde_json::{json, Value};

use crate::{missing, CloudRunClient, CloudRunError};

const LONGEST: Duration = Duration::from_secs(10 * 60);
const BUCKET_WRITER: &str = "roles/storage.objectAdmin";

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

fn odd(what: &str) -> CloudRunError {
    CloudRunError::Unavailable(format!("it answered without {what}"))
}

impl CloudRunClient<'_> {
    /// Waits for work Google started; `address` says where to look at it, by its name.
    async fn until_done(&self, mut work: Value, address: impl Fn(&str) -> String) -> Result<(), CloudRunError> {
        let waiting = async {
            loop {
                if work["done"] == json!(true) || work["status"] == "DONE" {
                    let why = work["error"]["message"].as_str().or_else(|| work["error"]["errors"][0]["message"].as_str());
                    return why.map_or(Ok(()), |why| Err(CloudRunError::Rejected(why.chars().take(crate::ERROR_PREVIEW_CHARS).collect())));
                }
                let name = text(&work["name"]).ok_or_else(|| odd("the name of its work"))?;
                tokio::time::sleep(self.config.poll_every).await;
                match self.send(self.http.get(address(&name))).await {
                    Ok(next) => work = next,
                    Err(CloudRunError::Unavailable(why)) => tracing::warn!(%why, "couldn't look at Google's work"),
                    Err(refused) => return Err(refused),
                }
            }
        };
        tokio::time::timeout(LONGEST, waiting).await.unwrap_or(Err(CloudRunError::TimedOut))
    }

    /// A private bucket that forgets everything after a day, which `writer` may fill. Answers the
    /// project's number.
    pub async fn ensure_build_bucket(&self, bucket: &str, writer: &str) -> Result<String, CloudRunError> {
        let buckets = format!("{}/storage/v1/b", self.config.storage_api);
        let kept = match missing(self.send(self.http.get(format!("{buckets}/{bucket}")))).await? {
            Some(kept) => kept,
            None => {
                let body = json!({
                    "name": bucket,
                    "location": self.config.region,
                    "iamConfiguration": { "uniformBucketLevelAccess": { "enabled": true }, "publicAccessPrevention": "enforced" },
                    "lifecycle": { "rule": [{ "action": { "type": "Delete" }, "condition": { "age": 1 } }] },
                });
                self.send(self.http.post(&buckets).query(&[("project", self.config.project.as_str())]).json(&body)).await?
            }
        };
        let number = text(&kept["projectNumber"]).ok_or_else(|| odd("the project's number"))?;

        let rights = format!("{buckets}/{bucket}/iam");
        let mut policy = self.send(self.http.get(&rights)).await?;
        let member = json!(format!("serviceAccount:{writer}"));
        let allowed = |binding: &Value| binding["role"] == BUCKET_WRITER && binding["members"].as_array().is_some_and(|members| members.contains(&member));
        if !policy["bindings"].as_array().is_some_and(|all| all.iter().any(allowed)) {
            let mut bindings = policy["bindings"].as_array().cloned().unwrap_or_default();
            bindings.push(json!({ "role": BUCKET_WRITER, "members": [member] }));
            policy["bindings"] = json!(bindings);
            self.send(self.http.request(Method::PUT, &rights).json(&policy)).await?;
        }
        Ok(number)
    }

    /// A repository Cloud Run pulls from that reads the registry at `upstream`. Answers its path.
    pub async fn ensure_registry_mirror(&self, id: &str, upstream: &str, user: &str, secret_version: &str) -> Result<String, CloudRunError> {
        let api = &self.config.artifacts_api;
        let all = format!("{api}/v1/projects/{}/locations/{}/repositories", self.config.project, self.config.region);
        let credentials = json!({ "usernamePasswordCredentials": { "username": user, "passwordSecretVersion": secret_version } });
        let remote = json!({ "dockerRepository": { "customRepository": { "uri": upstream } }, "upstreamCredentials": credentials });
        match missing(self.send(self.http.get(format!("{all}/{id}")))).await? {
            None => {
                let body = json!({ "format": "DOCKER", "mode": "REMOTE_REPOSITORY", "description": "Nomi's registry, for Cloud Run", "remoteRepositoryConfig": remote });
                let work = self.send(self.http.post(&all).query(&[("repositoryId", id)]).json(&body)).await?;
                self.until_done(work, |name| format!("{api}/v1/{name}")).await?;
            }
            Some(kept) if kept["remoteRepositoryConfig"]["dockerRepository"]["customRepository"]["uri"] != upstream => {
                return Err(CloudRunError::Rejected(format!("the repository {id} is there already and reads another registry; delete it and try again")));
            }
            Some(kept) if kept["remoteRepositoryConfig"]["upstreamCredentials"] != credentials => {
                let change = self.http.request(Method::PATCH, format!("{all}/{id}")).query(&[("updateMask", "remoteRepositoryConfig.upstreamCredentials")]);
                self.send(change.json(&json!({ "remoteRepositoryConfig": remote }))).await?;
            }
            Some(_) => {}
        }
        Ok(format!("{}-docker.pkg.dev/{}/{id}", self.config.region, self.config.project))
    }
}
