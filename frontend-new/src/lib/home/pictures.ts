const files = import.meta.glob<string>('./pictures/*.jpg', { eager: true, query: '?url', import: 'default' });

export const examplePicture = (key: string): string | undefined => files[`./pictures/${key}.jpg`];
