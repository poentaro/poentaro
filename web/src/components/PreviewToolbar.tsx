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
  const { fullscreen, setFullscreen } = previewLayout
  const playbackDisabled =
    measureAudioGenerating || !soundfontReady || measurePlaybackMode !== null
  return (
    <div role="toolbar" aria-label="Preview" className="preview-toolbar">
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
