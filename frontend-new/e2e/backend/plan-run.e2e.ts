import { expect, test } from '../support/test';
import { api, createAccount, signInAs, type Account } from './support/accounts';
import { seedPlan, seedReply } from './support/seed';

type Messages = { messages: { id: string; sender: string; content: string }[] };
const messagesOf = async (account: Account, sessionId: string) => ((await (await api(account, `/api/sessions/${sessionId}/messages`)).json()) as Messages).messages;

async function chatWithPlan(title: string) {
	const account = await createAccount();
	const { session_id } = (await (await api(account, '/api/sessions', { method: 'POST' })).json()) as { session_id: string };
	await api(account, `/api/sessions/${session_id}/messages`, { method: 'POST', body: JSON.stringify({ text: 'Make me a pitch deck' }) });
	await expect.poll(async () => (await messagesOf(account, session_id)).some((message) => message.sender === 'assistant'), { timeout: 30_000 }).toBe(true);
	const { agentSessionId, planId } = await seedPlan(session_id, account.email, { title, versions: ['- [ ] Write the brief\n- [ ] Draft the slides'] });
	await seedReply(session_id, { content: 'Here’s the plan. Press Run plan under it, or tell me what to change.', agent: 'Rena', blocks: [{ kind: 'plan', plan_id: planId, agent_session_id: agentSessionId, title }] });
	return { account, sessionId: session_id };
}

test('a proposed plan asks under its steps, and Run plan starts it as the person’s go-ahead', async ({ page, context }) => {
	const { account, sessionId } = await chatWithPlan('Pitch deck');
	await signInAs(context, account);
	await page.goto(`/chat/${sessionId}`, { waitUntil: 'networkidle' });

	await expect(page.getByText('Draft the slides')).toBeVisible();
	await expect(page.getByText('Ready to run this plan?')).toBeVisible();
	await page.getByRole('button', { name: 'Run plan' }).click();
	await expect
		.poll(async () => (await messagesOf(account, sessionId)).some((message) => message.sender === 'user' && message.content.startsWith('Run the plan "Pitch deck" now')))
		.toBe(true);
	await expect(page.getByText('Ready to run this plan?')).toHaveCount(0);
});

test('Research only asks the crew to look into it without running anything', async ({ page, context }) => {
	const { account, sessionId } = await chatWithPlan('Bank deck');
	await signInAs(context, account);
	await page.goto(`/chat/${sessionId}`, { waitUntil: 'networkidle' });

	await page.getByRole('radio', { name: /Research only/ }).check();
	await page.getByRole('button', { name: 'Run plan' }).click();
	await expect
		.poll(async () => (await messagesOf(account, sessionId)).some((message) => message.sender === 'user' && message.content.startsWith('Only research the plan "Bank deck"')))
		.toBe(true);
});
