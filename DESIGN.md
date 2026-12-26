# Recap — Design & Motion Rules

Distilled from `.agents/skills/emil-design-eng/`, `.agents/skills/apple-design/`, and `.agents/references/` for a lightweight, **light see-through Cluely-style** desktop HUD (`520 × 620`) running on Tauri v2 + Svelte 5.

## Core Design Principles

1. **Light translucent glass hierarchy (Apple Materials + Cluely feel):** Keep the HUD surface airy and see-through (`--glass-opacity: 0.62`, `backdrop-filter: blur(18px)` + macOS `Popover` vibrancy forced to `Theme::Light`) with a calm **Mist & Periwinkle-Slate** palette and crisp specular top edge. Never stack heavy opaque or dark surfaces; keep slate-ink contrast legible over light frosted glass.
2. **Typography:** Use the platform system font stack (`-apple-system`, `Segoe UI`, `system-ui`). Tighten tracking on large headings (`-0.02em`), keep body near `0`, cap long reading blocks near `65ch`, and use `font-variant-numeric: tabular-nums` on badges, counts, and metrics so numbers never jitter.
3. **Edge-case polish:** Always `flex-shrink: 0` on dots/avatars/icons, switch relative timestamps (`"3d ago"`) to absolute dates after a week, and pluralize counts properly.
4. **Simplicity, not minimalism:** Show the common path first (e.g., email + Sign in with Microsoft) and tuck developer overrides one level deeper (`<details>`).

## Motion & Animation Ingredients

1. **Decide by frequency first:**
   - Global hotkey show/hide (`Cmd/Ctrl + Shift + Space`) & keyboard actions → **no animation** (must feel instant).
   - High-frequency hovers/tabs → crisp, minimal transitions (`120–160ms`).
   - Drawers/popovers/state swaps → fast `ease-out` under `300ms`.
2. **Custom easing tokens (never `ease-in` on UI):**
   - Enter/exit & feedback: `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)`
   - On-screen movement / morphing: `--ease-in-out: cubic-bezier(0.77, 0, 0.175, 1)`
   - Drawers / sheets: `--ease-drawer: cubic-bezier(0.32, 0.72, 0, 1)`
3. **Exact properties only:** Never write `transition: all`. List exact GPU-friendly properties (`transform`, `opacity`, `background-color`, `border-color`, `color`).
4. **Press feedback & realistic entrances:**
   - Pressable controls use subtle `:active { transform: scale(0.97); }` (`100–160ms var(--ease-out)`).
   - Never animate from `scale(0)` — start from `scale(0.95); opacity: 0`.
   - Origin-aware popovers use `transform-origin` anchored to their trigger (modals stay centered).
   - Use CSS transitions (interruptible) over `@keyframes` for dynamic/rapidly toggled UI.
   - If a crossfade feels harsh, bridge it with subtle `filter: blur(2px)` (always `< 20px`).
5. **Performance budget (matches Recap efficiency goal):**
   - Animate `transform` and `opacity` (skip layout/paint).
   - Never mutate inheritable CSS variables on large parents during drags — write `transform` directly on the element.
   - Add `will-change: transform` only after measuring a real shift or dropped frame.
6. **Accessibility (all three OS signals):**
   - `@media (prefers-reduced-motion: reduce)` → replace slides/springs with short opacity fades, remove overshoot.
   - `@media (prefers-reduced-transparency: reduce)` → raise background opacity and drop blur.
   - `@media (prefers-contrast: more)` → near-solid background with sharper contrasting borders.
   - Gate hover motion behind `@media (hover: hover) and (pointer: fine)`.

## Review Format

When reviewing UI or motion code, report issues as one markdown table: **Before | After | Why**.
