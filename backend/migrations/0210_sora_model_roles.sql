ALTER TABLE admin_llm_models ADD COLUMN is_design_model BOOLEAN NOT NULL DEFAULT false;
CREATE UNIQUE INDEX admin_llm_models_one_design_model ON admin_llm_models (is_design_model) WHERE is_design_model;

ALTER TABLE admin_llm_models ADD COLUMN is_design_pictures_model BOOLEAN NOT NULL DEFAULT false;
CREATE UNIQUE INDEX admin_llm_models_one_design_pictures_model ON admin_llm_models (is_design_pictures_model) WHERE is_design_pictures_model;
