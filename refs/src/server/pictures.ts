import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { mkdir, stat, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { Readable } from 'node:stream';
import { AwsClient } from 'aws4fetch';

export type PictureSize = 'small' | 'large';
export type PictureStore = {
	save: (key: string, bytes: Uint8Array<ArrayBuffer>) => Promise<void>;
	read: (key: string) => Promise<ReadableStream<Uint8Array> | null>;
};

export const hashOf = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex').slice(0, 24);

export const isRefId = (id: string) => /^[a-zA-Z0-9-]+$/.test(id);

export function pictureKey(id: string, size: PictureSize): string {
	if (!isRefId(id)) throw new Error(`"${id}" is not a reference id.`);
	return `${id}/${size}.webp`;
}

function folderStore(folder: string): PictureStore {
	return {
		save: async (key, bytes) => {
			const path = join(folder, key);
			await mkdir(dirname(path), { recursive: true });
			await writeFile(path, bytes);
		},
		read: async (key) => {
			const path = join(folder, key);
			const found = await stat(path).catch(() => null);
			return found?.isFile() ? (Readable.toWeb(createReadStream(path)) as ReadableStream<Uint8Array>) : null;
		},
	};
}

type Bucket = { endpoint: string; bucket: string; region: string; accessKeyId: string; secretAccessKey: string };

const BUCKET_FOLDER = 'nomi-internal/refs';

function bucketStore({ endpoint, bucket, region, accessKeyId, secretAccessKey }: Bucket): PictureStore {
	const client = new AwsClient({ accessKeyId, secretAccessKey, region, service: 's3', retries: 3 });
	const addressOf = (key: string) => `${endpoint.replace(/\/$/, '')}/${bucket}/${BUCKET_FOLDER}/${key}`;
	return {
		save: async (key, bytes) => {
			const response = await client.fetch(addressOf(key), { method: 'PUT', body: bytes, headers: { 'content-type': 'image/webp' } });
			if (!response.ok) throw new Error(`Saving ${key} failed with status ${response.status}.`);
		},
		read: async (key) => {
			const response = await client.fetch(addressOf(key));
			if (response.status === 404) return null;
			if (!response.ok) throw new Error(`Reading ${key} failed with status ${response.status}.`);
			return response.body;
		},
	};
}

export function pictureStore(env: Record<string, string | undefined>): PictureStore {
	if (env.REFS_PICTURES_DIR) return folderStore(env.REFS_PICTURES_DIR);
	const { S3_ENDPOINT: endpoint, S3_BUCKET: bucket, S3_ACCESS_KEY_ID: accessKeyId, S3_SECRET_ACCESS_KEY: secretAccessKey } = env;
	if (endpoint && bucket && accessKeyId && secretAccessKey) {
		return bucketStore({ endpoint, bucket, region: env.S3_REGION || 'auto', accessKeyId, secretAccessKey });
	}
	throw new Error('Set REFS_PICTURES_DIR, or S3_ENDPOINT, S3_BUCKET, S3_ACCESS_KEY_ID and S3_SECRET_ACCESS_KEY.');
}
