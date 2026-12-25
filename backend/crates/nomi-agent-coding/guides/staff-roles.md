# Owner and staff

For an app where not everyone may do the same: a cashier sells, the owner also sees the reports,
sets the prices and decides who works there. Hiding a menu item protects nothing: anyone can type
the address or call the database themselves. The rule lives in the database, and the screen
follows it. This is for a project on Relay; read the relay guide first.

## Who works here

Staff are known by email, because someone can be added before they ever sign in. The email in
`nomi.claims()` is always one the person proved is theirs. The owner is added by the migration, so
they can get into the live app from the first minute. If you don't know which email is the
owner's, ask for it together with your other questions; never make one up, and never let the first
person who signs in become the owner.

```sql
-- nomi/migrations/0002_staff.sql
create table staff (
  email text primary key check (email = lower(email)),
  name text not null,
  role text not null check (role in ('owner', 'cashier'))
);
alter table staff enable row level security;

create function staff_role() returns text
  language sql stable security definer set search_path from current as $$
  select role from staff where email = lower(nomi.claims()->>'email')
$$;

create policy "staff see the team" on staff for select using (staff_role() is not null);
create policy "the owner runs the team" on staff
  using (staff_role() = 'owner') with check (staff_role() = 'owner');

insert into staff (email, name, role) values ('sari@kopisenja.example', 'Sari', 'owner');
```

`staff_role()` is `security definer` so that a rule on `staff` can ask it without going round in
circles. It only ever answers about the person who calls it. Give any other function that treatment
only when it has to pass the rules, and let it check `staff_role()` itself.

## What each may do

Say it per table and per action. A rule that says only "signed in" lets every customer in.

```sql
-- nomi/migrations/0003_sales.sql
create table sale (
  id uuid primary key default gen_random_uuid(),
  total integer not null check (total >= 0),
  made_by uuid default nomi.uid(),
  sold_at timestamptz not null default now()
);
alter table sale enable row level security;

create policy "staff ring up sales" on sale for insert with check (staff_role() is not null);
create policy "the owner sees every sale, a cashier today's" on sale for select using (
  staff_role() = 'owner'
  or (staff_role() = 'cashier' and sold_at >= date_trunc('day', now(), 'Asia/Jakarta'))
);
create policy "only the owner corrects a sale" on sale for update
  using (staff_role() = 'owner') with check (staff_role() = 'owner');
create policy "only the owner removes a sale" on sale for delete using (staff_role() = 'owner');

create view daily_report with (security_invoker = true) as
  select (sold_at at time zone 'Asia/Jakarta')::date as day, count(*) as sales, sum(total) as total
  from sale where staff_role() = 'owner' group by 1;
```

- A view needs `security_invoker = true`. Without it the view shows every row to everyone.
- A new row's owner, role or price comes from the database, never from the browser: a column
  default, or a trigger for a price that must match the product.
- Days follow the shop's own time zone (`Asia/Jakarta`, `Asia/Makassar` or `Asia/Jayapura`).

## On the screen

- After sign-in, call `nomi.rpc('staff_role')` once. No role: say plainly that this email isn't on
  the team yet and who can add it, with a button to sign in with another email.
- A cashier lands on the till and doesn't see links to reports, prices or the team. When they open
  such an address anyway, send them to the till; the database gives them nothing either way.
- The owner gets a page for the team: add by name and email, change a role, remove. The last owner
  can't be removed or made a cashier.
- Several people on one device: the name of who is signed in stays in view, with sign out next to it.

## Before you finish

Name the owner-only pages as `private` in `build_ready`, and tell the person which email is the
owner and how to add a cashier.
