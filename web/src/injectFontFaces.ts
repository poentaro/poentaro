import { uniqueBy } from 'remeda'
import { pinnedPreviewRoles } from './fontRoles'

// index.css can't import a JSON/JS constant, so the `@font-face` rules it
// used to hold statically are built here instead, straight from
// `fonts/fonts.json` — the single source of truth for which font file backs
// each `FontFamily` role (see that file's own comments, and `src/fonts.rs`
// on the Rust side). Call this once, before the app renders, so there's no
// extra FOUC window versus the static rules it replaces.

const FORMAT_BY_EXTENSION: Record<string, string> = {
  '.ttf': 'truetype',
  '.otf': 'opentype',
}

function fontFormat(filename: string): string {
  const extension = filename.slice(filename.lastIndexOf('.'))
  const format = FORMAT_BY_EXTENSION[extension]
  if (format == null) {
    throw new Error(
      `injectFontFaces: unknown font file extension "${extension}"`,
    )
  }
  return format
}

/** Family name as it appears bare (without quotes/fallback) in `familyCss`,
 * e.g. `"TW-Kai", sans-serif"` -> `TW-Kai` — that's the name `@font-face`'s
 * own `font-family` declaration needs. */
function bareFamilyName(familyCss: string): string {
  const match = /^"([^"]+)"/.exec(familyCss)
  const name = match?.[1]
  if (name == null) {
    throw new Error(`injectFontFaces: unexpected familyCss "${familyCss}"`)
  }
  return name
}

interface PinnedFontFace {
  familyName: string
  format: string
  url: string
}

/** The font files the preview's text is drawn with. `baseUrl` must be Vite's
 * `import.meta.env.BASE_URL`-shaped value: an absolute path ending in `/`.
 *
 * A role with a `previewFamilyCss` renders in the preview with that generic
 * family instead (see `previewFontFamilyCss`), so it has no face here. Two
 * roles can point at the same font file/family (e.g. while experimenting with
 * a single typeface for both), which gives one face. */
export function pinnedFontFaces(baseUrl: string): PinnedFontFace[] {
  return uniqueBy(
    pinnedPreviewRoles.map((role) => ({
      familyName: bareFamilyName(role.familyCss),
      format: fontFormat(role.filename),
      url: `${baseUrl}fonts/${role.filename}`,
    })),
    ({ familyName }) => familyName,
  )
}

/** Builds the `@font-face` rules as a plain string — split out from
 * `injectFontFaces` so the URL-prefixing logic is unit-testable without a
 * DOM (see injectFontFaces.test.ts). */
export function buildFontFaceCss(baseUrl: string): string {
  return pinnedFontFaces(baseUrl)
    .map(
      ({ familyName, format, url }) => `@font-face {
  font-family: "${familyName}";
  src: url("${url}") format("${format}");
  font-display: swap;
}`,
    )
    .join('\n\n')
}

export function injectFontFaces(
  baseUrl: string = import.meta.env.BASE_URL,
): void {
  const style = document.createElement('style')
  style.textContent = buildFontFaceCss(baseUrl)
  document.head.appendChild(style)
}
