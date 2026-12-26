# beats Brand Kit

The brand for **beats**, robust, modern music applications you host yourself. It uses the palette and fonts of the [Host39 brand kit](https://github.com/host39/.github/tree/main/docs/brand).

The main logo is **the record**: a line-drawn disc with an ember label at its centre and no square around it. Use `beats-mark` on light backgrounds and `beats-mark-white` on dark ones. `beats-icon`, the record on the Host39 rounded square, is only for places that need a square, such as app icons and square-only uploads.

## What's Inside

- `logo/svg` and `logo/png`: every form of the logo.
  - `beats-mark`: the record with no square, the main logo.
  - `beats-icon`: the record on its tile, for places that need a square. The default is a paper tile with a mist edge, `-dark` is the ink tile, `-on-dark` lifts the tile to #2E3C47 for very dark backgrounds.
  - `beats-lockup`: mark plus wordmark. Use this wherever there is room.
  - `beats-wordmark`: "beats" alone, in Outfit SemiBold converted to outlines (no font needed).
  - `beats-monochrome`: one colour on transparent, for themed icons, pinned tabs and print.
  - Files ending in `-white` are for dark backgrounds.
- `icons`: PNGs from 16 to 1024 px in light (`icon-*`) and dark (`icon-dark-*`), `favicon.ico` (16, 32, 48), `favicon.svg` and `favicon-dark.svg`, `apple-touch-icon-180.png`, `android-chrome-192.png` and `-512.png`, `maskable-192.png` and `-512.png`, `monochrome-432.png`, and a `site.webmanifest`.
- `social`: `github-avatar-500` and `banner-1280x640` (repo social preview, README header), plus a dark banner.
- `colors`: `palette.css` (CSS variables as light-dark() pairs), `tokens.json` and `palette.png`.

## Quick Use

Repo social preview: Settings, General, Social preview, upload `docs/brand/social/banner-1280x640.png`.

README header (paths are from the repository root; the kit sits in `docs/brand/`):

```html
<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/svg/beats-mark-white.svg" />
  <img src="docs/brand/logo/svg/beats-mark.svg" width="88" height="88" alt="" />
</picture>

# beats

</div>
```

Website `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
<link rel="manifest" href="/site.webmanifest">
```

## Colours

Host39 neutrals with ember as the product accent. Contrast is WCAG 2.x against the canvas.

| Token | Light | Dark | Use | Contrast |
| --- | --- | --- | --- | --- |
| canvas | #F7F5F0 | #161D23 | Page background | |
| surface | #FFFFFF | #1E272F | Cards, sheets, player bar | |
| line | #DCE3E8 | #33404B | Dividers, progress track | |
| fg | #23303A | #EEF1F3 | Body text, titles | 12.4 / 15.0 |
| muted | #56636E | #A7B3BC | Secondary text | 5.7 / 8.0 |
| accent | #E07A5F | #E8876C | Record label, playing bars, progress | shapes only |
| accent-strong | #A84F33 | #E8876C | Primary button fill | |
| on-accent | #FFFFFF | #161D23 | Text on accent-strong | 5.5 / 6.6 |
| accent-text | #A84F33 | #F2A48C | Links, active tab, selected track | 5.0 / 8.5 |
| ok | #477359 | #8CC0A3 | Success, online | 5.0 / 8.3 |

Ember (#E07A5F) is never used for text on light backgrounds (2.7:1). The light text shade #A84F33 is slightly darker than the org's ember text (#B4573A, 4.4:1 on paper) so it passes for small text.

## Fonts

Outfit (headings, wordmark) and Inter (body), as in the Host39 kit. Both are under the SIL Open Font License; ship them as local `woff2` files in the app rather than loading them from a font service.

## Rules

- Clear space around the mark or icon is at least a quarter of its width; around a lockup, the height of the "b".
- Smallest sizes: mark or icon 16 px (use the favicon files at 32 px and below), lockup 96 px wide.
- Only the label is ember. The upper groove is ink, the lower one grey. Don't add grooves, fill the ring, or spin the logo file (a spinning record belongs in the player UI and stops under reduced motion).
- Use the files as they are: no stretching, rotating, outlines, shadows or gradients, and no colours outside the Host39 palette.
- On light backgrounds use `beats-mark` and `beats-lockup`; on dark backgrounds use their `-white` versions. Where a square is needed, use the light icon with its mist edge on light backgrounds and the dark or on-dark icon on dark ones.
- In text, write "beats" in lowercase.

## Branding Permissions

See [BRANDING.md](../../BRANDING.md) for logo and icon reuse, including in forks.
