export const ROLES = ['business_owner', 'founder', 'ceo', 'builder', 'engineer', 'designer', 'marketer', 'freelancer', 'student', 'other'] as const;
export const BUSINESS_TYPES = ['food_beverage', 'retail', 'services', 'creative', 'technology', 'education', 'health_beauty', 'other'] as const;
export const HEARD_FROM = ['instagram', 'tiktok', 'youtube', 'google', 'ai_assistant', 'friend', 'community', 'x', 'facebook', 'other'] as const;

export type Role = (typeof ROLES)[number];
export type BusinessType = (typeof BUSINESS_TYPES)[number];
export type HeardFrom = (typeof HEARD_FROM)[number];

export type OnboardingAnswers = {
	role: Role | null;
	businessType: BusinessType | null;
	heardFrom: HeardFrom | null;
};

const oneOf = <T extends string>(allowed: readonly T[], value: unknown): T | null => (allowed.includes(value as T) ? (value as T) : null);

export function knownAnswers(given: { role?: unknown; businessType?: unknown; heardFrom?: unknown }): OnboardingAnswers {
	return { role: oneOf(ROLES, given.role), businessType: oneOf(BUSINESS_TYPES, given.businessType), heardFrom: oneOf(HEARD_FROM, given.heardFrom) };
}
