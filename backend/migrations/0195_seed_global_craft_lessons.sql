CREATE UNIQUE INDEX IF NOT EXISTS design_memory_lessons_global_craft_dedup_idx
    ON design_memory_lessons (vertical, modality, lesson_kind, lower(summary))
    WHERE scope = 'global_craft' AND user_id IS NULL AND archived_at IS NULL;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'visual_qa_fix', 'Use fit_content heights on metric cards with wrapped subtitles and center pill labels via horizontal flex with textAlign center.', '{"source":"gen-001"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'self_fix', 'Wrap dark reusable component previews inside a matching dark surface frame in light design-system strips so contrast checks pass on first render.', '{"source":"gen-001"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'self_fix', 'Keep mobile 390px primary titles at least 28px and avoid nesting stroked controls inside stroked cards by using tonal inner fills.', '{"source":"gen-001"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'visual_qa_fix', 'Maintain WCAG AA text contrast of at least 4.5:1 for body and muted copy and 3:1 for large display headings and UI icons against their immediate surface fill.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'self_fix', 'Pair one bold display scale with a calm body rhythm at 14px to 16px, line height 1.45 to 1.6, and tight negative tracking on hero headlines for clear hierarchy.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'fintech', 'design', 'self_fix', 'Apply tabular-nums on KPI totals, prices, timestamps, and table figures so adjacent columns stay vertically aligned across dynamic updates.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'visual_qa_fix', 'Size mobile interactive controls to at least 44px tall and adapt narrow card footers below 440px to full-width single buttons or equal-width paired actions.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'saas', 'design', 'visual_qa_fix', 'Replace generic placeholder names, lorem ipsum, and fake telemetry with realistic domain copy sized to real label lengths so wrapping holds under live data.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'self_fix', 'Limit primary brand color to one restrained accent reserved for key actions and active states, keeping backgrounds, borders, and cards on quiet neutral tones.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'devtools', 'design', 'self_fix', 'Separate dense data panels and table rows with crisp 1px low-opacity borders instead of heavy drop shadows or stacked outlines to preserve surface clarity.', '{"source":"craft_baseline"}'::jsonb)
ON CONFLICT DO NOTHING;
