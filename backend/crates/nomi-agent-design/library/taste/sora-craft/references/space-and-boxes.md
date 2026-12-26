# Space and Boxes

The mistakes people notice first in a finished app are not about colour. Something touches the edge of its box, two texts lie on top of each other, or a list has no room left. These rules prevent that. They count for every screen, drawn or built.

## 1. Every box keeps space inside
- A box is anything with an outline, its own background or rounded corners: a card, a panel, a dialog, a sheet, an empty state. Nothing inside it touches the edge.
- The space is the same on all four sides: card and panel `16`, dialog and sheet `24`, large dialog `32`. Blocks inside sit as far apart as that space. Buttons, chips and inputs keep their own size.
- **One owner.** The box gives the space, and the parts inside add none of their own at the edge. When each part thinks the other one has it, nobody does. Check this again whenever a box is rewritten or a part moves to another box.
- **One left edge and one right edge.** Title, label, field, row and button in the same box start and end on the same lines. A title at `4`, a field at `0` and a list at `12` look broken even when nobody can say why.
- Only a picture, a dividing line or a row across the full width may reach the edge, on purpose. Such a row keeps the space inside itself.
- **A phone screen is a box too:** `16` left and right on every page, and also in a sheet or dialog that fills the screen.
- Use fewer boxes. A list is rows with a line between them, not a stack of cards, and an outlined box never sits in another outlined box.

## 2. Space by relationship
A scale only lists the numbers you may use; it never says which one. For any two neighbours, ask these in order and stop at the first yes:

| Relationship | Gap |
|---|---|
| Two parts of one fact (a title and its line, an amount and its unit) | `2` |
| One labels the other (a field label and its field, an icon and its text) | `4` |
| Siblings in one group (list rows, chips, buttons side by side) | `8` |
| Different groups | `16` |
| Different sections | `24` |
| Different regions of the page | `40`, or `64` on a phone and `96` on desktop for public pages |

- **Never pick a value between two steps** because it looks a little better on one screen: the same relationship must look the same on every screen.
- **What keeps its own size:** padding inside buttons, chips and inputs, page margins, and links that are only text side by side (`24`, so they read as separate).
- **Check before saving:** list the gaps you used. Each one is a step above, and the same relationship never has two values.

## 3. A row on a phone
- A row has one thing to read and at most two small controls. The third one goes into a menu, or the controls get their own line below.
- The text gets its room first. A long name may take two lines, the price on the right never shrinks, and nothing runs over anything else.
- When a text breaks after every word, the row is too full. Making the text smaller doesn't solve that.

## 4. A panel with a list, a total and a button
- Only the list scrolls. The total and the main button always stay in view, also on a low laptop screen (`640` high).
- The list keeps room for at least two rows and a piece of the next one, so people see there is more. When everything doesn't fit, optional fields move behind one button or into the next step. The list is never what gives way.
- When a bar is fixed to the bottom, the page ends with that much extra room and `24` more, so the last row is never behind it.

## 5. Look before it is done
Look at `390` wide and at `1280 x 640`, with nothing in it, with three items and with a very long name:
1. Does anything touch the edge of its box, or of the screen?
2. Does any text lie on another text, or is a word cut off?
3. Are two rows of the list, the total and the main button in view together?
4. Do the gaps follow the table?

Look again after every rewrite, also a small one. Space is the first thing that gets lost.
