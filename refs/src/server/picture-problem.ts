export const MOST_BYTES = 16 * 1024 * 1024;
export const TOO_BIG = 'A picture can be at most 16 MB.';

export class PictureProblem extends Error {}
export class KnownPicture extends PictureProblem {}
