UPDATE design_memory_lessons
SET archived_at = now()
WHERE scope = 'global_craft'
  AND archived_at IS NULL
  AND NOT (evidence ? 'source')
  AND NOT (evidence ? 'rule');

ALTER TABLE design_memory_lessons
    DROP CONSTRAINT IF EXISTS design_memory_lessons_shared_origin_check;

ALTER TABLE design_memory_lessons
    ADD CONSTRAINT design_memory_lessons_shared_origin_check CHECK (
        scope <> 'global_craft'
        OR archived_at IS NOT NULL
        OR evidence ? 'source'
        OR evidence ? 'rule'
    );

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'visual_qa_fix', 'Generate cohesive local photography in _images/ for F&B menus, retail PDPs, roastery heroes, and clinic portraits; never substitute vector clipart or radial-gradient dots in photo slots, and skip redundant category pills over photos.', '{"source":"gen-003"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'devtools', 'design', 'visual_qa_fix', 'Keep dark observability charts strictly monochrome on neutral obsidian grounds with explicit Y-axis ticks, cleanly separated empty/error states, and zero Sample telemetry or Contoh data leaks.', '{"source":"gen-003"}'::jsonb)
ON CONFLICT DO NOTHING;

INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary, evidence)
VALUES ('global_craft', NULL, 'general', 'design', 'visual_qa_fix', 'Separate scannable clinic catalogs and booking lists with flat bottom hairline dividers instead of nested card-in-card borders, and keep active chip and primary CTA tokens unified across desktop and mobile.', '{"source":"gen-003"}'::jsonb)
ON CONFLICT DO NOTHING;
