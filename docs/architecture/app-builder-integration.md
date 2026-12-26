# App Builder integration architecture audit

**Status:** Milestones 0–6 are built in this repository. What's left is done by the owner against real
accounts: the live check of Fly and Sumopod, the preview hosts' DNS and route, and the staging
[rehearsal](app-builder-operations.md#rehearsal). See also
[Differences from the brief](#differences-from-the-brief).

## Delivery tracker

Tracking is maintained in this repository at the code owner's direction; Portal tracking is
intentionally not used. Update this ledger as each task changes state, and mark a milestone complete
only after its exit criteria and tests are met.

| Milestone | Status |
| --- | --- |
| 0 — Architecture audit | Complete |
| 1 — Provider foundations | Complete (live provider check is owner-run) |
| 2 — Workspace lifecycle | Complete |
| 3 — Preview | Complete (needs the preview hosts set up to be used) |
| 4 — Production build | Complete (a push to the real registry is owner-run) |
| 5 — Production deploy | Complete (a publish to a real Google project and Sumopod database is owner-run) |
| 6 — Operations | Built; the staging rehearsal is owner-run |

### Milestone 1 task checklist

- [x] Make Sprite creation explicitly request durable storage.
- [x] Add checkpoint create/restore operations with stable IDs and provider-confirmed completion.
- [x] Add provider-level network-policy read/write with validation and before-start ordering.
- [x] Define the supported Sumopod development connection contract without undocumented management API calls.
- [x] Add the shared development connection URLs to existing Admin Configuration as encrypted secrets.
- [x] Run the database-backed Admin persistence/redaction test.
- [x] Add adapter coverage for Fly request mapping, idempotency, completion, error, retry-after, and egress ordering.
- [x] Let workspaces reach the shared development server through the egress allowlist, on its database ports only.
- [ ] Verify Fly and Sumopod connectivity against approved non-production resources (owner-run).

### Remaining phase task ledger

- **Milestone 2 — Workspace lifecycle (complete):** [x] configure and enforce Fly egress rules through the existing reconciler before create/resume; [x] apply policy changes to already-running Sprites with fail-closed behavior; [x] retain existing project/reconciler and command-queue paths for create/start/stop/exec; [x] connect checkpoint/restore to the existing project-run queue and Koda tools; [x] use stable checkpoint IDs for provider retry safety; [x] run database-backed policy-sweep, per-command authorization, and organization-isolation tests.
- **Milestone 3 — Preview:** [x] keep Fly Sprite services private; [x] add project-scoped authenticated HTTP preview proxy; [x] validate Sprite preview destinations and prevent provider credential leakage; [x] support WebSockets; [x] add database-backed authorization and bounded provider-failure tests; [x] implement inactive-workspace wake through the existing reconciler.
- **Milestone 4 — Production build:** [x] freeze a deterministic, secret-filtered source snapshot before the existing build runners execute; [x] persist its content digest in the existing publish manifest and object storage; [x] use committed lockfiles with npm ci, pnpm frozen-lockfile, or Yarn immutable installs in existing build runners; [x] define/test digest-addressed OCI image references and metadata for the future Cloud Run handoff; [x] validate and build existing pinned SSR templates for Cloud Run; [x] implement the approved Shipyard registry host/key configuration and tested OCI manifest push; [x] wire image build/push into publish; [x] persist the returned image digest; [x] verify credentials are absent from snapshots and images.
- **Milestone 5 — Production deploy (complete):** [x] support operator-managed production database registration until Sumopod management APIs are verified; [x] run migrations with direct connections; [x] deploy and verify Cloud Run revisions; [x] promote/roll back traffic and publish the Cloudflare route.
- **Milestone 6 — Operations:** [x] add quotas and usage accounting; [x] clean up stale workspaces/resources idempotently; [x] add monitoring and recovery procedures; [x] document the [operator runbook](app-builder-operations.md); [ ] rehearse it on staging (owner-run).

### Completion review, 25 December 2026

Comparing the code with the brief found parts missing behind boxes already ticked. Now done:

- [x] **Development database per workspace.** The shared server's addresses were saved in Admin and used
  by nothing, so workspaces ran on a throwaway database inside the app. Each app that talks to
  Postgres now gets its own database and login there (`workspace_database.rs`, migration 0241). See
  below.
- [x] **Egress to that server.** The allowlist only covered web traffic, which would have blocked it.
- [x] **Cloud Run logs.** The project's logs were always empty; they're read from Cloud Logging now.
- [x] **Transaction pooler.** Koda's database guide used prepared statements, which a transaction pooler
  can't keep. New apps turn them off. **An app made before this needs `{ prepare: false }` added to
  its `postgres(…)` call before it's published against a pooler.**
- [x] **Production backup and restore** procedure in the [runbook](app-builder-operations.md#back-up-and-restore-an-apps-database),
  run once on a local server.
- [x] **Events** `database.provisioned`, `migration.completed` and, for Cloud Run, `publish.started`, and the [list of all of them](#lifecycle-events).
- [x] **Environment variables**, in the [runbook](app-builder-operations.md#environment-variables).

**How the development database works.** When a private (Fly) workspace starts its dev server and the
app uses Postgres, Nomi makes a database and a login on the shared server, once, and starts the app
with `DATABASE_URL`. It's a whole database, not a schema, because Drizzle's migrations write
`REFERENCES "public"."…"`. Other apps' logins can't open it, and its login can't make databases or
logins. The pooler is used when it accepts the new login, otherwise the direct address. If the server
doesn't answer, the preview still starts, on temporary data, and says so in its output. The `apps`
worker drops the database and login after the project is deleted.

The browser never gets the address. Koda's commands don't either, and it's removed from command
output and from the dev server's output. Code in the workspace can still read it, as the app must; an
encoded copy would not be caught. It opens that app's development data only. Fly keeps the start
command in the workspace's `/tmp`, so a checkpoint contains it too.

Apps made before this keep the database inside the app while previewing: their code checks
`NOMI_PREVIEW` first. Boat, Nirvana and browser previews are unchanged.

### Differences from the brief

- **Health endpoint.** Starters have none. Nomi asks the app's front page before visitors move to a
  new version, which also catches an app that starts but can't render.
- **Framework version.** Not a column. It's in the app's `package.json` and lockfile, which the frozen
  source snapshot of each publish keeps.
- **Preview hosts** are set with `PREVIEW_HOST_SUFFIX` on the frontend, not in Admin: the Worker needs
  it before it can ask the backend anything, and it must match a DNS record and a route.
- **Audit.** Who published, rolled back or registered a database is in those rows; the rest is
  structured logs. There is no separate audit table.
- **Next and Nuxt** are left out at the code owner's direction.
- **Fly's rule format, to check live.** Fly documents no `port` for a domain rule, and Nomi sends one
  (443). If Fly refuses it, workspaces won't start: that's the first thing the live check shows.

### Lifecycle events

Sent on `project/{id}/stream`. The row is saved first and stays the truth; the event only tells open
pages to look again.

| In the brief | At Nomi | Kept in |
| --- | --- | --- |
| `workspace.created`, `.started` | `SandboxChanged`: `waking` | `project_sandboxes.state` |
| `workspace.ready`, `.stopped`, `.failed` | `SandboxChanged`: `running`, `stopped`, `error` | `project_sandboxes.state` |
| `database.provisioned` | `DeployChanged`: `database.provisioned` | `workspace_databases.ready_at` |
| `build.started`, `deployment.started` | `DeployChanged`: `publish.started` (Cloud Run) | `project_publishes` (`running`) |
| `migration.completed` | `DeployChanged`: `migration.completed` | the publish's `manifest.database` |
| `build.completed`, `deployment.healthy` | no event; both come before the result | the publish's `manifest` |
| `deployment.published` | `DeployChanged`: `publish.succeeded` | `project_publishes` (`succeeded`) |
| `build.failed`, `deployment.failed` | `DeployChanged`: `publish.failed`, `publish.failure` | `project_publishes.error` |
| `deployment.rolled_back` | `DeployChanged`: `publish.succeeded` | `project_publishes.rollback_of` |

### What was reused and what is new

**Reused:** projects, versions and file storage; the workspace reconciler, worker and Koda's tools;
publish requests, publishes and their routing; encrypted Admin settings; project events; domains; the
Cloudflare router; build runners.

**New:** `nomi-cloudrun`; in `nomi-server`, `cloud_run_deploy`, `app_database`, `workspace_database`,
`app_cleanup`, `oci_build`, `source_snapshot` and the workspace preview route; the `apps` worker loop;
Admin's App databases and operations panels; migrations 0216, 0217 and 0241.

### Milestone 3 implementation note

A dev server names its files (`/@vite/client`, `/src/…`) and its live-reload socket from the root of
its host, so the path-prefixed proxy of the first slice could not show a real app. Each workspace now
has a host of its own, `<project id without dashes><PREVIEW_HOST_SUFFIX>`:

1. `GET /api/projects/:id/sandbox` gives a member a `preview_grant` for a private (Fly) workspace:
   signed, for that project and person, good for 6 to 12 hours, the same one for hours at a time so
   the frame doesn't reload. Boat and Nirvana previews keep their own address.
2. The frontend server turns it into `https://<host>/__nomi/open?grant=…`, which swaps it for a
   cookie the app can't read. The Worker (`cloudflare/proxy.js`) and `server.js` share
   `ws-proxy/preview-host.js` for this.
3. Every request and WebSocket goes to `/api/projects/:id/sandbox/preview/*`
   (`routes/sandbox_preview.rs`), which checks the grant and the person's current access, adds the
   provider credential, and relays. A stopped workspace is woken through the existing reconciler and
   the page says so; one that keeps failing is not woken again.

An app that sends its own `Authorization` header to its own server doesn't get it through a private
preview: Fly uses that header for its own credential.

### Milestone 4 implementation note

After a publish through Fly succeeds, `oci_build.rs` makes the same build into a container image and
pushes it, when a registry is set in Admin → Configuration → Build Runner. No container engine is
involved: the base image's layers are copied as they are and the app is one layer on top. The result
is in the publish's manifest as `oci_image`: the exact image (`host/repository@sha256:…`) and the
base image's digest, or why there is none. It never changes whether the publish succeeded, and a
rollback carries the image it goes back to.

Before anything is sent, the layer is searched for files named like credentials (outside
`node_modules`) and for the values Nomi holds for this publish: the backend's service key, the Fly
token, the signing key, the builder key and the registry key. A hit stops the push and names the
file, not the value. An encoded or split-up value would not be found. Source snapshots are filtered
by file name.

`scripts/check-production-images.sh` builds every starter (SvelteKit, React, Vue, Astro, static)
with the real build runner, pushes to a registry on the same computer, and starts each image as
Cloud Run would: its own port, not root. The Production images workflow runs it when the code
involved changes. Next and Nuxt are left out at the code owner's direction.

### Milestone 5 implementation note

`nomi-cloudrun` is the Google adapter; `cloud_run_deploy.rs` runs a publish behind the existing
deployment routing. Each app has its own Google service account that can read only its own secrets.
A new revision is deployed with all traffic still on the old one, checked at its own address, and
only then given visitors; rollback takes the same path. The Cloudflare router reads
`app:<service>` with an `origin` and forwards there. Going offline closes the service at Google, so
it holds even when Cloudflare can't be reached.

Production databases are registered in Admin → Configuration → App databases (`project_databases`).
Addresses are encrypted and never sent back; a database belongs to one app. `app_database.rs` runs
the app's Drizzle migrations over the direct address, in one transaction.

Google's documentation doesn't say whether an Artifact Registry remote repository keeps the digest
of a Shipyard image. If it doesn't, the first real publish fails at the deploy step, before any
visitor is moved.

### Milestone 6 implementation note

A trigger on `projects` writes what a deleted project has online into `app_deletions`, whichever way
it was deleted, and the new `apps` worker loop takes it down and retries. Before this, closing an
account or deleting a project in Admin left Cloudflare and Fly.io apps running, and Fly.io apps
outside production were never deleted. Both paths now also queue the built bundles, and Admin's
queues the Shipyard app. The same loop closes publishes a restart cut off. Stale workspaces were
already covered by `sandbox_cleanup.rs`.

Limits on apps and daily publishes apply to Cloud Run only, so nothing changes for other hosts.
Admin → Configuration → App hosting shows use against them. Spend at Google isn't tracked.

### What an operator sets up

- **Cloud Run and app databases** ([runbook](app-builder-operations.md)).

- **Preview hosts** ([steps](../cloudflare-deployment.md#preview-hosts)). Until then a private
  workspace's preview says it has no address yet.
- **Registry:** host, key (`registry:manage`) and repository in Admin → Configuration → Build Runner.
  The Shipyard docs don't state an upload size limit; the first real push will show whether the
  largest layer fits.
- **Fly and Sumopod:** the live connectivity check in Milestone 1.

### Milestone 1 implementation note

The existing `nomi-sandbox::FlySpritesProvider` is extended; no new crate or dependency was added.
Sprite creation explicitly disables ephemeral disk. Checkpoints use stable caller-supplied IDs,
return success only after the API's completion frame, and verify an existing checkpoint before
treating a retry as success. Admin → Configuration → Sandbox now requires a saved Fly egress domain
allowlist before Fly can create or resume workspaces. The existing `SandboxManager` passes HTTPS
domain rules to the provider before creation and reapplies them before resume; missing policy keeps
provider credentials available only for stop-only cleanup. Boat and Nirvana retain their existing
create/resume path. Fly rate-limit responses preserve `Retry-After`.
When the worker loads a new Fly policy, it sweeps running Sprites under the existing workspace
lease and applies the policy in bounded batches. Leased rows are retried on later worker ticks.
If policy replacement fails, the worker stops the Sprite and withdraws its preview; if stopping
also fails, it withdraws the stored preview reference, marks the workspace unavailable, and relies
on the existing reconciler to retry the stop. The sweep is idempotent for the manager lifetime and
runs again after worker restart. No migration or new service was added.

Checkpoint create/restore are now exposed through the existing `AgentCodeInteractor` tools and
stored as internal operations in `project_runs`. The existing sandbox worker dispatches these
operations through `SandboxProvider`; the browser runner explicitly cannot claim them. Run status
is only marked successful after provider confirmation, and retrying uses the same checkpoint ID.
After restore, the existing sandbox row is marked out of sync so the worker replays canonical
`ProjectStore` files and dependency state before it claims a later command. Restore therefore does
not rewind the canonical project version; versioned project files remain the source of truth. No
new operation table, migration, provider path, or dependency was added.

The cross-organization checkpoint authorization, end-to-end queue/resync, and running-policy sweep
tests are written and the server integration suite compiles, but they need a configured
`DATABASE_URL` to run. Live Fly and Sumopod connectivity checks remain owner-run. The
`nomi-sandbox` suite (96 tests), the 16 worker library tests, targeted checkpoint-tool tests,
worker provider-dispatch test, server/worker `cargo check`, and integration-test compilation pass.
The latest full server library run had 302 passing tests; its two database-backed tests could not
start because `DATABASE_URL` is unset.

Sumopod's official documentation index lists API references for its AI and Managed Payment
products, but not database management. The database guides document dashboard-driven provisioning
and Transaction Pooler, Session Pooler, and Direct Connection modes. The existing generic
Admin → Configuration path now includes a `sumopod` section with encrypted secret fields for the
shared development Transaction Pooler URL and Direct URL; it inherits the existing admin
permission checks and secret redaction. `SUMOPOD_DEV_TRANSACTION_POOLER_URL` and
`SUMOPOD_DEV_DIRECT_URL` are environment fallbacks. No database-management API, route, migration,
or new dependency was added. Per-application production connections remain operator-managed and
out of this global development setting.

The Fly egress allowlist is a saved-only `DomainList` setting in the existing Sandbox section. It
is rendered by the existing Admin form; a non-empty allowlist is required for Fly to be considered
ready.

The owner will perform the real connection check against an approved non-production database.
Neither Fly nor Sumopod provider connectivity was tested against live resources in this slice.

Local checks: `nomi-settings --lib` passed all 22 tests; the Fly provider integration target passed
18 tests and the unsupported-provider egress-refusal test passed; `nomi-worker --lib` passed all 22
tests; `cargo check -p nomi-server -p nomi-worker` and `cargo test --no-run -p nomi-server -p
nomi-worker` passed. The `nomi-server --lib` suite had 301 passes; its two MCP database tests
could not start because `DATABASE_URL` is not configured. `git diff --check` and relative Markdown
link checks passed. The focused rustfmt check still reports broad pre-existing formatting drift in
these Rust files; no unrelated whole-file reformat was applied. No live Fly or Sumopod resources
were contacted.

## Executive summary

Nomi already has most of the control-plane foundations an App Builder needs: Rust owns project
state and agent execution; projects, organizations, roles, versioned source files, project
commands, a coding-agent tool system, an asynchronous workspace reconciler, and provider
abstractions already exist. Existing adapters cover Fly.io Sprites, Cloudflare, Fly.io Machines,
and Shipyard for distinct purposes.

The integration should extend those foundations rather than create another control plane. In
particular:

- Use `projects` as the application record, existing project version/blob storage as the source of
  immutable snapshots, `project_sandboxes` and its worker as the development workspace lifecycle,
  the coding agent's existing `AgentCodeInteractor` as its workspace API, and existing project
  publish records/routes as the production lifecycle.
- Extend the existing Fly Sprites 2 adapter for persistent-disk configuration, checkpoint/restore,
  and network policy. Do not use the separate Fly Machines deployment adapter as a substitute for
  Sprites.
- Add no Sumopod provisioning endpoints unless Sumopod publishes and supports them. The official
  [documentation index](https://docs.sumopod.com/llms.txt) lists API references for AI and Managed
  Payment, while the database guides describe dashboard provisioning and connection details; no
  database-management API for create/delete/credential provisioning is documented. Start with an
  operator-provisioned resource workflow and a narrow provider contract.
- Add Cloud Run as a new production runtime behind the existing deployment routing and publish
  lifecycle. Existing Cloudflare app routing currently dispatches to Workers for Platforms, not
  Cloud Run services, so it needs an extension for origin routing and authorized workspace
  previews.
- Keep the existing `shipyard`, `cloudflare`, and `fly` behavior for current projects. App Builder
  can select Cloud Run for its own deployment lifecycle; this audit does not recommend migrating
  existing projects or changing the platform's default provider.
- **Do not use Nirvana in the App Builder path.** Development workspaces use Fly.io Sprites 2;
  production builds/deployments use the separate immutable OCI/Artifact Registry and Cloud Run
  path. Keep any existing Nirvana support for unrelated or legacy platform workflows unchanged;
  do not expose Nirvana as an App Builder provider choice.
- Make App Builder operations configurable through the existing **Admin → Configuration** and
  admin scaffold surfaces. The architecture's provider choices remain fixed; admins configure
  credentials, resource policies, rollout, limits, and supported template activation rather than
  selecting a different infrastructure architecture.

## Audit scope and current architecture

The complete tracked repository inventory was reviewed by top-level subtree and package/module
structure, followed by focused inspection of the Rust workspace, relevant SQL migrations, scaffold
templates, provider clients, routes, worker loops, agent tools, deployment workflows, and existing
architecture/runbook documents. The repository is a multi-product monorepo:

| Area | Current responsibility |
| --- | --- |
| `backend/` | Rust Cargo workspace. `nomi-server` is the Axum API and application layer;
  `nomi-worker` runs background loops; `nomi-app` starts the API/orchestrator and worker binaries.
  Domain and adapter crates are separated under `backend/crates/`. PostgreSQL schema changes are
  additive numbered SQL migrations under `backend/migrations/`. |
| `backend/crates/nomi-agent-core/` and agent crates | Agent runtime, delegation, tool catalogue,
  tool permissions, coding-agent interfaces, and agent-owned storage boundaries. The coding agent
  is `nomi-agent-coding` (Koda). |
| `backend/crates/nomi-server/src/` | Project/application state, HTTP routes, settings access,
  authorization, workspace reconciliation, publishing, deployment routing, and provider glue. |
| `backend/crates/nomi-worker/` | Separate workers for agent turns, scheduling, background work,
  workspace reconciliation and cleanup, among other platform tasks. |
| `relay/` | Separately deployable Rust Relay service with its own control plane and schema. It is an
  existing project backend option, not a substitute for the mandated Sumopod-managed PostgreSQL
  provider. |
| `frontend-new/`, `frontend/`, `desk/`, `native/` | Product user interfaces and clients. The
  App Builder backend can be integrated behind the existing API/frontend boundaries; this
  milestone does not require a UI change. |
| `scaffolds/` | App starter files embedded and seeded by the backend. Scaffold definitions can
  also be managed through the existing admin scaffold facility. |
| `infra/cf-app-router/` | Cloudflare Workers for Platforms dispatch router for published Nomi
  apps and custom hostnames. |

There is no generic application command bus or durable, platform-wide infrastructure event bus.
The existing system uses domain routes and tool calls, database-backed work/desired state, worker
reconciliation, provider callbacks, `agent_events`, and project-scoped MQTT notifications. New
App Builder lifecycle operations should follow those existing patterns rather than introduce a
second bus.

## Existing reusable components

| Capability | Classification | Existing implementation and fit |
| --- | --- | --- |
| Application/project state and organization scope | **EXISTING** | `projects` already includes
  `org_id`, owner, project kind, stack, backend, and lifecycle state. Organization memberships and
  `can_open_project` establish isolation. Existing project records should remain the application
  aggregate. |
| Source files and versioned source | **EXISTING** | `project_files`, `project_versions`,
  `project_version_files`, `files_version`, and `nomi-storage::ProjectStore` provide current files,
  version history, and content-addressed file blobs. `project_publishes` already records version,
  files version, source key, provider, and publish status. Materialize a frozen snapshot from this
  source of truth; do not create a second source repository. |
| Development workspace lifecycle | **EXTEND** | `nomi-sandbox::SandboxProvider`,
  `project_sandboxes`, `sandbox_instances`, leases, retry state, deletion outbox, and
  `sandbox_worker` already implement one reconciled sandbox per project. `SandboxManager` owns
  desired state and retries. Existing workspace operations include create/get/resume/stop/delete,
  command execution and output, file sync, port exposure, usage, and idempotent creation intent.
  Add the missing Sprites 2 capabilities without replacing the reconciler. |
| Agent file/command/preview interface | **EXTEND** | `nomi-agent-core::AgentCodeInteractor`,
  `CodeInteractorSandboxOps`, and `nomi-agent-coding` expose project file operations,
  `run_command`, dev-mode start, and preview retrieval. Koda's command parser restricts executable
  programs and disallows shell operators. Extend this existing interface only for workspace
  lifecycle actions not already represented. Do not expose a second terminal/filesystem system. |
| Project access and agent authorization | **EXISTING** | Auth claims, `can_open_project`,
  project roles/admin checks, organization membership, and `agent_permissions` exist. Existing
  project routes authorize before workspace and deploy operations. Preserve these checks and apply
  them to every new infrastructure command and preview request. |
| Provider configuration/secrets | **EXTEND** | `nomi-settings` stores secret
  configuration encrypted and redacts values; provider config includes Sprites, Fly app hosting,
  and Cloudflare fields. `project_secrets` stores secret names while values are held outside
  Nomi's source/model path. Extend the existing Admin → Configuration sections for App Builder
  settings and add a Cloud Run/Secret Manager reference path; never pass platform or production
  credentials to agent tools. Keep Nirvana fields that belong to existing non-App-Builder
  workflows, but do not include Nirvana in the App Builder settings or provider choices. |
| Agent execution and tool registration | **EXISTING** | `nomi-agent-core::ToolCatalog`, Koda's
  `TOOL_NAMES`, `CodingAgent::execute_tool`, and existing code-interactor traits own tool
  discovery and execution. No separate orchestration runtime is required. |
| Command queue/execution | **EXISTING** | `project_runs` stores validated commands. Browser
  runtimes or the sandbox worker claim and complete them; Koda waits on the same row. The server
  and sandbox workers remain the execution owners. Workspace APIs should enqueue/observe through
  this path instead of executing agent commands in a new service. |
| Lifecycle notifications | **EXTEND** | `project_events` sends project-scoped MQTT
  notifications; sandbox state is published as a phase-only `SandboxChanged` message. Provider
  callbacks update deployment state. Extend existing event naming and publish only after confirmed
  provider success. Durable operation rows, not MQTT, remain the source of truth. |
| App build routing | **EXTEND** | `AppBuildRunner` and `RoutingBuildRunner` select current
  build providers and prepare Cloudflare or Node output; build execution uses existing sandbox or
  Shipyard facilities. These produce framework artifacts, not immutable OCI images. Reuse the
  routing, source preparation, test/build validation and error-report patterns, but add an OCI
  output/push path. Never use the development Sprite as production runtime. |
| Publish/deploy orchestration | **EXTEND** | `publish_requests`, `project_publishes`,
  publish routes, Koda's publish tool, `DeployInteractor`, and `RoutingDeployInteractor` implement
  authorization, state, rollback, status, logs, provider selection, and deploy notifications.
  Add a Cloud Run interactor and provider kind without replacing the application lifecycle. |
| Existing deployment providers | **EXISTING** | `nomi-shipyard` handles Shipyard; `nomi-cloudflare`
  manages Workers for Platforms deployment, secrets, KV routes, and custom hostnames;
  `nomi-fly` manages Fly Machines, app secrets, machine rollout, and certificates. These
  integrations are not Cloud Run or Sprites 2 and must not be conflated. |
| Custom domains and edge routing | **EXTEND** | `project_domains` tracks hostname
  ownership, DNS/TXT verification, primary domain, and HTTPS status. Cloudflare custom hostname
  operations and the `infra/cf-app-router` Worker already route hostnames to dispatched app
  Workers. Extend the router's destination resolution for Cloud Run and authorized previews; keep
  domain ownership in `project_domains`. |
| Database app integration patterns | **EXISTING** | Existing project backend selection, Relay
  dev/prod instances, project database routes, table/query inspection, and migration support are
  useful patterns. `project_relays` is Relay-specific, not a generic Sumopod resource record, and
  should not be repurposed. |
| Framework templates | **EXTEND** | Current persisted stack/scaffold capability supports
  SvelteKit and other present stacks; built-in scaffolds are SvelteKit frontend-only and
  SvelteKit+Relay. The existing template seeder/admin mechanism should be extended rather than
  replaced. |

## Genuinely missing components

| Requirement | Classification | Gap found |
| --- | --- | --- |
| Sumopod adapter and application database resource references | **NEW** | No Sumopod provider adapter,
  application-database resource model, or independent migration tracking exists. The existing
  encrypted settings registry now stores the shared development Transaction Pooler and Direct
  connection URLs, but it does not provision databases or associate them with applications. Public
  docs describe connection methods but no documented management API for provisioning databases or
  credentials. |
| Isolated production OCI build and registry push | **NEW** | Existing build runners do not create
  OCI images or push immutable digests to Google Artifact Registry. |
| Cloud Run production provider | **NEW** | No Cloud Run service, revision, traffic promotion, rollback,
  or deletion adapter exists. The existing `nomi-fly` adapter targets Fly Machines. |
| Cloud Run routing destination in Cloudflare app router | **EXTEND** | The current router dispatches
  to a Workers for Platforms namespace and maps domains to a Worker slug; it does not resolve or
  proxy a Cloud Run origin. |
| Authorized, workspace-addressed preview proxy | **NEW** | Existing server-sandbox
  preview returns an access-token-bearing provider URL to an authenticated project reader, and the
  UI loads it directly. There is no Cloudflare hostname proxy that re-authorizes every preview
  request, resolves a workspace destination, wakes an inactive Sprite, and handles WebSockets. |
| Checkpoint API operations and network policy configuration | **EXTEND** | The Sprites 2 adapter
  supports core Sprite lifecycle/commands/output/file sync/service URL operations but does not
  expose checkpoint create/restore or network policy operations through `SandboxProvider`. |
| Next.js and Nuxt SSR template support | **NEW** | No Next.js or Nuxt scaffold/framework support was
  found in `scaffolds/`, the stack constraint, or coding-agent scaffolding code. |
| Production database lifecycle workflow | **NEW** | The current app backend is Relay or Shipyard
  managed. It does not model one Sumopod production database per published application, restricted
  application credentials, or a separately addressable direct migration connection. |
| Automated Sumopod provisioning | **DEFER** | Defer until Sumopod confirms supported database-management API operations; use the documented operator-provisioned workflow meanwhile. |
| Durable build artifact digest and Cloud Run revision reference | **EXTEND** | Publish rows already
  store version, files version, artifact/source references, and status. They do not persist an OCI
  digest or Cloud Run revision. |
| Domain route target typing | **EXTEND** | Domain tables track ownership and current route lifecycle,
  but the existing Cloudflare route mapping is Worker-slug based rather than a Cloud Run origin or
  workspace target. |

## Requirement classification summary

| Mission requirement | Classification | Integration boundary |
| --- | --- | --- |
| Preserve Rust-owned state/orchestration, existing API/frontend, and agent runtime | **EXISTING** | `nomi-server`, `nomi-worker`, `nomi-agent-core`, and existing frontend API calls |
| Create application | **EXISTING** | Existing project/session creation and scaffold seeding |
| Create/start/stop/execute/checkpoint/restore workspace | **EXTEND** | Existing sandbox routes, reconciler, provider trait, worker, and Koda code interactor |
| Fly Sprites 2 API adapter | **EXTEND** | `nomi-sandbox::FlySpritesProvider`; keep provider-only HTTP concerns there |
| Sumopod managed PostgreSQL | **NEW** | New isolated provider/database boundary; shared development URLs are configurable through existing Admin settings, with manual provisioning until supported APIs are confirmed |
| Existing SvelteKit scaffold | **EXTEND** | Complete the current scaffold's SSR runtime contract without changing its version |
| Next.js and Nuxt SSR templates | **NEW** | Add missing templates only after canonical pins are identified |
| Cloudflare preview proxy and authorization | **NEW** | Add workspace preview routing and per-request authorization |
| Cloudflare router origin resolution | **EXTEND** | Add typed Cloud Run destinations while preserving existing Worker dispatch |
| Project source version/blob snapshot | **EXISTING** | Reuse `project_versions`, `project_version_files`, and content-addressed blobs |
| Build snapshot pinning | **EXTEND** | Pin each production build to an immutable project version in its publish record |
| OCI build, Artifact Registry push, digest | **NEW** | Add production build output to existing build job/routing path |
| Cloud Run service/revision/traffic/rollback/delete | **NEW** | Add a provider adapter and deployment interactor under existing publish lifecycle |
| Custom domain/DNS/TLS lifecycle | **EXTEND** | Extend current project-domain checks and Cloudflare routing; no second domain system |
| Application lifecycle state and publish approval | **EXTEND** | Extend existing projects, publish requests, publish rows, provider events, and project MQTT notifications |
| Application database resource references | **NEW** | Add only the project/environment resource relation needed for Sumopod and secret references |
| App Builder administration | **EXTEND** | Add fixed-architecture App Builder settings to existing Admin → Configuration; reuse encrypted settings, masked secrets, admin authorization, Cloudflare/Sprites credentials, and Admin → Scaffolds |
| New-provider usage, quotas, cleanup, monitoring, and recovery runbooks | **DEFER** | Milestone 6; reuse workspace usage/reaper and existing worker patterns |

## Provider integration design

### Fly.io Sprites 2

Keep Fly.io Sprites separate from `nomi-fly`, which is the existing Fly Machines production
deployment adapter. Keep provider HTTP/API versioning, rate-limit parsing, response mapping,
retryable errors, redaction, and network calls inside `nomi-sandbox::fly_sprites`; keep desired
state, leases, idempotency, retries, authorization, and lifecycle events in the existing server
and worker layers.

The existing `SandboxProvider` is the right boundary. Extend it narrowly with checkpoint creation
and restore, and a network-policy operation. Configure a durable disk explicitly when creating a
workspace; the Sprites 2 API rejects checkpoint operations for ephemeral-disk Sprites. Preserve the
existing one-active-workspace-per-project invariant and use a deterministic project/workspace key
for retry-safe creation. Respect provider `Retry-After` and plan limits; do not retry non-retryable
validation/authentication errors. Apply a restrictive egress allowlist suitable for package
installation and the project's configured services, with private/metadata destinations denied.
Provider tokens remain server-only; use scoped or least-privilege tokens if supported by the
account.

Official API references reviewed: [Sprites 2 overview](https://docs.fly.io/sprites/sprites-2/overview),
[Create a checkpoint](https://docs.fly.io/sprites/api/2026-12-01/checkpoints/create-a-checkpoint),
[Restore a checkpoint](https://docs.fly.io/sprites/api/2026-12-01/checkpoints/restore-a-checkpoint),
and [Egress policies](https://docs.fly.io/sprites/sprites-2/egress-policies).

### Sumopod Managed PostgreSQL

Do not invent database-management endpoints. The [documentation index](https://docs.sumopod.com/llms.txt)
lists API references for the AI and Managed Payment products, not databases. The public [shared
database provisioning guide](https://docs.sumopod.com/guides/database/shared/create-shared-database)
and [dedicated database guide](https://docs.sumopod.com/guides/database/dedicated/create-dedicated-database)
describe dashboard creation. The [connection guide](https://docs.sumopod.com/guides/database/shared/connect-shared-database)
documents Transaction Pooler, Session Pooler, and Direct Connection; [database settings](https://docs.sumopod.com/guides/database/configure-database-settings)
document password rotation. No public database create, delete, credential-management, or
provisioning API is documented. This is a documentation audit finding, not proof that a
private/partner API does not exist; verify with Sumopod before implementing automated provisioning.

Initial supported workflow:

1. An operator provisions the shared development PostgreSQL instance in the Sumopod dashboard.
   Configure its Transaction Pooler URL and Direct URL in Admin → Configuration → Sumopod, or use
   the `SUMOPOD_DEV_TRANSACTION_POOLER_URL` and `SUMOPOD_DEV_DIRECT_URL` environment fallbacks.
   Both values use the existing encrypted settings and masked secret view.
2. An operator provisions a production database for each application using Sumopod's supported
   workflow, creates or rotates dedicated restricted credentials, and registers opaque resource
   and secret references in Nomi. Do not persist raw passwords in project rows.
3. Use transaction-pooler URLs for SSR and direct URLs for migrations/admin operations. Keep
   direct administrative credentials out of Sprites and runtime environment.
4. Use a per-application database/schema and least-privilege role for shared development. The
   connection exposed to a development app must be limited to that application's data; a shared
   cluster connection must never imply shared workspace authorization.
5. Track each app's development and production migration history independently in its database.

When Sumopod confirms a supported management API and its semantics, implement only those verified
operations behind the provider boundary. If it does not, keep the operator workflow and allow
workspace, build, Cloud Run, and routing work to continue. The current Admin fields are only the
shared development connection contract; they do not provision databases or make the master
connection available to a workspace.

### Framework templates and production build

Current `scaffolds/sveltekit-frontend` and `scaffolds/sveltekit-relay` are SvelteKit-only. The
current scaffold package manifests declare semver ranges and no scaffold-specific lockfile is
embedded; there are no Next.js or Nuxt templates. Before implementation, identify the repository's
canonical pinned version for each requested framework. Preserve it exactly; no dependency upgrade
is part of this work.

Extend the existing scaffold manifest/seeder contract to identify framework and pinned version.
Each supported SSR template must carry the required development/build/start scripts, safe
database environment variable names, migration command, health endpoint, runtime config, and
container recipe. Do not copy database values into template files, source snapshots, build logs, or
images.

Build from a materialized immutable project-version snapshot, never from a live Sprite. Reuse
existing project-file validation and build checks, then add the missing OCI creation and Artifact
Registry push. Persist the immutable image digest, not a mutable tag, before deploy. The current
build runners are not an OCI service; the specific isolated image-build execution environment must
be selected before milestone 4 and must not execute project scripts with platform credentials.

### Cloud Run and Cloudflare

Add Cloud Run as a provider-specific adapter behind the current deployment routing; keep
authorization, `project_publishes`, publish approval, source version, and lifecycle state in the
existing application layer. One service per application is sufficient initially. Revisions must
reference an immutable image digest, use Google Secret Manager references for runtime secrets, and
support configuration, readiness status, traffic promotion, rollback to a known-good revision, and
deletion.

Extend Cloudflare routing to distinguish existing Worker destinations from Cloud Run origin
destinations while preserving existing Workers dispatch. For production, route verified domains to
the application's Cloud Run service through Cloudflare. For preview, each
workspace has its own host and a signed grant: every request and WebSocket is authorized against
current project membership before the backend relays it to the private Sprite service URL, and a
stopped workspace is woken. Do not publish raw Sprite management URLs or credentials. Domain ownership and
verification remain in `project_domains`; do not add a competing domain database or load balancer.

## Admin configurability

**Classification: EXTEND.** Make system-level App Builder configuration available in the existing
Admin → Configuration surface backed by `nomi-settings` and its existing `configuration:manage`
permission. Reuse the generic admin configuration API/UI, encrypted settings storage, secret
redaction, and audit logging; do not add a separate administration service or expose provider
secrets to project users or agents.

Keep the architecture fixed rather than making infrastructure provider selection arbitrary:

| Admin-configurable item | Admin surface | Guardrail |
| --- | --- | --- |
| App Builder enablement, staged rollout, workspace limits, idle stop, operation timeouts, and cleanup policy | New App Builder settings in existing Admin → Configuration | Safe defaults and explicit off/kill switch; enforce quotas in the existing lifecycle owner |
| Fly Sprites 2 API base/token/image and resource defaults | Reuse the existing encrypted Fly Sprites settings where they are shared; add only missing App Builder-specific fields | Fly Sprites is the only App Builder development workspace provider; no Nirvana option |
| Shared development Sumopod connection and per-app resource/secret references | Shared development URLs now use the existing encrypted Admin settings; add an admin-only per-app resource registration workflow in a later milestone | Store secret values encrypted or as secret-manager references; use manual provisioning until Sumopod API support is verified |
| Google Cloud project/location, Artifact Registry repository, Cloud Run service identity, CPU/memory/scaling defaults, and Secret Manager configuration | New Cloud Run/App Builder settings in existing Admin → Configuration | Cloud Run is the required App Builder production runtime; deploy immutable image digests only |
| Cloudflare preview base domain and route/zone configuration | Reuse existing Cloudflare credentials and domain settings; add only missing route fields | Cloudflare is the required public entry point; do not configure a second load balancer |
| Approved active framework templates | Existing Admin → Scaffolds | Admins may activate or publish reviewed templates; framework versions are pinned and must not be arbitrary runtime values |
| Per-application custom domains | Existing project domain workflow for project admins | Domain ownership, DNS verification, and TLS remain scoped to the application, not global provider configuration |

The current generic Admin → Configuration endpoint supports section discovery, permission-checked
updates, encrypted secret storage, and masked secret views. The shared development Sumopod
connection fields now use that path. Remaining App Builder settings and provider connectivity
checks should extend it rather than add another settings service. A Sumopod check should verify a
registered PostgreSQL connection; it must not call undocumented provisioning endpoints. For
Google Cloud and Cloudflare, checks should verify the configured APIs/permissions without deploying
or mutating an application.

Keep legacy settings that mention Nirvana for existing non-App-Builder workflows. Do not route
App Builder workspaces or production builds through Nirvana, add Nirvana to the new App Builder
settings, or remove/change the existing legacy provider behavior as part of this work.

## Command/event integration

Map the requested operations to existing records, handlers, and notifications:

| Requested capability | Existing owner or extension |
| --- | --- |
| Create application | Existing project creation/session flow and scaffold seeding |
| Create/start/stop workspace | Existing project sandbox routes and desired-state reconciler |
| Execute workspace command | Existing `run_command` coding-agent tool and `project_runs` worker queue |
| Create/restore checkpoint | New coding-agent tool(s) registered through the existing Koda/tool catalogue; provider action via existing sandbox abstraction |
| Request build/deploy/publish/rollback | Existing Koda publish tool, publish routes, `publish_requests`, `project_publishes`, and deployment interactor |
| Provision database / run migration | New narrow app-database service called by existing publish/build work; not a new control plane |
| Destroy application | Existing project deletion/resource cleanup paths, extended to clean up Sumopod/Cloud Run/Cloudflare resources |

Use current project stream notifications with lifecycle names adapted to Nomi's established event
style. Persist operation status first and publish success only after provider confirmation. At
minimum, the desired lifecycle notifications are:

- workspace created/ready/started/stopped/failed;
- build started/completed/failed;
- database provisioned and migration completed;
- deployment started/healthy/published/failed/rolled back.

`SandboxChanged` and `DeployChanged` are currently notification envelopes, not durable event
records. Preserve that distinction. Persist the lifecycle in its domain row (`project_sandboxes`,
`project_publishes`, and the proposed app-database resource row); use the event notification only to
refresh clients. Add a transactional outbox only if implementation demonstrates a need for
replayable delivery; do not add a generalized event bus for this integration.

Idempotency belongs to the existing state owner: workspace reconciliation uses the project key and
provider idempotency key; each publish/build has a stable request ID and frozen source version;
database setup and migration operations have a unique project/environment/operation reference;
Cloud Run service upserts target a stable per-project service name and an immutable image digest.
All external calls must be safe to repeat after worker restart.

## Minimum additive data changes

Reuse current records and avoid a new `applications` table:

1. **Framework:** Keep `projects.stack` as the framework key; extend its allowed values only as
   required and add a pinned `framework_version` field. Existing stack values and projects retain
   their current defaults.
2. **Workspace/checkpoints:** Keep `project_sandboxes` as desired/current state and
   `sandbox_instances` as history. Add checkpoint references to a small project-scoped
   checkpoint relation only if the provider's checkpoint identifiers/history cannot safely be
   represented by the existing workspace snapshot/version fields. Never store one checkpoint in
   a field if the product needs multiple independently restorable checkpoints.
3. **Application database resource:** Add one additive project/environment resource record for
   provider resource ID, provision state, and opaque connection/secret references. Unique key:
   `(project_id, environment)`. Link through `projects.org_id`; do not duplicate organization or
   user ownership. Do not store connection secrets in plaintext. Keep per-app migration tracking
   inside the app's Sumopod database.
4. **Build/deployment:** Extend `project_publishes` with image digest and Cloud Run revision/service
   references. It already captures project, source version/files version, status, provider,
   artifact/source key, and rollback relation. Extend the provider/build-runner constraints
   additively. Use a stable publish request ID for retries.
5. **Cloud Run service reference:** Store the stable service name on the existing project or in the
   new environment resource relation if environment-specific; do not add a separate deployment
   aggregate.
6. **Domains and routing:** Extend existing route data/configuration to record a typed destination
   (Worker slug, Cloud Run service/origin, or preview workspace). Keep hostname verification,
   token, and TLS state in `project_domains`.
7. **Infrastructure operation state:** Prefer the above domain records and existing desired-state,
   lease, retry, and publish status columns. Add a general operation table only if the actual
   multi-step retry/recovery needs cannot be modeled safely in those records.

All schema work must be additive migrations. No destructive changes, Cloud SQL resources, or
unrelated project behavior changes are proposed.

## Security boundaries

- **Trust and ownership:** Nomi's Rust application layer owns business logic, authorization, state,
  idempotency, and provider selection. Provider crates only implement verified API/connection
  operations and map provider responses/errors.
- **Project isolation:** Authorize through existing project/organization roles before every
  workspace, database, build, deploy, domain, or destroy operation. Tie resources to the existing
  `project_id` and `org_id`. A model/tool input is not an authorization grant.
- **Workspace isolation:** A Sprite is untrusted project-owned compute. Give it only project source,
  explicitly scoped development database credentials, and required public egress. Never provide
  platform credentials or production credentials. Constrain network egress at the Sprite provider.
- **Database isolation:** Development connections must be per-app restricted credentials/schema or
  database. Production connections must be dedicated per application. SSR gets a transaction-pooler
  endpoint; migrations/admin use direct connections. Credentials are server-injected or referenced,
  never included in frontend payloads, agent context, source snapshots, or images.
- **Build isolation:** Treat source and dependency install scripts as untrusted. Build from a frozen
  snapshot in an isolated builder without provider master credentials. Redact secret-bearing
  environment and command output from audit/log records.
- **Preview:** Authorize every request by current project/workspace access, including WebSocket
  upgrades. Do not rely on a long-lived bearer URL as the only access check. Hide Sprite origin
  management URLs and credentials from public DNS and browser responses where possible.
- **Production secrets:** Reuse the existing secret management boundary where appropriate and use
  Google Secret Manager references for Cloud Run runtime config. Store only opaque references and
  audit metadata in project records.
- **Auditing:** Record actor, project, operation, resource reference, outcome, and provider request
  correlation ID. Never log tokens, passwords, secret values, full secret-bearing connection
  strings, or preview access tokens.

## Implementation phases

This order follows the requested milestones while keeping each independently testable.

| Milestone | Change | Reuse | Exit criteria |
| --- | --- | --- | --- |
| 0 — Architecture audit | This report only. | Existing architecture and provider audit | Completed; no implementation code in this milestone |
| 1 — Provider foundations | Extend Sprites 2 operations; add the operator-managed Sumopod development connection contract and Admin-managed encrypted settings. Keep Sumopod provisioning operator-driven unless supported API operations are verified. | `SandboxProvider`, existing encrypted configuration and admin permission path, existing reqwest/Wiremock tests | Adapter and Admin configuration permission/redaction/validation tests, persistent disk/checkpoint tests, and a confirmed connection test against a provisioned non-production database |
| 2 — Workspace lifecycle | Integrate create/start/stop/command/checkpoint/restore with project state, current worker, and Koda tools; expose rollout and workspace policy through Admin Configuration. | `project_sandboxes`, `sandbox_worker`, `AgentCodeInteractor`, `project_runs` | Lifecycle, authorization, provider-confirmed events, retry/idempotency, and cross-org isolation tests |
| 3 — Preview | Add Cloudflare workspace route resolution, per-request authorization, proxy/WebSocket handling, Sprite wake, and bounded error behavior; make preview host settings configurable by admins. | Existing `infra/cf-app-router`, project membership authorization, sandbox wake and URL resolution | Authorized/unauthorized, WebSocket, wake/error, and host-routing tests |
| 4 — Production build | Complete (a push to the real registry is owner-run) |
| 5 — Production deploy | Support Sumopod production DB registration/provisioning workflow, direct migrations, Cloud Run immutable revision deploy/health/traffic/rollback, and Cloudflare production route; expose provider defaults and credentials through Admin Configuration. | Existing publish/deploy route, domain lifecycle, settings/secrets, provider event patterns | Migration/database isolation, admin secret redaction, Cloud Run status/traffic/rollback, domain lifecycle, and end-to-end app lifecycle tests |
| 6 — Operations | Make quotas/usage, stale-resource cleanup, monitoring, audit, and recovery policies operable through existing admin surfaces; document operator runbooks. | Sandbox usage/reaper, worker scheduling, project notifications, current ops docs | Rehearsed recoveries, cleanup idempotency, alerts, and documented rollback procedures |

## Testing strategy

Use the existing Rust `cargo test`/SQLx test pattern, `wiremock` provider tests, frontend unit
framework where a UI/proxy behavior is changed, and the existing workflow/build checks. Tests
should be introduced before implementation following the repository's strict Red → Green → Refactor
rule.

| Test area | Recommended coverage |
| --- | --- |
| Provider adapters | Request/response mapping, auth redaction, timeouts, rate limit/retry-after, transient vs permanent errors, idempotent create/delete, checkpoint restore, network policy, and no success event on provider failure |
| Sumopod | Connection profile validation, transaction-pooler vs direct routing, secret-reference handling, connection failure mapping, and migration tracking. Use a provisioned test instance only with an approved disposable account/database |
| Workspace lifecycle | One Sprite per active project, desired-state reconciliation, confirmed state transitions, retries/lease expiry, checkpoints, restore, deletion outbox, and worker restart idempotency |
| Authorization/isolation | Cross-org project/workspace/database access denied; owner/member/admin capabilities; tool calls use caller/project access; no provider secrets returned |
| Admin configuration | Only authorized admins can update settings; secret values are masked on reads and absent from logs; invalid limits/URLs are rejected; fixed App Builder provider choices cannot be changed to Nirvana |
| Preview | Host mapping, current membership authorization on each HTTP/WebSocket request, unknown host, unavailable destination, inactive wake, wake timeout, and no provider management URL leakage |
| Templates/build | Each pinned SvelteKit/Next.js/Nuxt template installs using its checked-in lock strategy, passes type/lint/test/build, serves SSR, responds to health checks, and runs migrations using a direct connection |
| OCI/Artifact Registry | Image contains runtime files only, excludes secrets/source credentials, is pushed and addressed by digest, and digest remains stable for a frozen source snapshot |
| Cloud Run | Create/update service, secret references, CPU/memory/scaling, immutable revision, readiness/health, traffic promotion, rollback, deletion, retry and provider error paths |
| End-to-end | Create app → workspace → agent edits/commands → checkpoint → frozen source build → database migration → Cloud Run healthy → route publish → rollback/destroy; assert production is independent of the Sprite |

## Existing architecture documentation and references

- [Sandbox runtime and security/runbook](../sandbox-runtime.md)
- [Cloudflare deployment and Worker integration](../cloudflare-deployment.md)
- [Agent-owned storage boundaries](../agents/storage.md)
- [Scaffold conventions](../../scaffolds/README.md)
- [Nomi app router](../../infra/cf-app-router/README.md)
- [Fly.io Sprites 2 overview](https://docs.fly.io/sprites/sprites-2/overview)
- [Sprites API — create a Sprite](https://docs.fly.io/sprites/api/2026-12-01/sprites/create-a-sprite)
- [Sprites API — create a checkpoint](https://docs.fly.io/sprites/api/2026-12-01/checkpoints/create-a-checkpoint)
- [Sprites API — restore a checkpoint](https://docs.fly.io/sprites/api/2026-12-01/checkpoints/restore-a-checkpoint-by-id)
- [Sprites API — replace network policy](https://docs.fly.io/sprites/api/2026-12-01/network-policy/replace-the-network-policy)
- [Sumopod shared database provisioning](https://docs.sumopod.com/guides/database/shared/create-shared-database)
- [Sumopod dedicated database provisioning](https://docs.sumopod.com/guides/database/dedicated/create-dedicated-database)
- [Sumopod connection methods](https://docs.sumopod.com/guides/database/shared/connect-shared-database)
- [Sumopod database settings](https://docs.sumopod.com/guides/database/configure-database-settings)
- [Sumopod API documentation index](https://docs.sumopod.com/llms.txt)
- [Cloud Run Admin API overview](https://docs.cloud.google.com/run/docs/reference/cloud-run-admin-api-overview)
- [Cloud Run container deployment](https://docs.cloud.google.com/run/docs/deploying)

## Milestone 0 result and open verification

Milestone 0 is complete. The architecture report is the only requested deliverable in this
milestone; no migrations, routes, crates, templates, provider calls, or UI changes were made.

Before Milestone 1 implementation:

1. Confirm with Sumopod whether a private or partner database-management API exists and obtain its
   supported operations, idempotency, credentials, and rate-limit semantics. Until then, use only
   documented connection modes and an operator-provisioned workflow.
2. Confirm canonical pinned versions for SvelteKit, Next.js, and Nuxt from the product owner or
   source-of-truth release manifest. This repository has a SvelteKit scaffold only and does not
   contain Next.js/Nuxt pins.
3. Select and validate the isolated OCI build execution environment. The current build runners do
   not produce OCI images.
4. Obtain non-production Fly Sprites, Sumopod, Google Cloud, Artifact Registry, Secret Manager,
   and Cloudflare credentials through the existing secure configuration path before live
   connectivity tests.
5. Confirm Sumopod's supported production backup and restore workflow per application. The public
   guides reviewed do not document a backup-management API; use an operator runbook until the
   supported workflow is verified.

## Proposed lifecycle event names

Use these names if they fit the existing project event conventions:

- `workspace.created`, `workspace.ready`, `workspace.started`, `workspace.stopped`,
  `workspace.failed`;
- `build.started`, `build.completed`, `build.failed`;
- `database.provisioned`, `migration.completed`;
- `deployment.started`, `deployment.healthy`, `deployment.published`, `deployment.failed`,
  `deployment.rolled_back`.

Publish a successful event only after the corresponding provider operation succeeds. Persist
operation status in the domain row before notifying project subscribers.

No repository test suite was run because this milestone makes no executable change. The Portal
task-tracking script is available, but `NOMI_PORTAL_URL` and `NOMI_PORTAL_TOKEN` were not present in
the environment; no Portal card was created.
