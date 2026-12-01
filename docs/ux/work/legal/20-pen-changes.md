# Legal — pen changes

Owner's instruction (2026-12-01): "no ux gate, just design it on pen then implement it". Designed in Nomi.pen
without a proposal or ux-lead gate 1; logged in `docs/ux/bypass-log.md`.

## Where it is on the canvas

One block at x 96000, y 600, in labelled rows (each: dark frames on one line, light twins under them):
`Legal — public pages (desktop)`, `Legal — consent, sign-in & settings (desktop)`, `Legal — unsubscribe
(desktop)`, `Legal — mobile`, and `Legal — earlier draft (8), superseded` (an earlier, unlabelled draft kept
because the rules say never to delete frames). Admin › Legal is built in code without pen frames (owner).

## Frames

| Screen | Desktop dark | Desktop light | Phone dark | Phone light |
|---|---|---|---|---|
| Public document page (`/legal/<doc>`) | `Legal / Document — Dark` PiBXC | `Legal / Document — Light` qztwV | `Phone / Legal / Document — Dark` aDkvW | `Phone / Legal / Document — Light` Bau7V |
| Public hub (`/legal`) | `Legal / Hub — Dark` x9WKt | `Legal / Hub — Light` Q6wBL | `Phone / Legal / Hub — Dark` MWttO | `Phone / Legal / Hub — Light` wI0CQ |
| Acceptance gate (existing account, outdated version) | `Legal / Acceptance gate — Dark` yhiju | `… — Light` tpJFj | `Phone / Legal / Acceptance gate — Dark` Szzj4 | `… — Light` wI2PL |
| Welcome consent (new account, any sign-up path) | `Legal / Welcome consent — Dark` sUnYD | `… — Light` XqzML | `Phone / Legal / Welcome consent — Dark` V057bg | `… — Light` Bkab2 |
| Settings › Terms & privacy | `App / Settings / Legal — Dark` B3fkH | `… — Light` J8sAi | `Phone / Settings / Legal — Dark` y4fTZ | `… — Light` fqucL |
| Sign-in footer with links | `Auth / Sign in or create — legal links — Dark` vbo2e | `… — Light` MyxPg | — (same footer, stacked) | — |
| You tab, Legal row | — | — | `Phone / You — Legal row — Dark` GEPg7 | `… — Light` EERtG |

## Changes to existing frames and components

- `Account Menu` component (LkJLt): new row **Terms & privacy** (`scale` icon, ref A9cZD) after Keyboard shortcuts.
  Every instance gets it.
- `Marketing / Landing — Light v2` (q5wr0) and `Dark v2` (xlxsI), footer: the Legal column is now Privacy Policy,
  Terms of Service, Acceptable Use, Payments & Refunds, Cookie Notice, All legal documents (Security removed: no
  such page). The copyright line names the operator: "© 2026 PT Gak Kemahalan Gak Kemurahan · NIB 2906260084705"
  (was "PT Nomi Kru Digital").
- The settings nav component already had the LEGAL group with "Terms & privacy"; `App / Settings / Legal` is the
  page it opens.

## Decisions

- **Public pages use the landing's own chrome** (owner: "follow the current style landing page"): the landing Nav
  and Footer (copied from the v2 landings), 1440 wide, mono eyebrow over a 52 px headline, 17 px lead, 16 px body
  at 1.6. Phone: a compact landing nav (mark, Sign in, menu), stacked footer, no native status bar (a web page).
- **Document page**: table of contents on the left (active item marked), article 720 wide, all documents on the
  right. Header: eyebrow `LEGAL · VERSI 1.0`, title, summary, effective and updated dates, version history link,
  then Bahasa Indonesia / English switch and **Unduh PDF**. A notice says the Indonesian text is binding. The
  operator block (company, NIB, address, contact) closes every document.
- **One consent gate for every sign-up path.** The sign-in screen serves both sign-in and sign-up, so a required
  checkbox there would stop returning users. The footer line links Terms and Privacy Policy, and a new account
  sees **Welcome consent** on first entry: the two documents, a required "18 or older and agree" checkbox, and an
  unticked marketing opt-in. An existing account whose accepted version is out of date sees the **Acceptance
  gate** (same, without the opt-in). The only other way out is Sign out.
- Phone gates are bottom sheets over the You tab; desktop gates are dialogs over the app, styled like `Dialog`
  (qXVeZ).
- **Settings › Terms & privacy**: what you agreed to (version, date), all documents (version, PDF), and your data
  (download my data, marketing email, email legal@nomi.build, delete account → General).

## Couldn't do

- Pen has no text underline, so links in running text are marked by colour and weight; the build underlines them.
- The phone status-bar instance (PbaFS) made the light theme render dark when placed directly in a new frame;
  the phone web pages don't use it.
