---
name: components-kit
description: "Compact shadcn-svelte design system strip anatomy for canvas.pen: reusable buttons, inputs, tabs, badges, cards, dialogs, and table rows aligned with Koda."
license: "MIT (adapted from shadcn/ui and shadcn-svelte)"
source: "Nomi Design Library (adapted from github.com/shadcn-ui/ui)"
---
# Components Kit (Design System Strip)

Keep the design system frame **compact on the left** (`width: 360` at `x: 0, y: 0`) so your craft budget goes into the actual product screens.

## MUST Include as `reusable: true` Frames
Only define components that repeat across your screens:
1. **`Button / Primary / Default`** (`id: "button-primary"`): height `44` (`48` mobile), `padding: [0, 20]`, `fill: "$color-primary"`, label `button-label` in `$color-primary-foreground` (`14px`, weight `600`).
2. **`Button / Secondary / Default`** (`id: "button-secondary"`): `fill: "$color-muted"`, label in `$color-foreground`.
3. **`Button / Ghost / Default`** (`id: "button-ghost"`): no fill, label in `$color-muted-foreground`.
4. **`Input / Default`** (`id: "input-default"`): height `44`, `fill: "$color-background"`, `stroke: 1px $color-border`, label above (`13px`, weight `500`), value text (`15px`).
5. **`Badge / Status`** (`id: "badge-status"`): compact pill (`height: 26`, `padding: [0, 10]`, `12px` weight `600`) for semantic states only.
6. **`List Row`** (`id: "list-row"`): `height: 56-64`, `stroke: { "bottom": 1 }` hairline, never a 4-sided boxed card.

## shadcn-svelte Mapping Table
| Canvas Component | shadcn-svelte Primitive |
|---|---|
| `Button / Primary`, `Secondary`, `Ghost` | `Button` (`variant="default" \| "secondary" \| "ghost"`) |
| `Input / Default`, `Select`, `Textarea` | `Input`, `Select`, `Textarea` + `Label` |
| `Tabs / Bar` | `Tabs` (`TabsList`, `TabsTrigger`, `TabsContent`) |
| `Dialog / Confirm` | `AlertDialog` (destructive) / `Dialog` (forms) |
| `Table / Data` | `Table` (`TableHeader`, `TableRow`, `TableCell`) |
| `Toast / Banner` | `Sonner` toast / inline `Alert` |

## NEVER
- Never waste 500+ nodes drawing giant color-swatch posters or unused component variants.
- Never invent inconsistent button heights or random border radii across screens.

## Out of scope
Handoff notes and animation specs for Koda live in `components-handoff`.
