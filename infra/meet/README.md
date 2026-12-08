# Calls in Portal chat: running Meet

Portal calls run on [La Suite Meet](https://github.com/suitenumerique/meet) (MIT), on the same server as the Portal. The Portal is Meet's only sign-in provider. Anyone with a Portal account can join a call from chat without a second login, and nobody else can sign in.

The files here are adapted from Meet's `docs/examples/meet`, minus its Keycloak stack (MIT License, Copyright (c) 2024-2025 DINUM/Etalab).

## What you need

- The server that runs the Portal, with Docker Compose v2.24 or later.
- Two DNS names on the **same domain as the Portal**. Example: Portal at `portal.nomi.build`, Meet at `meet.nomi.build`, LiveKit at `livekit.nomi.build`.
  - Same-site names keep the Portal sign-in working inside the call window.
- Open ports on the server:
  - `7881/tcp` and `7882/udp`: call audio and video.
  - `443/tcp`: your reverse proxy, already there for the Portal.

## 1. Portal settings

Generate a signing key and a client secret:

```bash
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out portal-oidc.pem
openssl rand -hex 32   # client secret, used twice below
```

Set these on the Portal. The PEM can be one line with `\n` in place of line breaks:

```dotenv
DESK_OIDC_CLIENT_ID=meet
DESK_OIDC_CLIENT_SECRET=<client secret>
DESK_OIDC_REDIRECT_URIS=https://meet.nomi.build/api/v1.0/callback/
DESK_OIDC_PRIVATE_KEY=<contents of portal-oidc.pem>
MEET_URL=https://meet.nomi.build
MEET_API_URL=http://127.0.0.1:8083
MEET_APP_CLIENT_ID=<from step 4>
MEET_APP_CLIENT_SECRET=<from step 4>
```

Notes:
- `MEET_API_URL` is optional. It lets the Portal create rooms without leaving the server.
- Settings → Integrations → **Calls in chat** shows which values are still missing.

## 2. Meet settings

```bash
cd infra/meet
cp .env.example .env
cp env.d/common.example env.d/common
cp env.d/postgresql.example env.d/postgresql
cp livekit-server.yaml.example livekit-server.yaml
```

- Fill every `<…>` in those files.
- `OIDC_RP_CLIENT_SECRET` must equal the Portal's `DESK_OIDC_CLIENT_SECRET`.
- `LIVEKIT_API_SECRET` must be the same in `env.d/common` and `livekit-server.yaml`.
- These files hold secrets and are git-ignored.

## 3. Start it

```bash
docker compose up -d
docker compose exec backend python manage.py migrate
docker compose exec backend python manage.py createsuperuser --email you@nomi.build --password '<strong password>'
```

Then point your reverse proxy at the two local ports. With Caddy:

```
meet.nomi.build {
	reverse_proxy 127.0.0.1:8083
}
livekit.nomi.build {
	reverse_proxy 127.0.0.1:7880
}
```

Two rules for the proxy:
- Don't add `X-Frame-Options` or a `frame-ancestors` policy on the Meet host. The Portal shows calls inside its own window.
- The LiveKit host carries WebSockets.

## 4. Let the Portal make rooms

1. Open `https://meet.nomi.build/admin/` with the superuser from step 3.
2. Go to **Core → Applications** and add one:
   - Name: `Nomi Portal`.
   - Scopes: `rooms:create` and `rooms:retrieve`.
   - Allowed email domain: `nomi.build`.
3. Copy the client ID and secret into the Portal as `MEET_APP_CLIENT_ID` and `MEET_APP_CLIENT_SECRET`, then restart the Portal.

The **Call** button now shows in every channel and DM.

## How a call works

1. Someone presses **Call**. The Portal asks Meet for a room owned by that person (access level *trusted*: signed-in Meet users only) and posts "Started a call" in the conversation.
2. The call opens in a window docked in the Portal. Meet signs the person in silently through the Portal, so they land straight in the room.
3. In a DM the other person hears a ring and gets a notification.
4. The Portal tracks who is in from each open call window: a check-in every 30 seconds, and a leave when the window closes.
5. Two minutes after the last person leaves, the call ends and the card in chat shows how long it ran and who joined.

## Upgrading

- Set `MEET_VERSION` / `LIVEKIT_VERSION` in `.env`.
- Read Meet's `UPGRADE.md` for every version in between.
- Back up first: `docker compose exec -T postgresql pg_dump -U meet meet > meet_backup.sql`.
- Then run `docker compose pull && docker compose up -d && docker compose exec backend python manage.py migrate`.
