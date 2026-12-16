import * as Dialog from '@radix-ui/react-dialog'
import {
  type KeyboardEvent,
  type ReactElement,
  useId,
  useRef,
  useState,
} from 'react'
import { useSoundChoices } from '../hooks/useSoundChoices'
import { GM_INSTRUMENTS } from '../utils/gmInstruments'
import { shortcutModifierLabel } from '../utils/shortcutLabels'
import { SoundfontSearchRow } from './SoundfontSearchRow'
import './soundfont-search.css'
import {
  type ActiveTag,
  instrumentFuzzyScore,
  percussionFuzzyScore,
  tagKey,
} from './soundfontSearchHelpers'

export function SoundfontSearchModal({
  trigger,
  open,
  onOpenChange,
  mode,
  currentProgram,
  onSelect,
  previewInstrument,
  previewPercussion,
  stopPreviewInstrument,
  previewAudioPlaying,
}: {
  trigger: ReactElement
  open: boolean
  onOpenChange: (open: boolean) => void
  mode: 'instrument' | 'percussion'
  currentProgram: number | null
  onSelect: (program: number | null) => void
  previewInstrument: (programNumber: number) => void
  previewPercussion: (key: number) => void
  stopPreviewInstrument: () => void
  previewAudioPlaying: boolean
}) {
  const searchRef = useRef<HTMLInputElement>(null)
  const resultsId = useId()
  const [activeIndex, setActiveIndex] = useState<number | null>(null)
  const [query, setQuery] = useState('')
  const [activeTags, setActiveTags] = useState<Map<string, ActiveTag>>(
    new Map(),
  )
  const [previewingNumber, setPreviewingNumber] = useState<number | null>(null)
  const soundChoices = useSoundChoices(open)
  const instrumentLabels = new Map(
    (soundChoices?.instruments ?? []).map((choice) => [
      choice.program,
      choice.label,
    ]),
  )

  function toggleTag(tag: ActiveTag) {
    setActiveIndex(null)
    const key = tagKey(tag)
    setActiveTags((prev) => {
      const next = new Map(prev)
      if (next.has(key)) {
        next.delete(key)
      } else {
        next.set(key, tag)
      }
      return next
    })
  }

  const filteredInstruments =
    mode === 'instrument'
      ? GM_INSTRUMENTS.flatMap((instrument) => {
          const label = instrumentLabels.get(instrument.program)
          if (label === undefined) return []
          for (const tag of activeTags.values()) {
            if (tag.kind === 'category' && instrument.category !== tag.value)
              return []
            if (tag.kind === 'source' && instrument.source !== tag.value)
              return []
            if (tag.kind === 'role' && instrument.role !== tag.value) return []
            if (
              tag.kind === 'articulation' &&
              instrument.articulation !== tag.value
            )
              return []
          }
          if (query.trim() === '') return [{ instrument, label, score: 0 }]
          const score = instrumentFuzzyScore(query, instrument, label)
          if (score === 0) return []
          return [{ instrument, label, score }]
        }).sort((a, b) => b.score - a.score)
      : []

  const filteredPercussion =
    mode === 'percussion'
      ? (soundChoices?.percussion ?? [])
          .flatMap((choice) => {
            if (query.trim() === '') return [{ choice, score: 0 }]
            const score = percussionFuzzyScore(query, choice)
            if (score === 0) return []
            return [{ choice, score }]
          })
          .sort((a, b) => b.score - a.score)
      : []

  function handlePlay(number: number) {
    if (previewingNumber === number && previewAudioPlaying) {
      stopPreviewInstrument()
      setPreviewingNumber(null)
    } else {
      setPreviewingNumber(number)
      if (mode === 'percussion') {
        previewPercussion(number)
      } else {
        previewInstrument(number)
      }
    }
  }

  const results = [
    { program: null, label: 'default sound', tags: null },
    ...filteredInstruments.map(({ instrument, label }) => ({
      program: instrument.program,
      label,
      tags: instrument,
    })),
    ...filteredPercussion.map(({ choice }) => ({
      program: choice.program,
      label: choice.label,
      tags: null,
    })),
  ]

  function resultId(index: number) {
    return `${resultsId}-${index}`
  }

  function handleNavigation(event: KeyboardEvent<HTMLInputElement>) {
    const { key, ctrlKey, metaKey } = event
    if (event.nativeEvent.isComposing || event.altKey || event.shiftKey) return

    // The default sound stays visible while filtering, but isn't a search match.
    const firstMatch = query.trim() === '' ? 0 : 1
    if (key === 'Enter') {
      event.preventDefault()
      event.stopPropagation()
      if (event.repeat || (activeIndex === null && firstMatch === 0)) return
      const result = results[activeIndex ?? firstMatch]
      if (!result) return

      if (ctrlKey || metaKey) {
        if (result.program !== null) handlePlay(result.program)
      } else {
        onSelect(result.program)
      }
      return
    }

    if (ctrlKey || metaKey || (key !== 'ArrowDown' && key !== 'ArrowUp')) return
    event.preventDefault()
    const lastIndex = results.length - 1
    const movingDown = key === 'ArrowDown'
    const startIndex = movingDown ? firstMatch : lastIndex
    const nextIndex =
      activeIndex === null
        ? startIndex
        : Math.max(0, Math.min(lastIndex, activeIndex + (movingDown ? 1 : -1)))
    if (nextIndex > lastIndex) return
    setActiveIndex(nextIndex)
    document
      .getElementById(resultId(nextIndex))
      ?.scrollIntoView({ block: 'nearest' })
  }

  function handleOpenChange(nextOpen: boolean) {
    if (nextOpen) {
      setQuery('')
      setActiveIndex(null)
      setActiveTags(new Map())
    }
    onOpenChange(nextOpen)
  }

  return (
    <Dialog.Root open={open} onOpenChange={handleOpenChange}>
      <Dialog.Trigger asChild>{trigger}</Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay
          style={{
            position: 'fixed',
            inset: 0,
            background: 'rgba(0,0,0,0.35)',
            zIndex: 1100,
          }}
        />
        <Dialog.Content
          onOpenAutoFocus={(event) => {
            event.preventDefault()
            searchRef.current?.focus()
          }}
          style={{
            position: 'fixed',
            top: '50%',
            left: '50%',
            transform: 'translate(-50%, -50%)',
            background: '#fff',
            border: '1px solid #ddd',
            borderRadius: '6px',
            boxShadow: '0 8px 32px rgba(0,0,0,0.16)',
            zIndex: 1101,
            width: 'max(60vw, 400px)',
            maxWidth: '90vw',
            maxHeight: '80vh',
            display: 'flex',
            flexDirection: 'column',
            fontFamily: 'var(--mono, monospace)',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '12px 16px',
              borderBottom: '1px solid #eee',
            }}
          >
            <Dialog.Title
              style={{ margin: 0, fontSize: '14px', fontWeight: 600 }}
            >
              {mode === 'percussion'
                ? 'Select percussion sound'
                : 'Select soundfont'}
            </Dialog.Title>
            <Dialog.Close
              style={{
                background: 'none',
                border: 'none',
                cursor: 'pointer',
                fontSize: '16px',
                color: '#666',
                lineHeight: 1,
                padding: '2px 4px',
              }}
            >
              ×
            </Dialog.Close>
          </div>

          <div style={{ padding: '8px 12px', borderBottom: '1px solid #eee' }}>
            <input
              ref={searchRef}
              type="text"
              role="combobox"
              aria-expanded={open}
              aria-autocomplete="list"
              aria-haspopup="grid"
              aria-controls={resultsId}
              aria-activedescendant={
                activeIndex === null ? undefined : resultId(activeIndex)
              }
              onKeyDown={handleNavigation}
              aria-label={
                mode === 'percussion'
                  ? 'Search percussion sounds'
                  : 'Search soundfonts'
              }
              placeholder="Search..."
              value={query}
              onChange={(event) => {
                setQuery(event.target.value)
                setActiveIndex(null)
              }}
              style={{
                width: '100%',
                boxSizing: 'border-box',
                fontSize: '13px',
                fontFamily: 'var(--mono, monospace)',
                border: '1px solid #cbd5e0',
                borderRadius: '3px',
                padding: '4px 8px',
              }}
            />
          </div>

          <div style={{ overflowY: 'auto', flex: 1 }}>
            <table
              id={resultsId}
              // biome-ignore lint/a11y/noNoninteractiveElementToInteractiveRole: The search combobox navigates this interactive results grid.
              role="grid"
              aria-label="Search results"
              style={{
                width: '100%',
                borderCollapse: 'collapse',
                tableLayout: 'fixed',
              }}
            >
              <tbody>
                {results.map(({ program, label, tags }, index) => (
                  <tr
                    key={program ?? 'default'}
                    id={resultId(index)}
                    aria-selected={activeIndex === index}
                    tabIndex={-1}
                  >
                    <td style={{ padding: 0 }}>
                      <SoundfontSearchRow
                        label={label}
                        tags={tags}
                        activeTags={activeTags}
                        isActive={activeIndex === index}
                        isSelected={currentProgram === program}
                        isPreviewing={
                          previewingNumber === program && previewAudioPlaying
                        }
                        onPlay={
                          program === null ? null : () => handlePlay(program)
                        }
                        onSelect={() => onSelect(program)}
                        onTagClick={toggleTag}
                      />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <Dialog.Description className="soundfont-search-shortcuts">
            <span>
              <kbd aria-label="Up arrow">↑</kbd>{' '}
              <kbd aria-label="Down arrow">↓</kbd> Navigate
            </span>
            <span>
              <kbd>{shortcutModifierLabel}</kbd> + <kbd>Enter</kbd> Preview
            </span>
            <span>
              <kbd>Enter</kbd> Select
            </span>
          </Dialog.Description>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
