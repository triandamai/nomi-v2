-- Embedding can run on a provider connected under Models → Providers instead of a key typed again.
-- The key is also copied in when saved, and again when the provider is removed, so embedding
-- keeps working without it.
ALTER TABLE provider_settings
    ADD COLUMN connection_id UUID REFERENCES llm_provider_connections(id) ON DELETE SET NULL;
