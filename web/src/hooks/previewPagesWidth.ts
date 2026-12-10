/** Which panes show beside the preview. */
export interface PaneState {
  editorHidden: boolean
  fullscreen: boolean
}

/** The preview pages' settled width, and the panes it was measured in. */
export interface PagesWidthMeasurement extends PaneState {
  widthPx: number
}

/** The pages' width in `target`, from a width measured in other panes.
 * Hiding the editor hands its whole width to the preview, so the change is
 * known the moment the editor is toggled, before its slide ends and the
 * new width settles. `null` when it can't be told: across fullscreen, or
 * before the editor's width is known (it is never reported on mobile, where
 * the panes stack and the editor doesn't change the preview's width). */
export function pagesWidthIn(
  measured: PagesWidthMeasurement,
  target: PaneState,
  editorPaneWidthPx: number,
): number | null {
  if (measured.fullscreen !== target.fullscreen) return null
  if (measured.fullscreen || measured.editorHidden === target.editorHidden) {
    return measured.widthPx
  }
  if (editorPaneWidthPx <= 0) return null
  return Math.floor(
    measured.widthPx +
      (target.editorHidden ? editorPaneWidthPx : -editorPaneWidthPx),
  )
}
