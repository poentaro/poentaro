import { useCallback, useMemo } from 'react'
import * as R from 'remeda'
import type { PresetMenuProps } from '../components/PresetMenu'
import {
  type Notation,
  type PresetSummary,
  poentaroWasm,
} from '../poentaroWasm'
import type { PartInfo, ResolvedPartVisibility } from '../types'
import type { StaffNotation } from './useStaffNotation'

interface PresetMenuInputs {
  source: string
  readOnly: boolean
  wasmReady: boolean
  parts: PartInfo[]
  visibility: ResolvedPartVisibility
  staffNotation: StaffNotation
  setChosenPreset: (presetName: string | null) => void
  handlePartToggle: (abbreviation: string, enabled: boolean) => void
  handleSoloToggle: (abbreviation: string, soloed: boolean) => void
  handleSourceChange: (value: string) => void
  handlePartPresetChange: (value: string) => void
  hasLocalPartPreset: boolean
  setDisabledParts: (parts: Set<string>) => void
  setSoloedParts: (parts: Set<string>) => void
}

/** Part controls use browser toggles in Default and edit the active preset
 * in editable files. In read-only files, bulk actions create a local preset
 * copy that subsequent part controls can edit for the current session. */
export function usePresetMenu({
  source,
  readOnly,
  wasmReady,
  parts,
  visibility,
  staffNotation,
  setChosenPreset,
  handlePartToggle,
  handleSoloToggle,
  handleSourceChange,
  handlePartPresetChange,
  hasLocalPartPreset,
  setDisabledParts,
  setSoloedParts,
}: PresetMenuInputs) {
  const presets = useMemo<PresetSummary[]>(
    () => (wasmReady ? poentaroWasm().listPresets(source) : []),
    [wasmReady, source],
  )
  const presetInForce = visibility.presetName ?? null
  const abbreviations = useMemo(
    () => parts.map(R.prop('abbreviation')),
    [parts],
  )

  const handlePartPillToggle = useCallback(
    (abbreviation: string, enabled: boolean) => {
      if (presetInForce == null || (readOnly && !hasLocalPartPreset)) {
        handlePartToggle(abbreviation, enabled)
        return
      }
      // A part hidden in this browser before the preset was chosen stays
      // off until shown again, so showing it also clears that.
      if (enabled) handlePartToggle(abbreviation, true)
      handlePartPresetChange(
        poentaroWasm().setPresetPartShown(
          source,
          presetInForce,
          abbreviations,
          { abbreviation, shown: enabled },
        ),
      )
    },
    [
      presetInForce,
      readOnly,
      source,
      abbreviations,
      handlePartToggle,
      handlePartPresetChange,
      hasLocalPartPreset,
    ],
  )

  const handlePartSelectOnly = (abbreviation: string) => {
    if (presetInForce == null || readOnly) {
      for (const part of parts) {
        handlePartToggle(part.abbreviation, part.abbreviation === abbreviation)
      }
      return
    }

    handlePartToggle(abbreviation, true)
    handleSourceChange(
      poentaroWasm().updatePresetField(source, presetInForce, {
        tag: 'visible-parts',
        val: [abbreviation],
      }),
    )
  }

  const handleSoloPillToggle = useCallback(
    (abbreviation: string, soloed: boolean) => {
      if (presetInForce == null || (readOnly && !hasLocalPartPreset)) {
        handleSoloToggle(abbreviation, soloed)
        return
      }
      // A part soloed in this browser before the preset was chosen stays
      // soloed until unsoloed again, so unsoloing it also clears that.
      if (!soloed) handleSoloToggle(abbreviation, false)
      handlePartPresetChange(
        poentaroWasm().setPresetPartSoloed(
          source,
          presetInForce,
          abbreviations,
          { abbreviation, soloed },
        ),
      )
    },
    [
      presetInForce,
      readOnly,
      source,
      abbreviations,
      handleSoloToggle,
      handlePartPresetChange,
      hasLocalPartPreset,
    ],
  )

  function handleAllPartsToggle(shown: boolean) {
    if (presetInForce == null || shown) {
      setDisabledParts(new Set(shown ? [] : abbreviations))
    }
    if (presetInForce != null) {
      handlePartPresetChange(
        poentaroWasm().updatePresetField(source, presetInForce, {
          tag: 'visible-parts',
          val: shown ? abbreviations : [],
        }),
      )
    }
  }

  function handleAllSoloToggle(soloed: boolean) {
    if (presetInForce == null || !soloed) {
      setSoloedParts(new Set(soloed ? abbreviations : []))
    }
    if (presetInForce != null) {
      handlePartPresetChange(
        poentaroWasm().updatePresetField(source, presetInForce, {
          tag: 'soloed-parts',
          val: soloed ? abbreviations : [],
        }),
      )
    }
  }

  const { setNotation } = staffNotation
  const handleNotationChange = useCallback(
    (notation: Notation) => {
      if (presetInForce == null || readOnly) {
        setNotation(notation)
        return
      }
      handleSourceChange(
        poentaroWasm().updatePresetField(source, presetInForce, {
          tag: 'notation',
          val: notation,
        }),
      )
    },
    [presetInForce, readOnly, source, setNotation, handleSourceChange],
  )

  const presetMenuProps: PresetMenuProps = {
    alwaysShow: readOnly,
    presets,
    presetInForce,
    onChoose: setChosenPreset,
    nameError: (name) => poentaroWasm().newPresetNameError(source, name),
    onCreatePreset: readOnly
      ? undefined
      : (name) => {
          const hidden = new Set(visibility.hiddenParts)
          handleSourceChange(
            poentaroWasm().addPresetSection(source, {
              name,
              visibleParts: parts
                .map((part) => part.abbreviation)
                .filter((abbreviation) => !hidden.has(abbreviation)),
              soloedParts: visibility.soloedParts,
              notation: staffNotation.notation,
            }),
          )
          setChosenPreset(name)
        },
  }

  return {
    handlePartPillToggle,
    handlePartSelectOnly,
    handleSoloPillToggle,
    handleAllPartsToggle,
    handleAllSoloToggle,
    presetMenuProps,
    staffNotation: { ...staffNotation, setNotation: handleNotationChange },
  }
}
