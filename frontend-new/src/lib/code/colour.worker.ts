import { paint, type Ask, type Painted } from './paint';

const scope = self as unknown as { onmessage: (event: MessageEvent<Ask & { id: number }>) => void; postMessage: (answer: { id: number; painted: Painted }) => void };

scope.onmessage = async ({ data: { id, ...ask } }) => scope.postMessage({ id, painted: await paint(ask).catch(() => null) });
