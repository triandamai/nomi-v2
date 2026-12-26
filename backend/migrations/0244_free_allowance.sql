UPDATE plans
SET monthly_tokens = 3000000, features = array_replace(features, '1,000,000 tokens a month', '3,000,000 tokens a month')
WHERE slug = 'free' AND monthly_tokens = 1000000;

UPDATE plans
SET description = 'More room for people who lean on Nomi every day.'
WHERE slug = 'pro' AND description = 'Ten times the room for people who lean on Nomi every day.';
