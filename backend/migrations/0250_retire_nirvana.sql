-- Nirvana is no longer a sandbox provider or build runner: drop its saved settings, and let a
-- section that chose it fall back to the default.
DELETE FROM app_config WHERE section IN ('sandbox', 'build_runner') AND field LIKE 'nirvana%';
DELETE FROM app_config WHERE section = 'sandbox' AND field = 'provider' AND value = 'nirvana';
DELETE FROM app_config WHERE section = 'build_runner' AND field = 'primary' AND value = 'nirvana';
