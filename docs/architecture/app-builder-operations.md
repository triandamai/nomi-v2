# App Builder: operator runbook

For whoever runs Nomi. The design and delivery record are in
[app-builder-integration.md](app-builder-integration.md).

Not yet done against real accounts: every procedure here was run against stand-ins for Google,
Cloudflare, Fly.io and the registry in the automated tests. Do the [rehearsal](#rehearsal) on
staging before pointing production at Cloud Run.

## Set up Cloud Run

1. **Google Cloud project.** Use one that holds nothing else. Turn on the Cloud Run Admin, Secret
   Manager, IAM, Artifact Registry and Cloud Logging APIs.
2. **Artifact Registry.** Cloud Run can't pull from the Shipyard registry, so put a repository in
   front of it: format Docker, mode Remote, custom upstream `https://<registry host>`, with a
   Shipyard registry key that can read. Same region as Cloud Run.
3. **Deployer service account.** Make one for Nomi with these roles on the project, and a JSON key:

   | Role | For |
   | --- | --- |
   | Cloud Run Admin | Services, revisions, traffic |
   | Service Account Admin | One identity per app |
   | Service Account User | Running an app as its identity |
   | Secret Manager Admin | Storing secrets and letting one app read its own |
   | Artifact Registry Reader | Checking images |
   | Logs Viewer | Showing a project what its app printed |

   Cloud Run's own service agent needs Artifact Registry Reader too if the repository is in another
   project.
4. **Router.** Deploy `infra/cf-app-router` before the switch: older versions don't know Cloud Run
   addresses. See its [README](../../infra/cf-app-router/README.md).
5. **Admin → Configuration.**
   - Build Runner: registry host, key and repository.
   - Domains: apps base domain.
   - App hosting → Cloudflare: account, token and routes KV. Cloud Run apps get their address there.
   - App hosting → Google Cloud Run: key, region, and the repository as
     `<region>-docker.pkg.dev/<project>/<repository>`. **Test connection**, then make it the active
     provider.

Projects already published elsewhere move on their next publish.

## Set up development databases

Private workspaces give each app that uses Postgres a database of its own on one shared server.

1. At Sumopod, create a server for development only. Nothing else belongs on it.
2. Use a login that can create databases and logins (`CREATEDB CREATEROLE`). It doesn't have to be a
   superuser. PostgreSQL 13 or newer.
3. Admin → Configuration → App databases: the shared development direct address, and the pooler's if
   there is one.
   The server needs a public IPv4 address or name; workspaces are allowed to reach it by themselves.
4. Start a workspace with an app that uses Postgres. `SELECT name, server, ready_at FROM
   workspace_databases;` shows its database.

New logins can still connect to the server's own `postgres` database, which is empty. To close it too:
`REVOKE CONNECT ON DATABASE postgres FROM PUBLIC;`.

Changing the server gives every app a new, empty database at its next start. Databases on the old
server are not dropped; delete that server at Sumopod, then
`DELETE FROM workspace_databases WHERE server = '<old host:port>';`.

## Give an app its database

Sumopod has no documented API for databases, so a person makes them.

1. At Sumopod, create a database and a login for this app only.
2. Admin → Configuration → App databases → **Add a database**: the app, `production`, the
   transaction pooler address and the direct address. Nomi connects to both before saving, and
   refuses the shared development database and one another app uses.
3. The app can be published. Until then publishing an app that keeps data says it needs one.

To change a password, change it at Sumopod, add the same app again, and publish the app. The running
version keeps the old address until then.

## What a publish does

Build, image, migrations, a new revision without visitors, a check, then all visitors. A failure
before the last step leaves the version people see as it was. Migrations run over the direct address
in one transaction and are written down where Drizzle does, so the app doesn't run them again.

A migration that ran stays when a later step fails, and a rollback doesn't undo one. Migrations that
remove or rename something should ship one publish after the code stopped using it.

## Back up and restore an app's database

Sumopod documents no way to do this from outside its dashboard, so check what your plan backs up by
itself, and take your own copy before a risky publish. Use the **direct** address and a `pg_dump` at
least as new as the server. Copies hold people's data: keep them encrypted and delete old ones.

```sh
pg_dump --format=custom --no-owner --no-privileges --file=app.dump "$DIRECT_URL"
```

To restore, never write over the live database:

1. At Sumopod, create a new empty database and login.
2. Restore into it. All or nothing:

   ```sh
   pg_restore --no-owner --no-privileges --exit-on-error --single-transaction \
     --dbname="$NEW_DIRECT_URL" app.dump
   ```
3. Admin → Configuration → App databases: add the same app again with the new addresses.
4. Publish the app. It uses the new database from then on. The record of migrations is in the copy, so
   they don't run twice.
5. What was saved between the copy and the publish is only in the old database. Keep it until nobody
   needs that, then delete it at Sumopod.

## Limits

| Setting (App hosting → Google Cloud Run) | Default | Reached |
| --- | --- | --- |
| Most apps on Cloud Run | 90 | New apps can't be published; existing ones can |
| Most publishes per app in a day | 50 | Refused until some are 24 hours old. Rollbacks still work |
| Most instances per app | 3 | Google stops adding instances |

Google allows 100 service accounts per project by default and each app takes one. Have that quota
raised before raising the first limit. Workspace minutes are limited per person in Sandbox settings.

## Watch

- **Admin → Configuration → App hosting** shows apps against the limit, publishes running and today,
  minutes used, and what is left from deleted projects.
- **Logs worth an alert:**

  | Message | Meaning |
  | --- | --- |
  | `app cleanup: a deleted project's app is still online` | Five failures or more. See below |
  | `app cleanup: closing a publish that was cut off` | Often: Nomi restarts mid-publish |
  | `app worker: … failed` | The housekeeping itself can't reach Nomi's database |

- At Google, set a budget alert. Nomi doesn't track what Google charges.

## Recover

**A bad version is live.** Open the project's Deploy, pick the last good publish, roll back. The
earlier revision is checked before it gets visitors.

**An app has to go offline now.** Take it offline from Deploy. Google closes it to the internet
whether or not Cloudflare answers. If Nomi itself is down, set the service's ingress to *Internal* in
the Google console; publishing opens it again.

**Publishes hang or say one is already running.** A publish still running after 30 minutes was cut
off by a restart. The worker closes it within a minute and tells the project; publish again. If it
isn't closed, the worker isn't running.

**A deleted project's app is still online.** The reason is in the database, not in Admin:

```sql
SELECT project_id, attempts, retry_at, last_error FROM app_deletions ORDER BY created_at;
```

Fix the cause, mostly a role or a revoked key, then `UPDATE app_deletions SET retry_at = NULL;` to try
within a minute. Taking down something already gone is fine. Rows wait untouched while their
provider has no credentials in Admin, so keep a provider's credentials until its apps are gone.

**A deleted project had a database.** App hosting lists it. Delete it at Sumopod, then **Mark as
deleted**. This matters most for closed accounts: the data is only gone once you do.

**A key leaked.** Make a new Google key, save it in Admin, test, delete the old one. Running apps
don't use it. For an app's own secret, save the new value and publish.

**Google Cloud Run is down in the region.** Apps there are down; nothing moves by itself. Changing
the region setting affects the next publish of each app, which makes a second service there. The old
region's service then has to be deleted by hand.

**A preview says it couldn't reach its development database.** The shared server didn't answer or
refused; the worker's log line `workspace: the shared development server refused` names the step. Fix
it, then restart the preview. Until then the app runs on temporary data.

## Environment variables

Everything can be saved in Admin instead, which wins and is encrypted. Use these when a deployment has
to work before anyone signs in.

| Variable | Admin → Configuration |
| --- | --- |
| `FLY_SPRITES_API_TOKEN`, `FLY_SPRITES_API_BASE` | Sandbox |
| `SUMOPOD_DEV_DIRECT_URL`, `SUMOPOD_DEV_TRANSACTION_POOLER_URL` | App databases |
| `SHIPYARD_REGISTRY_URL`, `SHIPYARD_REGISTRY_KEY` | Build Runner |
| `APP_HOSTING_PROVIDER` | App hosting, active provider |
| `GCP_APPS_SERVICE_ACCOUNT_KEY`, `GCP_APPS_REGION`, `GCP_APPS_IMAGE_REPOSITORY` | App hosting, Google Cloud Run |
| `GCP_APPS_MEMORY_MB`, `GCP_APPS_MAX_INSTANCES`, `GCP_APPS_RUNTIME_IMAGE`, `GCP_APPS_API_BASE` | App hosting, Google Cloud Run (optional) |
| `CF_APPS_ACCOUNT_ID`, `CF_APPS_API_TOKEN`, `CF_APPS_KV_NAMESPACE_ID`, `CF_APPS_ZONE_ID` | App hosting, Cloudflare |

`PREVIEW_HOST_SUFFIX` is set on the frontend only ([steps](../cloudflare-deployment.md#preview-hosts)).
The Fly egress allowlist, registry repository and limits can only be saved in Admin.

An app itself gets `DATABASE_URL`, `PORT` and `NODE_ENV` from Nomi, and its own secrets by name.
`NOMI_PREVIEW` is set in previews only.

## Rehearsal

On staging, with a throwaway project and Sumopod database. Note the date and what surprised you in
the ledger.

- [ ] Start a private workspace with an app that uses Postgres. The workspace starts, the app saves
      something, and it's still there after a stop and a start.
- [ ] Delete that project. Its row leaves `workspace_databases` within a minute or two.
- [ ] Test connection succeeds for Google Cloud Run.
- [ ] Publish an app without data. The address answers through Cloudflare, and the image digest in
      Google matches the publish's.
- [ ] Add a database, publish an app with a migration, and see its table.
- [ ] Publish a version that fails to start. The earlier one stays live.
- [ ] The project's logs show what the app printed.
- [ ] Back up the app's database, restore it into a new one, register that and publish.
- [ ] Roll back. Take offline. Publish again.
- [ ] Restart Nomi during a publish. It is closed after 30 minutes and the next one works.
- [ ] Take Secret Manager Admin away, delete the project, and see it listed as failing. Give the role
      back, and the service, secrets and identity go.
- [ ] Delete the database at Sumopod and mark it as deleted.
