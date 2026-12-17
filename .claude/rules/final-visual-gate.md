# Final Visual Gate — Zero Tolerance (Critical)

Before finishing any UI, layout, component, dialog, or styling task (and before opening or updating any PR), you **MUST** load and execute the `final-visual-gate` skill (`.claude/skills/final-visual-gate/SKILL.md`).

## Non-negotiable rules
1. **Check everything live:** Inspect screenshots across Desktop (`1280×800`), Tablet (`820×1180`), and Mobile (`390×844` / `320px`) in **both Light and Dark** modes, including every touched modal, popover, dropdown, and context menu.
2. **Audit geometry & alignment:** Verify zero horizontal overflow (`scrollWidth <= innerWidth`), zero clipped cards/rows, zero squashed inputs/buttons, exact horizontal/vertical centering and sibling baseline alignment, and zero off-screen or z-index-blocked popovers.
3. **Audit visual craft & consistency:** Verify consistent shared `$lib/ui/` components across Home and Chat, soft v4 surfaces/borders in both themes, live animated mascots, and zero dead clicks or invalid toggles.
4. **Zero tolerance — fix immediately:** Never excuse an off-position element, clipped card, contrast issue, or inconsistency as "minor". Fix it immediately, re-run mechanical checks (`svelte-check`, `ui/lint`, `ds/lint`), re-capture, and re-inspect the screenshot until 0 defects remain.
