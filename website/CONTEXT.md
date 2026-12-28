# website/ - Static Download Page (Vercel Free)

One job: serve Recap's lightweight, light-glass download website matching the desktop app's palette, with zero build step and zero runtime cost.

## Inputs
- Palette & motion rules: `../DESIGN.md`
- App icon source: `../src-tauri/icons/icon.png` (copied to `icon.png`)
- Release link target: `https://github.com/Wasay09/Recap/releases/latest`

Do NOT load: `../src-tauri/src/` unless updating release capabilities or copy.

## Process
1. Keep pure static HTML/CSS/JS (no framework, no external fonts, zero backend).
2. Keep download links pointed at GitHub Releases so real installers open without `npm run tauri dev`.
3. Follow `../DESIGN.md` (custom `--ease-out`, hover gating, all three OS accessibility guards).

## Outputs
- Static files deployed free on Vercel (Root Directory: `website`).

## Check
Verify all local asset refs (`icon.png`, `styles.css`, `app.js`) exist and `node --check website/app.js` passes cleanly.
