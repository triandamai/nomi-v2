import { describe, expect, it } from 'vitest';
import { bytesOf } from './browserPush';

describe('the server key for browser notifications', () => {
	it('reads a key written for addresses, with or without the padding it lost', () => {
		expect([...bytesOf('-_8')]).toEqual([251, 255]);
		expect([...bytesOf('AQID')]).toEqual([1, 2, 3]);
		expect([...bytesOf('AQ')]).toEqual([1]);
	});
});
