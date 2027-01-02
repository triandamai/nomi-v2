const PLACES: Record<string, string> = {
	'asia-southeast2': 'Jakarta',
	'asia-southeast1': 'Singapore',
	'asia-southeast3': 'Bangkok',
	'asia-east1': 'Taiwan',
	'asia-east2': 'Hong Kong',
	'asia-northeast1': 'Tokyo',
	'asia-northeast2': 'Osaka',
	'asia-northeast3': 'Seoul',
	'asia-south1': 'Mumbai',
	'asia-south2': 'Delhi',
	'australia-southeast1': 'Sydney',
	'australia-southeast2': 'Melbourne',
	'europe-west1': 'Belgium',
	'europe-west2': 'London',
	'europe-west3': 'Frankfurt',
	'europe-west4': 'Netherlands',
	'us-central1': 'Iowa',
	'us-east1': 'South Carolina',
	'us-east4': 'Virginia',
	'us-west1': 'Oregon',
};

/** Where one of Google's regions is; null for one not listed here. */
export const regionPlace = (code: string): string | null => PLACES[code] ?? null;
