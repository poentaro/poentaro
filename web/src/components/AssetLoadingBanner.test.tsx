import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { AssetLoadingBanner } from './AssetLoadingBanner'

const loading = {
  soundfontStatus: 'loading' as const,
  soundfontLoadedBytes: 50,
  soundfontTotalBytes: 100,
  fontsStatus: 'ready' as const,
  fontsLoadedBytes: 50,
  fontsTotalBytes: 50,
  wasmStatus: 'ready' as const,
  wasmLoadedBytes: 50,
  wasmTotalBytes: 50,
}

describe('AssetLoadingBanner', () => {
  it('combines the byte counts into one progress bar', () => {
    const html = renderToStaticMarkup(<AssetLoadingBanner {...loading} />)
    expect(html.match(/role="progressbar"/g)).toHaveLength(1)
    expect(html).toContain('aria-valuenow="75"')
  })
  it('is indeterminate when an asset size is unknown', () => {
    const html = renderToStaticMarkup(
      <AssetLoadingBanner {...loading} soundfontTotalBytes={0} />,
    )
    expect(html).not.toContain('aria-valuenow')
  })
  it('identifies failures and hides when everything is ready', () => {
    const error = renderToStaticMarkup(
      <AssetLoadingBanner {...loading} soundfontStatus="error" />,
    )
    expect(error).toContain('Failed to load: Soundfont (choir audio)')
    expect(
      renderToStaticMarkup(
        <AssetLoadingBanner {...loading} soundfontStatus="ready" />,
      ),
    ).toBe('')
  })
})
