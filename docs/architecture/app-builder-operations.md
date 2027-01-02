# App Builder: operator runbook

For whoever runs Nomi. The design and delivery record are in
[app-builder-integration.md](app-builder-integration.md).

Not yet done against real accounts: every procedure here was run against stand-ins for Google,
Cloudflare, Fly.io and the registry in the automated tests. Do the [rehearsal](#rehearsal) on
staging before pointing production at Cloud Run.

## From a new app to a deployed one

What's supposed to happen, and where. Anything that does something else is a bug.

1. **A person makes an app.** It's a project in Nomi; its files are in Nomi's storage.
2. **They open it.** The project gets one sandbox, shared by everyone who opens it. Nothing runs in
   the browser. A sandbox that sleeps wakes up when someone opens the project.
3. **They build it with the crew.** An app that talks to Postgres gets its own development database
   and login on the **shared database** (Admin → App databases). One with a Relay backend uses the
   shared development Relay.
4. **They share the preview** at `dev-*.<apps domain>`. It opens while the sandbox runs; otherwise a
   page says the owner has to open the app.
5. **They deploy.** Google Cloud Build builds the image and pushes it to the registry. The app gets
   its own published database and login, on the production database server (the shared one until you
   save a production address), and its migrations run there. The
   app and Relay run on Cloud Run and both connect to that database. Like in development, Relay is
   one service every published app shares, wherever the app is hosted. An operator provisions it in
   Admin → Relay, or the first deploy that needs it does and then carries on.
6. **It's live** at `<project-slug>-*.<apps domain>`, through the router Worker.

Development and published data are never in the same database, only on the same server. Nomi makes no
database server, and nothing falls back to Shipyard.

The shared database has to accept connections from the internet: Cloud Run has no fixed address. Put
`?sslmode=require` on both addresses if the server has TLS, so passwords and data are always encrypted
on the way. Its direct address needs a login with `CREATEDB` and `CREATEROLE`. An app's login may hold
32 connections and Relay's 40, so check the server's `max_connections`. Two Nomis (staging and
production) can't keep their Relay on one server; the second says so and stops.

## Set Google up from Admin

Admin → Configuration → App hosting → Google Cloud Run → **Set up Google Cloud** does most of the
Google sections below. Before it: the shared database under App databases; a Google Cloud project with
billing, a service account for Nomi with a JSON key, saved there with the region; Cloudflare's account
and token; and where Relay's images are.

1. Copy the command it shows into Cloud Shell. It turns the APIs on, makes `nomi-builder` and gives
   Nomi's service account its roles, some of them only for the setup. Nomi never holds the right to
   hand out rights, so a person does this.
2. Paste the key of the registry Relay's images are in and start. It finds the router's KV, makes the
   build bucket and the `nomi-images` repository, checks the shared database, and sets Relay up.
3. When it's ready, run the second command, which takes the setup's extra roles back.

What's set already is left alone, so a setup that stopped goes on from there. The steps below say what
it makes, and how to do it by hand.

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
4. **Router.** Production releases deploy `infra/cf-app-router`. Have it live before the switch: older versions don't know Cloud Run
   addresses. See its [README](../../infra/cf-app-router/README.md).
5. **Admin → Configuration.**
   - Build Runner: registry host, key and repository.
   - Domains: apps base domain.
   - App hosting → Cloudflare: account, token and routes KV. Cloud Run apps get their address there.
   - App hosting → Google Cloud Run: key, region, and the repository as
     `<region>-docker.pkg.dev/<project>/<repository>`. **Test connection**, then make it the active
     provider.

**Test connection** tries every part a publish needs (Cloud Run, builds, registry, databases, Relay,
addresses) and says what's missing for each. Run it after every change here, before anyone publishes.

Projects already published elsewhere move on their next publish. Their data doesn't: an app whose
database or Relay backend is already on Shipyard keeps it there.

## Optional: databases at Google instead

Not needed: published apps use the shared database. Saving a Cloud SQL address under App hosting makes
new ones go there instead.

One Cloud SQL server holds a database and login per published app, and one for Relay. Nomi makes them.

1. Turn on the Cloud SQL Admin, Compute Engine and Service Networking APIs.
2. Create a Cloud SQL for PostgreSQL server (16 or newer) in Cloud Run's region, with backups and
   point-in-time recovery on. Give it a private address on a VPC network, and a public address whose
   authorized networks hold only the address Nomi's server calls from. Nomi makes databases and runs
   migrations over the public one; apps use the private one.
3. Set `max_connections` for the apps you expect: an app's login may hold 32, Relay's 40.
4. Admin → Configuration → App hosting → Google Cloud Run:
   - Cloud SQL administrator address: `postgres://postgres:<password>@<public IP>:5432/postgres?sslmode=require`.
   - Cloud SQL private address: the private IP, with `:port` if it isn't 5432.
   - Private network (VPC): its name; `default` when left empty.
5. Give the deployer service account **Compute Network User**, so services can join the network.

From then on an app that uses Postgres gets its database at its first publish, and
Admin → Configuration → App databases lists it. Deleting a project lists its database for a person to
delete; nothing drops it by itself. New logins can still connect to the server's own `postgres`
database: `REVOKE CONNECT ON DATABASE postgres FROM PUBLIC;` closes it.

## Put Relay at Google

Projects with a Relay backend share one Relay for what they publish, each with its own schema and
logins. It's one instance that never sleeps, so it costs money all the time, and an update interrupts
it briefly.

1. Save the shared database under App databases.
2. Release Relay 0.1.6 or newer and see both images in the registry (`relay-service.yml` pushes them
   from `main` and from production tags). Admin → Configuration → Relay → Image version is 0.1.6 when
   it's empty; an older version saved there has to be changed.
   Setting a version that isn't pushed yet stops every new backend with "not found".
3. The same page → **Shared production Relay** → **Provision**, or let the first deploy do it. It takes a
   few minutes and says which step it's on. Setting it up again updates it and keeps its keys.

While the database, the images or Google isn't set, an app with a backend doesn't publish; its publish
says what's missing. Nothing falls back to Shipyard.

A project joins at its next publish if it has no live backend yet, or only one at Shipyard that failed
before any version went online. Secrets Nomi keeps at Google come
along; the publish names any that have to be set again.

## Build at Google

Cloud Build installs and builds published apps, so neither Nomi's server nor Shipyard does.

1. Turn on the Cloud Build and Cloud Storage APIs.
2. Create a private bucket, with a lifecycle rule that deletes objects after 1 day. Nomi deletes each
   build's files itself; the rule is for a build it was stopped in.
3. Make a service account named `nomi-builder` with **Logs Writer** and nothing else. The app's own
   code runs as it during a build, so any other role is one every app would have.
4. Give the deployer **Cloud Build Editor** on the project and **Storage Object Admin** on the bucket.
5. Admin → Configuration → App build runner: the bucket, the region if builds have to stay in one,
   and Google Cloud Build as the primary runner. Leave another runner on as the fallback, or switch
   them all off to build only at Google.

## Set up the shared database

Every app that uses Postgres gets databases of its own on one shared server: one for development and
one once it's published. Relay for published apps keeps its data there too.

1. At Sumopod, create a server for Nomi's apps only. Nothing else belongs on it. Turn its backups on:
   published apps' data is there.
2. Use a login that can create databases and logins (`CREATEDB CREATEROLE`). It doesn't have to be a
   superuser. PostgreSQL 13 or newer.
3. Admin → Configuration → App databases → **Development database**: the direct address, and the
   pooler's if there is one.
   The server needs a public IPv4 address or name; workspaces are allowed to reach it by themselves.
4. Start a workspace with an app that uses Postgres. `SELECT name, server, ready_at FROM
   workspace_databases;` shows its database.

New logins can still connect to the server's own `postgres` database, which is empty. To close it too:
`REVOKE CONNECT ON DATABASE postgres FROM PUBLIC;`.

**Production database**, on the same page, is where published apps and their Relay go. It can be the
same server with the same or another login, or a separate server. Leave it empty and published apps
use the development server. Its login needs `CREATEDB` and `CREATEROLE` too; Nomi says which one is
missing. Being allowed to create databases (`CREATEDB`) isn't enough, because every app gets a login
of its own. Changing it later moves nothing: published apps and Relay keep the database they have.

Changing the development server gives every app a new, empty development database at its next start. Published
apps keep the database they have, on the old server. Databases on the old
server are not dropped; once no published app is on it, delete that server at Sumopod, then
`DELETE FROM workspace_databases WHERE server = '<old host:port>';`.

## Optional: give one app a database somewhere else

Nomi makes each app's database on the shared server at its first publish. Do this only for an app
that has to keep its data elsewhere, before that publish.

1. At Sumopod, create a database and a login for this app only.
2. Admin → Configuration → App databases → **Add a database**: the app, `production`, the
   transaction pooler address and the direct address. Nomi connects to both before saving, and
   refuses the shared development database and one another app uses.
3. Publish the app.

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
| `GCP_APPS_SQL_ADMIN_URL`, `GCP_APPS_SQL_PRIVATE_HOST`, `GCP_APPS_VPC_NETWORK` | App hosting, Google Cloud Run (databases) |
| `CLOUD_BUILD_BUCKET`, `CLOUD_BUILD_REGION` | App build runner |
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
- [ ] With Cloud SQL set, publish an app that uses Postgres and was never published. It gets a database
      by itself, and the publish after that keeps its data.
- [ ] Publish with Google Cloud Build as the primary runner. The publish names it, the bucket is empty
      afterwards, and a build that fails shows its log.
- [ ] Set up the backend for published apps, publish two projects with a Relay backend, sign in to
      both, call a function, and see that neither reads the other's data.
- [ ] Publish a version that fails to start. The earlier one stays live.
- [ ] The project's logs show what the app printed.
- [ ] Back up the app's database, restore it into a new one, register that and publish.
- [ ] Roll back. Take offline. Publish again.
- [ ] Restart Nomi during a publish. It is closed after 30 minutes and the next one works.
- [ ] Take Secret Manager Admin away, delete the project, and see it listed as failing. Give the role
      back, and the service, secrets and identity go.
- [ ] Delete the database at Sumopod and mark it as deleted.
