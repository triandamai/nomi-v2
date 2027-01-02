-- The model a plan runs each kind of work on. NULL is the one set for everyone (Admin → Models, and
-- Admin → Tools for making pictures), so plans that exist today behave as before.
ALTER TABLE plans
    ADD COLUMN chat_model_id            UUID REFERENCES admin_llm_models(id) ON DELETE SET NULL,
    ADD COLUMN files_model_id           UUID REFERENCES admin_llm_models(id) ON DELETE SET NULL,
    ADD COLUMN coding_model_id          UUID REFERENCES admin_llm_models(id) ON DELETE SET NULL,
    ADD COLUMN design_model_id          UUID REFERENCES admin_llm_models(id) ON DELETE SET NULL,
    ADD COLUMN design_pictures_model_id UUID REFERENCES admin_llm_models(id) ON DELETE SET NULL,
    ADD COLUMN make_pictures_model      TEXT;
