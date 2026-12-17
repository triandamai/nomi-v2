CREATE TABLE product_events (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    org_id      UUID REFERENCES organizations(id) ON DELETE SET NULL,
    session_id  UUID,
    surface     TEXT NOT NULL CHECK (surface IN ('home', 'chat')),
    event_name  TEXT NOT NULL,
    viewport    TEXT NOT NULL CHECK (viewport IN ('desktop', 'tablet', 'mobile')),
    props       JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX product_events_created_at_idx ON product_events (created_at DESC);
CREATE INDEX product_events_surface_event_idx ON product_events (surface, event_name, created_at DESC);
CREATE INDEX product_events_user_created_idx ON product_events (user_id, created_at DESC);
CREATE INDEX product_events_viewport_created_idx ON product_events (viewport, created_at DESC);
