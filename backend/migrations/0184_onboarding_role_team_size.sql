ALTER TABLE user_onboarding
    ADD COLUMN role TEXT CHECK (role IN ('business_owner', 'founder', 'ceo', 'builder', 'engineer', 'designer', 'marketer', 'freelancer', 'student', 'other')),
    ADD COLUMN business_type TEXT CHECK (business_type IN ('food_beverage', 'retail', 'services', 'creative', 'technology', 'education', 'health_beauty', 'other')),
    ADD COLUMN team_size TEXT CHECK (team_size IN ('1_5', '6_10', '11_50', '51_200', '201_plus'));
