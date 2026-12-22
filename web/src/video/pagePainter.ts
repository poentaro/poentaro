import { hasPreviewStyleFaces, previewFontFamilyCss } from '../fontRoles'
import type {
  SvgDocument,
  SvgTextKind,
  SvgTextWithTspansKind,
  SvgVariant,
} from '../poentaroWasm'

type Context = OffscreenCanvasRenderingContext2D

interface TextStyle {
  family: SvgTextKind['font']
  size: number
  bold: boolean
  italic: boolean
  /** Whether a font with a single face may be slanted or thickened. */
  synthesizes: boolean
}

function fontOf(style: TextStyle): string {
  const styled = style.synthesizes || hasPreviewStyleFaces(style.family)
  return [
    style.italic && styled ? 'italic' : '',
    style.bold && styled ? 'bold' : '',
    `${style.size}px`,
    previewFontFamilyCss(style.family),
  ].join(' ')
}

/** Canvas's own `middle` baseline centres on the em box, SVG's on half the
 * x-height. */
function setBaseline(
  context: Context,
  baseline: SvgTextKind['baseline'],
): number {
  if (baseline !== 'middle') {
    context.textBaseline = baseline
    return 0
  }
  context.textBaseline = 'alphabetic'
  return context.measureText('x').actualBoundingBoxAscent / 2
}

function paintText(
  context: Context,
  kind: SvgTextKind,
  variant: SvgVariant | undefined,
  x: number,
  y: number,
) {
  context.font = fontOf({
    family: kind.font,
    size: kind.fontSize,
    bold: kind.weight !== 'normal',
    italic: kind.italic,
    synthesizes: variant === 'dynamic-level',
  })
  context.textAlign = kind.anchor === 'middle' ? 'center' : kind.anchor
  context.fillText(kind.content, x, y + setBaseline(context, kind.baseline))
}

function paintSpans(
  context: Context,
  kind: SvgTextWithTspansKind,
  x: number,
  y: number,
) {
  const spans = kind.spans.map((span) => {
    const font = fontOf({
      family: kind.font,
      size: span.fontSize ?? kind.fontSize,
      bold: span.bold,
      italic: span.italic,
      synthesizes: false,
    })
    context.font = font
    return { ...span, font, width: context.measureText(span.content).width }
  })
  const width = spans.reduce((total, span) => total + span.width, 0)
  const before =
    kind.anchor === 'middle' ? width / 2 : kind.anchor === 'end' ? width : 0
  let left = x - before
  context.textAlign = 'left'
  for (const span of spans) {
    context.font = span.font
    context.fillText(
      span.content,
      left,
      y + setBaseline(context, kind.baseline),
    )
    left += span.width
  }
}

function paintElement(context: Context, page: SvgDocument, index: number) {
  const element = page.elements[index]
  if (!element) return
  const { x, y } = element
  const { tag, val: kind } = element.kind
  context.fillStyle = 'black'
  context.strokeStyle = 'black'
  switch (tag) {
    case 'text':
      paintText(context, kind, element.variantTag, x, y)
      return
    case 'text-with-tspans':
      paintSpans(context, kind, x, y)
      return
    case 'line':
      context.lineWidth = kind.strokeWidth
      context.beginPath()
      context.moveTo(x, y)
      context.lineTo(kind.x2, kind.y2)
      context.stroke()
      return
    case 'dotted-line':
      context.save()
      context.strokeStyle = kind.color
      context.lineWidth = kind.dotDiameter
      context.lineCap = 'round'
      context.setLineDash([0, kind.spacing])
      context.beginPath()
      context.moveTo(x, y)
      context.lineTo(x + kind.width, y)
      context.stroke()
      context.restore()
      return
    case 'circle':
      context.beginPath()
      context.arc(x, y, kind.r, 0, 2 * Math.PI)
      context.fill()
      return
    case 'ring-circle':
      context.lineWidth = kind.strokeWidth
      context.beginPath()
      context.arc(x, y, kind.r, 0, 2 * Math.PI)
      context.stroke()
      return
    case 'rounded-bar':
      context.beginPath()
      context.roundRect(x, y, kind.width, kind.height, kind.height / 2)
      context.fill()
      return
    case 'filled-outline':
      context.save()
      context.translate(x, y)
      context.scale(kind.scale, kind.scale)
      context.fill(new Path2D(kind.path))
      context.restore()
      return
    case 'path':
      context.lineWidth = kind.strokeWidth
      context.beginPath()
      context.moveTo(x, y)
      context.quadraticCurveTo(
        kind.controlX,
        kind.controlY,
        kind.endX,
        kind.endY,
      )
      context.stroke()
      return
    case 'filled-rect':
      context.fillStyle = kind.fill
      context.fillRect(x, y, kind.width, kind.height)
      return
    case 'transparent-rect':
      if (kind.role !== 'section-label-background') return
      context.lineWidth = 1
      context.beginPath()
      context.roundRect(x, y, kind.width, kind.height, 2)
      context.stroke()
      return
    case 'group':
      for (const child of kind.childIndices) paintElement(context, page, child)
      return
    // The editor's own marks, which a video leaves out.
    case 'rect':
    case 'error-rect':
    case 'playback-cursor-rect':
      return
    default:
      tag satisfies never
  }
}

/** Draws `page` as the preview shows it, in page points. */
export function paintPage(context: Context, page: SvgDocument) {
  for (const index of page.rootElementIndices)
    paintElement(context, page, index)
}
