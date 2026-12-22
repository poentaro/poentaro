/** How the Play button and the Export menu name a written measure range. */
export function measureLabel(range: { start: number; end: number }): string {
  if (range.start === range.end) {
    return `Measure ${range.start + 1}`
  }
  return `Measures ${range.start + 1}–${range.end + 1}`
}
