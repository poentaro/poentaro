/** A short tap of haptic feedback, where the device can give one. Call it
 * from inside a user gesture (a click handler): browsers ignore it
 * otherwise.
 *
 * Android browsers have `navigator.vibrate`. iOS Safari has no vibration
 * API, but since iOS 18 it taps when a switch checkbox is toggled, so on
 * iOS this toggles a hidden one through its label. Desktops do neither, so
 * it does nothing there. */
export function hapticTap() {
  if (typeof navigator.vibrate === 'function') {
    navigator.vibrate(10)
    return
  }
  iosSwitchLabel()?.click()
}

let switchLabel: HTMLLabelElement | null = null

function iosSwitchLabel(): HTMLLabelElement | null {
  if (switchLabel?.isConnected) return switchLabel
  const label = document.createElement('label')
  label.setAttribute('aria-hidden', 'true')
  label.style.cssText =
    'position:fixed;width:1px;height:1px;overflow:hidden;opacity:0;pointer-events:none;'
  const input = document.createElement('input')
  input.type = 'checkbox'
  input.tabIndex = -1
  // Safari's switch control is what taps; other browsers ignore it.
  input.setAttribute('switch', '')
  label.append(input)
  document.body.append(label)
  switchLabel = label
  return label
}
