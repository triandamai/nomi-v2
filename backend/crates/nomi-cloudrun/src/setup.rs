//! What a Google Cloud project needs before apps can be published to it: a bucket for builds, a
//! repository that reads Nomi's registry, a private network and a database server. Everything here
//! looks first and only makes what isn't there, so it can be repeated.

use std::time::Duration;

use reqwest::Method;
use serde_json::{json, Value};

use crate::{missing, CloudRunClient, CloudRunError};

/// A new database server takes Google up to a quarter of an hour.
const LONGEST: Duration = Duration::from_secs(40 * 60);
const SERVICE_NETWORKING: &str = "servicenetworking.googleapis.com";
const RANGE: &str = "nomi-sql-range";
const BUCKET_WRITER: &str = "roles/storage.objectAdmin";

pub struct SqlSpec<'a> {
    pub name: &'a str,
    pub tier: &'a str,
    pub max_connections: u32,
    pub network: &'a str,
    /// The only address that may reach it from outside.
    pub allowed_from: &'a str,
    pub password: &'a str,
}

pub struct SqlServer {
    pub public: String,
    pub private: String,
    /// Made just now, so its administrator has the password that was given.
    pub new: bool,
}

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

    /// Lets Google's own services, such as a database server, have addresses on `network`.
    pub async fn ensure_private_network(&self, network: &str, project_number: &str) -> Result<(), CloudRunError> {
        let global = format!("{}/projects/{}/global", self.config.compute_api, self.config.project);
        self.send(self.http.get(format!("{global}/networks/{network}"))).await?;
        let connections = format!("{}/v1/services/{SERVICE_NETWORKING}/connections", self.config.networking_api);
        let full = format!("projects/{project_number}/global/networks/{network}");
        let there = self.send(self.http.get(&connections).query(&[("network", full.as_str())])).await?;
        if there["connections"].as_array().is_some_and(|all| !all.is_empty()) {
            return Ok(());
        }
        if missing(self.send(self.http.get(format!("{global}/addresses/{RANGE}")))).await?.is_none() {
            let range = json!({
                "name": RANGE, "purpose": "VPC_PEERING", "addressType": "INTERNAL", "prefixLength": 16,
                "network": format!("projects/{}/global/networks/{network}", self.config.project),
            });
            let work = self.send(self.http.post(format!("{global}/addresses")).json(&range)).await?;
            self.until_done(work, |name| format!("{global}/operations/{name}")).await?;
        }
        let work = self.send(self.http.post(&connections).json(&json!({ "network": full, "reservedPeeringRanges": [RANGE] }))).await?;
        self.until_done(work, |name| format!("{}/v1/{name}", self.config.networking_api)).await
    }

    /// The PostgreSQL server, made when it isn't there. One that is keeps its size, and lets
    /// `allowed_from` in as well.
    pub async fn ensure_sql(&self, spec: &SqlSpec<'_>) -> Result<SqlServer, CloudRunError> {
        let all = format!("{}/v1/projects/{}/instances", self.config.sql_api, self.config.project);
        let one = format!("{all}/{}", spec.name);
        let address = |name: &str| format!("{}/v1/projects/{}/operations/{name}", self.config.sql_api, self.config.project);
        let door = json!({ "name": "nomi", "value": format!("{}/32", spec.allowed_from) });
        let kept = missing(self.send(self.http.get(&one))).await?;
        let new = kept.is_none();
        if new {
            let body = json!({
                "name": spec.name,
                "region": self.config.region,
                "databaseVersion": "POSTGRES_16",
                "rootPassword": spec.password,
                "settings": {
                    "tier": spec.tier,
                    "edition": "ENTERPRISE",
                    "availabilityType": "ZONAL",
                    "dataDiskSizeGb": "10",
                    "storageAutoResize": true,
                    "deletionProtectionEnabled": true,
                    "backupConfiguration": { "enabled": true, "pointInTimeRecoveryEnabled": true },
                    "databaseFlags": [{ "name": "max_connections", "value": spec.max_connections.to_string() }],
                    "ipConfiguration": {
                        "ipv4Enabled": true,
                        "privateNetwork": format!("projects/{}/global/networks/{}", self.config.project, spec.network),
                        "authorizedNetworks": [door],
                    },
                },
            });
            let work = self.send(self.http.post(&all).json(&body)).await?;
            self.until_done(work, address).await?;
        }
        let mut server = self.sql_running(&one).await?;
        let doors = server["settings"]["ipConfiguration"]["authorizedNetworks"].as_array().cloned().unwrap_or_default();
        if !doors.iter().any(|open| open["value"] == door["value"]) {
            let doors: Vec<Value> = doors.into_iter().chain([door]).collect();
            let change = json!({ "settings": { "ipConfiguration": { "authorizedNetworks": doors } } });
            let work = self.send(self.http.request(Method::PATCH, &one).json(&change)).await?;
            self.until_done(work, address).await?;
            server = self.sql_running(&one).await?;
        }
        let at = |kind: &str| server["ipAddresses"].as_array().into_iter().flatten().find(|ip| ip["type"] == kind).and_then(|ip| text(&ip["ipAddress"]));
        let public = at("PRIMARY").ok_or_else(|| CloudRunError::Rejected(format!("the database server {} has no public address", spec.name)))?;
        let private = at("PRIVATE").ok_or_else(|| CloudRunError::Rejected(format!("the database server {} has no private address", spec.name)))?;
        Ok(SqlServer { public, private, new })
    }

    /// The server once it runs: one that's still being made from an earlier try is waited for.
    async fn sql_running(&self, one: &str) -> Result<Value, CloudRunError> {
        let waiting = async {
            loop {
                match self.send(self.http.get(one)).await {
                    Ok(server) => match server["state"].as_str() {
                        Some("RUNNABLE") => return Ok(server),
                        Some("FAILED" | "SUSPENDED") => return Err(CloudRunError::Rejected("the database server isn't running; look at it in Google Cloud".into())),
                        _ => {}
                    },
                    Err(CloudRunError::Unavailable(why)) => tracing::warn!(%why, "couldn't look at the database server"),
                    Err(refused) => return Err(refused),
                }
                tokio::time::sleep(self.config.poll_every).await;
            }
        };
        tokio::time::timeout(LONGEST, waiting).await.unwrap_or(Err(CloudRunError::TimedOut))
    }

    pub async fn set_sql_password(&self, server: &str, password: &str) -> Result<(), CloudRunError> {
        let project = format!("{}/v1/projects/{}", self.config.sql_api, self.config.project);
        let change = self.http.request(Method::PUT, format!("{project}/instances/{server}/users")).query(&[("name", "postgres")]);
        let work = self.send(change.json(&json!({ "name": "postgres", "password": password }))).await?;
        self.until_done(work, |name| format!("{project}/operations/{name}")).await
    }
}
