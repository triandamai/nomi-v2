ALTER TABLE releases DROP CONSTRAINT IF EXISTS releases_category_check;
ALTER TABLE releases ADD CONSTRAINT releases_category_check CHECK (category IN ('platform', 'desk', 'native', 'refs', 'gallery'));
