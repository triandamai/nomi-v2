# Getting paid in Indonesia

QRIS through Midtrans, with the business's own Midtrans account: the money goes straight to them
and Nomi never touches it. It starts in test mode, and only the owner switches it on. This is for
a project on Relay; read the relay guide first, and the staff-roles guide for who may switch.

A customer who only orders by chat needs no payment code at all: see WhatsApp at the end.

## What the person does

They need two keys, added in the project's Secrets (Advanced > Secrets), never in the chat:

- `MIDTRANS_SANDBOX_KEY`: the server key from dashboard.sandbox.midtrans.com, Settings > Access
  Keys. For trying, no real money.
- `MIDTRANS_SERVER_KEY`: the server key from dashboard.midtrans.com, same page. QRIS has to be
  active on that account first (+ Payment Methods), which Midtrans reviews.

Build everything without waiting for the keys. Until there is one, the pay screen says payments
aren't set up yet and cash still works.

## The tables

`orders` is your own table, with an `id uuid`, a whole-rupiah `total integer`, a `status` and a
`paid_at`. The total is worked out in the database or a function from the product prices, never
taken from the browser.

```sql
-- nomi/migrations/0005_payments.sql
create table payment (
  id uuid primary key default gen_random_uuid(),
  order_id uuid not null references orders(id),
  amount integer not null check (amount > 0),
  live boolean not null,
  status text not null default 'waiting' check (status in ('waiting', 'paid', 'expired')),
  qr_url text,
  created_at timestamptz not null default now()
);
create unique index one_open_payment on payment (order_id) where status = 'waiting';
alter table payment enable row level security;
create policy "staff see payments" on payment for select using (staff_role() is not null);

create table payment_settings (
  one boolean primary key default true check (one),
  live boolean not null default false
);
alter table payment_settings enable row level security;
create policy "staff see the switch" on payment_settings for select using (staff_role() is not null);
create policy "the owner switches" on payment_settings for update
  using (staff_role() = 'owner') with check (staff_role() = 'owner');
insert into payment_settings default values;

create function payment_done(payment_id uuid, was_paid boolean) returns void
  language plpgsql security definer set search_path from current as $$
begin
  if nomi.role() <> 'service' then
    raise exception 'only the payment functions may do this';
  end if;
  update payment set status = case when was_paid then 'paid' else 'expired' end
    where id = payment_id and status <> 'paid';
  if found and was_paid then
    update orders set status = 'paid', paid_at = now()
      where id = (select order_id from payment where id = payment_id);
  end if;
end
$$;
```

Every try is its own row with its own id, because Midtrans takes an order id once. The index keeps
two taps on Pay from making two QR codes.

## The functions

```ts
// nomi/functions/_shared/midtrans.ts
import type { FunctionContext } from 'nomi-relay/functions';

type Payment = Record<string, any>;
type Status = 'waiting' | 'paid' | 'expired';

async function midtrans(ctx: FunctionContext, live: boolean, path: string, init: RequestInit = {}) {
  const key = live ? ctx.env.MIDTRANS_SERVER_KEY : ctx.env.MIDTRANS_SANDBOX_KEY;
  if (!key) throw new Error('payments_not_set_up');
  const answer = await fetch(`https://api${live ? '' : '.sandbox'}.midtrans.com${path}`, {
    ...init,
    headers: { ...init.headers, authorization: `Basic ${btoa(`${key}:`)}`, accept: 'application/json', 'content-type': 'application/json' }
  });
  return answer.json();
}

async function done(ctx: FunctionContext, payment: Payment, paid: boolean) {
  const { error } = await ctx.admin.rpc('payment_done', { payment_id: payment.id, was_paid: paid });
  if (error) throw error;
}

export async function makeQr(ctx: FunctionContext, payment: Payment): Promise<string> {
  try {
    const made = await midtrans(ctx, payment.live, '/v2/charge', {
      method: 'POST',
      headers: { 'x-override-notification': `${ctx.env.NOMI_URL}/functions/payment-notice` },
      body: JSON.stringify({
        payment_type: 'qris',
        transaction_details: { order_id: payment.id, gross_amount: payment.amount },
        qris: { acquirer: 'gopay' },
        custom_expiry: { expiry_duration: 15, unit: 'minute' }
      })
    });
    const qr = made.actions?.find((action: { name: string }) => action.name.startsWith('generate-qr-code'))?.url;
    if (!qr) throw new Error(made.status_message ?? 'no_qr');
    return qr;
  } catch (reason) {
    await done(ctx, payment, false);
    throw reason;
  }
}

export async function askMidtrans(ctx: FunctionContext, payment: Payment): Promise<Status> {
  if (payment.status !== 'waiting') return payment.status;
  const now = await midtrans(ctx, payment.live, `/v2/${payment.id}/status`);
  const paid = now.transaction_status === 'settlement' && Number(now.gross_amount) === payment.amount;
  if (!paid && !['expire', 'cancel', 'deny', 'failure'].includes(now.transaction_status)) return 'waiting';
  await done(ctx, payment, paid);
  return paid ? 'paid' : 'expired';
}
```

```ts
// nomi/functions/pay.ts
import { defineFunction } from 'nomi-relay/functions';
import { askMidtrans, makeQr } from './_shared/midtrans.ts';

export default defineFunction(async (req, ctx) => {
  const { order } = await req.json();
  const { data: bill } = await ctx.admin.from('orders').select('id, total, status').eq('id', order).maybeSingle();
  if (!bill) return Response.json({ status: 'unknown' }, { status: 404 });
  if (bill.status === 'paid') return Response.json({ status: 'paid' });

  const { data: open } = await ctx.admin.from('payment').select('*').eq('order_id', bill.id).eq('status', 'waiting').maybeSingle();
  if (open) {
    const status = await askMidtrans(ctx, open);
    if (status !== 'expired') return Response.json({ status, payment: open.id, qr: open.qr_url, amount: open.amount, live: open.live });
  }

  const { data: settings } = await ctx.admin.from('payment_settings').select('live').single();
  const { data: payment, error } = await ctx.admin.from('payment').insert({ order_id: bill.id, amount: bill.total, live: settings?.live ?? false }).select().single();
  if (error) return Response.json({ status: 'busy' }, { status: 409 });
  try {
    const qr = await makeQr(ctx, payment);
    await ctx.admin.from('payment').update({ qr_url: qr }).eq('id', payment.id);
    return Response.json({ status: 'waiting', payment: payment.id, qr, amount: payment.amount, live: payment.live });
  } catch {
    return Response.json({ status: 'not_available' }, { status: 502 });
  }
});
```

```ts
// nomi/functions/payment-status.ts
import { defineFunction } from 'nomi-relay/functions';
import { askMidtrans } from './_shared/midtrans.ts';

export default defineFunction(async (req, ctx) => {
  const { payment } = await req.json();
  const { data } = await ctx.admin.from('payment').select('*').eq('id', payment).maybeSingle();
  return data ? Response.json({ status: await askMidtrans(ctx, data) }) : Response.json({ status: 'unknown' }, { status: 404 });
});
```

```ts
// nomi/functions/payment-notice.ts
import { defineFunction } from 'nomi-relay/functions';
import { askMidtrans } from './_shared/midtrans.ts';

export default defineFunction(async (req, ctx) => {
  const { order_id } = await req.json();
  const { data } = await ctx.admin.from('payment').select('*').eq('id', order_id).maybeSingle();
  if (data) await askMidtrans(ctx, data);
  return new Response('OK');
});
```

```ts
// nomi/functions/check-payments.ts
import { defineFunction } from 'nomi-relay/functions';
import { askMidtrans } from './_shared/midtrans.ts';

export default defineFunction(async (_req, ctx) => {
  const { data } = await ctx.admin.from('payment').select('*').eq('status', 'waiting').order('created_at').limit(100);
  for (const payment of data ?? []) await askMidtrans(ctx, payment).catch(() => null);
  return new Response('OK');
});
```

```json
{
  "functions": {
    "pay": { "auth": "public" },
    "payment-status": { "auth": "public" },
    "payment-notice": { "auth": "public" },
    "check-payments": { "schedule": "*/5 * * * *", "timeout": 60 }
  }
}
```

The message from Midtrans is only a nudge. Anyone can send one, so it never marks an order paid by
itself: the function asks Midtrans, and only that answer counts, with the amount compared too.

## When the message never comes

It happens: the network drops, or Midtrans is slow. Nothing may depend on it alone.

1. While the QR is on screen, ask `payment-status` every 3 seconds, and every 10 after a minute.
   Stop while the tab is hidden and ask once when it comes back.
2. `check-payments` looks at everything still open every 5 minutes, also when nobody is watching.
3. The cashier has a button "Cek pembayaran" on an open order, which asks right then.

Never let anyone mark a QRIS order as paid by hand. Cash is its own choice, with the amount received
and the change.

## The screen

- The QR large (at least 240 px), the amount above it, the time left, and "Bayar dengan aplikasi
  bank atau dompet digital apa pun". On the customer's own phone also a button to save the QR, as
  they can't scan their own screen.
- Paid, expired and not available each have their own words. Expired offers "Buat QR baru".
- In test mode every pay screen says "Mode coba, belum uang sungguhan". To try it, open
  simulator.sandbox.midtrans.com/v2/qris/index and paste the QR image's address. Never pay a test
  QR with real money.
- The owner's settings page has the switch "Terima pembayaran sungguhan", off to begin with. Before
  it goes on, check the live key: ask Midtrans for the status of a made-up id. 404 means the key
  works, 401 means it doesn't. You never switch it on yourself.

## A WhatsApp button with the order filled in

For ordering by chat, and next to a paid order for questions:

```ts
export function whatsappLink(phone: string, order: { lines: { name: string; quantity: number; price: number }[]; name: string; note?: string }) {
  const rupiah = (amount: number) => `Rp ${amount.toLocaleString('id-ID')}`;
  const total = order.lines.reduce((sum, line) => sum + line.quantity * line.price, 0);
  const text = [
    `Halo, saya ${order.name} mau pesan:`,
    ...order.lines.map((line) => `${line.quantity}x ${line.name} (${rupiah(line.quantity * line.price)})`),
    `Total ${rupiah(total)}`,
    ...(order.note ? [`Catatan: ${order.note}`] : [])
  ].join('\n');
  const number = phone.replace(/\D/g, '').replace(/^0/, '62');
  return `https://wa.me/${number}?text=${encodeURIComponent(text)}`;
}
```

Make it a normal link with `target="_blank"` and `rel="noopener"`, so it opens the app on a phone.
The business's number comes from its settings, not from your code. Nothing is sent by itself: the
customer presses send. Save the order first when the app keeps orders, so it isn't lost when they
don't.

## Before you finish

Say in your summary that payments are in test mode, which two keys to add and where, that Midtrans
charges the business a fee per payment, and that the owner switches it on.
