import { ChevronDownIcon, ZoomInIcon, ZoomOutIcon } from '@radix-ui/react-icons'
import { ListStart, ListVideo } from 'lucide-react'
import { useLayoutEffect, useRef } from 'react'
import { MOBILE_BREAKPOINT_QUERY, useMediaQuery } from '../hooks/useMediaQuery'
import {
  playFromCurrentMeasureShortcutLabel,
  shortcutLabel,
} from '../utils/shortcutLabels'
import type { AppWorkspaceProps } from './AppWorkspace.types'
import { PauseIcon } from './icons/PlaybackIcons'
import { MetronomeToggleButton } from './MetronomeToggleButton'
import { NotationToggle } from './NotationToggle'
import { PageViewToggle } from './PageViewToggle'
import { PlayMeasureButton } from './PlayMeasureButton'
import { PreviewFullscreenButton } from './PreviewFullscreenButton'
import { ResponsiveMenu } from './ResponsiveMenu'
import { ScoreOrderToggle } from './ScoreOrderToggle'
import { TooltipButton } from './ToolbarTooltip'

type PreviewToolbarProps = Pick<
  AppWorkspaceProps,
  | 'scoreControls'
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
  scoreControls,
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
  const playingScore =
    measurePlaybackMode === 'all' || measurePlaybackMode === 'sequence'
  return (
    <div
      ref={toolbarRef}
      role="toolbar"
      aria-label="Preview"
      className="preview-toolbar"
    >
      <div className="preview-score-controls">{scoreControls}</div>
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
          {playingScore ? (
            <TooltipButton
              type="button"
              className="preview-export-btn notation-toggle-trigger"
              aria-label="Pause playback"
              tooltip="Pause playback"
              onClick={stopMeasurePlayback}
            >
              <PauseIcon className="play-btn-icon" aria-hidden="true" />
              <span className="preview-toolbar-label">Pause</span>
            </TooltipButton>
          ) : (
            <ResponsiveMenu.Root>
              <ResponsiveMenu.Trigger asChild>
                <TooltipButton
                  type="button"
                  className="preview-export-btn notation-toggle-trigger play-menu-trigger"
                  aria-label="Play"
                  tooltip="Play score"
                  disabled={playbackDisabled}
                >
                  {measureAudioGenerating ? (
                    <span className="play-measure-spinner" aria-hidden="true" />
                  ) : (
                    <ListVideo className="play-btn-icon" aria-hidden="true" />
                  )}
                  <span className="preview-toolbar-label">Play</span>
                  <ChevronDownIcon
                    className="export-menu-caret"
                    aria-hidden="true"
                  />
                </TooltipButton>
              </ResponsiveMenu.Trigger>
              <ResponsiveMenu.Content
                className="export-menu-list"
                title="Play"
                sideOffset={4}
              >
                <ResponsiveMenu.Item
                  className="export-menu-item"
                  onSelect={playAll}
                >
                  <ListVideo size={16} aria-hidden="true" />
                  Play entire score
                </ResponsiveMenu.Item>
                <ResponsiveMenu.Item
                  className="export-menu-item"
                  disabled={selectedSequenceRange === null}
                  onSelect={playFromCurrentMeasure}
                >
                  <ListStart size={16} aria-hidden="true" />
                  Play from current measure
                  {selectedSequenceRange &&
                    ` (Measure ${selectedSequenceRange.start + 1})`}
                  <kbd>{playFromCurrentMeasureShortcutLabel}</kbd>
                </ResponsiveMenu.Item>
              </ResponsiveMenu.Content>
            </ResponsiveMenu.Root>
          )}
        </div>
      )}
      <div className="preview-view-controls">
        <PageViewToggle
          view={previewLayout.view}
          onChange={previewLayout.setView}
          fullscreen={fullscreen}
        />
        <NotationToggle
          notation={staffNotation.notation}
          onChange={staffNotation.setNotation}
        />
        <ScoreOrderToggle layout={previewLayout} />
        <TooltipButton
          type="button"
          className="preview-export-btn notation-toggle-trigger"
          aria-label="Zoom out"
          tooltip="Zoom out"
          disabled={!previewLayout.canZoomOut}
          onClick={previewLayout.zoomOut}
        >
          <ZoomOutIcon aria-hidden="true" />
          <span className="preview-toolbar-label">Zoom out</span>
        </TooltipButton>
        <TooltipButton
          type="button"
          className="preview-export-btn notation-toggle-trigger"
          aria-label="Zoom in"
          tooltip="Zoom in"
          disabled={!previewLayout.canZoomIn}
          onClick={previewLayout.zoomIn}
        >
          <ZoomInIcon aria-hidden="true" />
          <span className="preview-toolbar-label">Zoom in</span>
        </TooltipButton>
        <PreviewFullscreenButton
          fullscreen={fullscreen}
          onToggle={() => setFullscreen(!fullscreen)}
        />
      </div>
    </div>
  )
}
