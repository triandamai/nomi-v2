# The person's own list becomes the first real rows

They attach a photo of the menu, a price list, an Excel or a CSV file. That is the app's first
content: never put sample products next to it, and never ask them to type over what they sent.

## Reading it

- A photo or PDF: read every line yourself. A price like `18K`, `18rb` or `18.000` is 18000. Keep
  names as written, sizes and hot or iced as options of one product when the list does so too.
- A spreadsheet reaches you as text, sheet by sheet, up to 5,000 rows a sheet; it says how many
  more there are. Look at the first rows to find the header, then map its columns to yours.
- **Never guess.** A price you can't read, a cut-off name, a row without a price: leave it out and
  keep it for the list of what you couldn't read. A wrong price costs them money.
- The same product twice with different prices: take neither, and ask.

## Putting it in

Up to about 200 rows go in a migration of their own, after the one that makes the table. Photos of
products they attached go in the project with `add_attachment`.

```sql
-- nomi/migrations/0004_first_menu.sql
insert into category (name, place) values ('Kopi', 1), ('Non kopi', 2);
insert into product (category_id, name, price)
select category.id, list.name, list.price
from (values
  ('Kopi', 'Es Kopi Susu', 18000),
  ('Kopi', 'Americano', 15000),
  ('Non kopi', 'Teh Tarik', 12000)
) as list (category, name, price)
join category on category.name = list.category;
```

These tables have no owner column: they are the business's, so the prices the person changes while
trying come along to the live app the first time they publish.

More than 200 rows: don't type them out. Build the page they will need anyway, for the owner only:
choose a file, see the first rows and which column is which, then import. Read a CSV with
`papaparse` and an `.xlsx` with `read-excel-file`, in the browser, and insert 200 rows at a time.
It shows the same two numbers: how many came in, and which rows didn't with why. Importing the same
file again changes prices and adds what is new, matched on code or name, and doubles nothing.

## Changing it later

The owner can add, change and hide a product, its price and its photo in the app itself. Hide
instead of delete once something was sold, so old sales keep their name. A sale keeps the name and
price of that moment in its own row.

## Before you finish

Say both numbers in your summary, in their words: "34 menu dari fotomu sudah masuk. 2 belum
terbaca: baris ke-7 (harganya kena lipatan) dan 'Es ... Gula Aren'. Kirim harganya di sini, ya."
When everything could be read, say that too.
