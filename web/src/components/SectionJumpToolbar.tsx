interface SectionJumpToolbarProps {
  sectionLabels: string[]
  dragStartLabel: string | null
  setDragStartLabel: (label: string | null) => void
  setDragCurrentLabel: (label: string | null) => void
  activeHighlightedLabels: Set<string>
  handleSectionJump: (label: string) => void
  handleSectionRangeSelect: (labelA: string, labelB: string) => void
}

export function SectionJumpToolbar({
  sectionLabels,
  dragStartLabel,
  setDragStartLabel,
  setDragCurrentLabel,
  activeHighlightedLabels,
  handleSectionJump,
  handleSectionRangeSelect,
}: SectionJumpToolbarProps) {
  if (sectionLabels.length === 0) return null

  return (
    <div className="workspace-toolbar">
      <span className="workspace-toolbar-label" id="section-jump-label">
        Sections
      </span>
      <div
        role="toolbar"
        aria-labelledby="section-jump-label"
        className="workspace-toolbar-sections toolbar-scroll-list"
        style={{
          userSelect: dragStartLabel !== null ? 'none' : undefined,
          touchAction: dragStartLabel !== null ? 'none' : undefined,
        }}
        onMouseDown={(e) => e.preventDefault()}
        onMouseUp={() => {
          setDragStartLabel(null)
          setDragCurrentLabel(null)
        }}
        onMouseLeave={() => {
          setDragStartLabel(null)
          setDragCurrentLabel(null)
        }}
        onTouchMove={(e) => {
          if (dragStartLabel === null) return
          const touch = e.touches[0]
          if (!touch) return
          const target = document.elementFromPoint(touch.clientX, touch.clientY)
          const label = target
            ?.closest('[data-section-label]')
            ?.getAttribute('data-section-label')
          if (!label) return
          setDragCurrentLabel(label)
          handleSectionRangeSelect(dragStartLabel, label)
        }}
        onTouchEnd={() => {
          setDragStartLabel(null)
          setDragCurrentLabel(null)
        }}
        onTouchCancel={() => {
          setDragStartLabel(null)
          setDragCurrentLabel(null)
        }}
      >
        {sectionLabels.map((label) => (
          <button
            key={label}
            type="button"
            data-section-label={label}
            className={[
              'section-jump-btn',
              activeHighlightedLabels.has(label)
                ? 'section-jump-btn--dragging'
                : '',
            ].join(' ')}
            style={{
              cursor: dragStartLabel !== null ? 'ew-resize' : undefined,
            }}
            onMouseDown={() => {
              setDragStartLabel(label)
              setDragCurrentLabel(label)
              handleSectionJump(label)
            }}
            onMouseEnter={() => {
              if (dragStartLabel !== null) {
                setDragCurrentLabel(label)
                handleSectionRangeSelect(dragStartLabel, label)
              }
            }}
            onTouchStart={() => {
              setDragStartLabel(label)
              setDragCurrentLabel(label)
              handleSectionJump(label)
            }}
          >
            {label}
          </button>
        ))}
      </div>
    </div>
  )
}
