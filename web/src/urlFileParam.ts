/** Query param used to remember the active file across page reloads. */
const FILE_PARAM = 'file'

export function readFileNameFromUrl(): string | null {
  return new URLSearchParams(window.location.search).get(FILE_PARAM)
}

/** How a `?file=` change lands in browser history: `push` adds an entry
 * (opening a different file, so Back returns to the previous one), `replace`
 * rewrites the current one (initial load, renames, deletes). */
export type FileUrlHistoryMode = 'push' | 'replace'

/** Reflects `name` into the `?file=` query param, so a reload lands back on
 * the same file. No-ops when the param is already up to date. */
export function writeFileNameToUrl(
  name: string,
  mode: FileUrlHistoryMode,
): void {
  const params = new URLSearchParams(window.location.search)
  if (params.get(FILE_PARAM) === name) return
  params.set(FILE_PARAM, name)
  const url = `${window.location.pathname}?${params.toString()}${window.location.hash}`
  if (mode === 'push') window.history.pushState(null, '', url)
  else window.history.replaceState(null, '', url)
}
