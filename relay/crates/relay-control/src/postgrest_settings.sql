-- PostgREST's settings where Relay's login is no superuser and can't put them on PostgREST's
-- role. PostgREST is started with PGRST_DB_PRE_CONFIG=nomi_postgrest.pre_config and reads them
-- from here. Only its own role may: the JWT secret is among them. Safe to run again.
CREATE SCHEMA IF NOT EXISTS nomi_postgrest;
REVOKE ALL ON SCHEMA nomi_postgrest FROM PUBLIC;

CREATE TABLE IF NOT EXISTS nomi_postgrest.settings (
    name  TEXT PRIMARY KEY CHECK (name LIKE 'pgrst.%'),
    value TEXT NOT NULL
);

CREATE OR REPLACE FUNCTION nomi_postgrest.pre_config() RETURNS void LANGUAGE sql AS $$
    SELECT set_config(name, value, true) FROM nomi_postgrest.settings
$$;
REVOKE ALL ON FUNCTION nomi_postgrest.pre_config() FROM PUBLIC;
