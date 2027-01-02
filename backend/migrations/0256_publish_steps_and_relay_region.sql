ALTER TABLE project_publishes ADD COLUMN step TEXT;
COMMENT ON COLUMN project_publishes.step IS 'The step a running publish is at; afterwards, the last one it reached.';

ALTER TABLE shared_production_relay ADD COLUMN region TEXT;
COMMENT ON COLUMN shared_production_relay.region IS 'The Google region it was put in; empty for one set up before this was kept.';
