CREATE TABLE provider_refusals (
    provider TEXT NOT NULL,
    minute TIMESTAMPTZ NOT NULL,
    refused INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (provider, minute)
);
