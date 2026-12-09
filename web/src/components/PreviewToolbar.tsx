import { useLayoutEffect, useRef } from 'react'
import { MOBILE_BREAKPOINT_QUERY, useMediaQuery } from '../hooks/useMediaQuery'
import {
  playFromCurrentMeasureShortcutLabel,
  shortcutLabel,
} from '../utils/shortcutLabels'
import type { AppWorkspaceProps } from './AppWorkspace.types'
import { MetronomeToggleButton } from './MetronomeToggleButton'
import { NotationToggle } from './NotationToggle'
import { PageViewToggle } from './PageViewToggle'
import { PlayAllButton } from './PlayAllButton'
import { PlayFromCurrentMeasureButton } from './PlayFromCurrentMeasureButton'
import { PlayMeasureButton } from './PlayMeasureButton'
import { PreviewFullscreenButton } from './PreviewFullscreenButton'
import { ScoreOrderToggle } from './ScoreOrderToggle'

type PreviewToolbarProps = Pick<
  AppWorkspaceProps,
  | 'audioAvailable'
  | 'selectedSequenceRange'
  | 'playFromCurrentMeasure'
  | 'playAll'
  | 'metronomeEnabled'
  | 'onMetronomeEnabledChange'
  | 'measurePlaybackMode'
  | 'stopMeasurePlayback'
  | 'selectedMeasureRange'
  | 'measureAudioGenerating'
  | 'soundfontReady'
  | 'playSelectedMeasures'
  | 'notePlaybackSelectionActive'
  | 'playNoteSelection'
  | 'staffNotation'
  | 'previewLayout'
>

function fitToolbar(toolbar: HTMLDivElement, mobile: boolean) {
  if (mobile) {
    toolbar.setAttribute('data-compact', '')
    return
  }

  // Measure the labeled controls even when the previous layout was compact.
  // The groups keep their intrinsic width, and tooltips don't enter the sum.
  toolbar.removeAttribute('data-compact')
  const style = getComputedStyle(toolbar)
  const controlsWidth = Array.from(toolbar.children).reduce(
    (width, group) => width + group.getBoundingClientRect().width,
    0,
  )
  const requiredWidth =
    controlsWidth +
    Number.parseFloat(style.columnGap) * (toolbar.childElementCount - 1) +
    Number.parseFloat(style.paddingLeft) +
    Number.parseFloat(style.paddingRight)
  toolbar.toggleAttribute('data-compact', requiredWidth > toolbar.clientWidth)
}

export function PreviewToolbar({
  audioAvailable,
  selectedSequenceRange,
  playFromCurrentMeasure,
  playAll,
  metronomeEnabled,
  onMetronomeEnabledChange,
  measurePlaybackMode,
  stopMeasurePlayback,
  selectedMeasureRange,
  measureAudioGenerating,
  soundfontReady,
  playSelectedMeasures,
  notePlaybackSelectionActive,
  playNoteSelection,
  staffNotation,
  previewLayout,
}: PreviewToolbarProps) {
  const toolbarRef = useRef<HTMLDivElement>(null)
  const mobile = useMediaQuery(MOBILE_BREAKPOINT_QUERY)

  // Playback and view changes can change a label without resizing the pane.
  useLayoutEffect(() => {
    if (toolbarRef.current) fitToolbar(toolbarRef.current, mobile)
  })

  useLayoutEffect(() => {
    const toolbar = toolbarRef.current
    if (!toolbar) return
    const observer = new ResizeObserver(() => fitToolbar(toolbar, mobile))
    observer.observe(toolbar)
    return () => observer.disconnect()
  }, [mobile])

  const { fullscreen, setFullscreen } = previewLayout
  const playbackDisabled =
    measureAudioGenerating || !soundfontReady || measurePlaybackMode !== null
  return (
    <div
      ref={toolbarRef}
      role="toolbar"
      aria-label="Preview"
      className="preview-toolbar"
    >
      {audioAvailable && (
        <div className="preview-playback-controls">
          <MetronomeToggleButton
            className="preview-export-btn notation-toggle-trigger"
            enabled={metronomeEnabled}
            disabled={playbackDisabled}
            onChange={onMetronomeEnabledChange}
          />
          <PlayMeasureButton
            disabled={
              (!notePlaybackSelectionActive && selectedMeasureRange === null) ||
              playbackDisabled
            }
            loading={measureAudioGenerating}
            playing={measurePlaybackMode === 'selection'}
            measureRange={selectedMeasureRange}
            noteSelectionActive={notePlaybackSelectionActive}
            onClick={
              notePlaybackSelectionActive
                ? playNoteSelection
                : playSelectedMeasures
            }
            onPause={stopMeasurePlayback}
            shortcutLabel={shortcutLabel}
          />
          <PlayFromCurrentMeasureButton
            disabled={selectedSequenceRange === null || playbackDisabled}
            loading={measureAudioGenerating}
            playing={measurePlaybackMode === 'sequence'}
            currentMeasure={selectedSequenceRange?.start ?? null}
            onClick={playFromCurrentMeasure}
            onPause={stopMeasurePlayback}
            shortcutLabel={playFromCurrentMeasureShortcutLabel}
          />
          <PlayAllButton
            disabled={playbackDisabled}
            loading={measureAudioGenerating}
            playing={measurePlaybackMode === 'all'}
            onClick={playAll}
            onPause={stopMeasurePlayback}
          />
        </div>
      )}
      <div className="preview-view-controls">
        <PageViewToggle
          view={previewLayout.view}
          onChange={previewLayout.setView}
          disabled={fullscreen}
        />
        <NotationToggle
          notation={staffNotation.notation}
          onChange={staffNotation.setNotation}
        />
        <ScoreOrderToggle layout={previewLayout} />
        <PreviewFullscreenButton
          fullscreen={fullscreen}
          onToggle={() => setFullscreen(!fullscreen)}
        />
      </div>
    </div>
  )
}
