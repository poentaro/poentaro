const isApplePlatform = /^(Mac|iPhone|iPad|iPod)/.test(navigator.platform)

export const shortcutModifierLabel = isApplePlatform ? 'Cmd' : 'Ctrl'

export const shortcutLabel = isApplePlatform ? '⌘↵' : 'Ctrl+↵'

export const playFromCurrentMeasureShortcutLabel = isApplePlatform
  ? '⇧⌘↵'
  : 'Ctrl+Shift+↵'
