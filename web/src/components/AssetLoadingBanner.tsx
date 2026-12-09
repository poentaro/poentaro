import * as Progress from '@radix-ui/react-progress'
import type { AssetStatus } from '../hooks/useAssetLoader'

const indeterminateStyle = `
@keyframes indeterminate-slide {
  0%   { transform: translateX(-100%); }
  100% { transform: translateX(400%); }
}
[data-state="indeterminate"] .progress-indicator {
  width: 30%;
  animation: indeterminate-slide 1.4s ease-in-out infinite;
}
`

interface AssetLoadingBannerProps {
  soundfontStatus: AssetStatus
  soundfontLoadedBytes: number
  soundfontTotalBytes: number
  fontsStatus: AssetStatus
  fontsLoadedBytes: number
  fontsTotalBytes: number
  wasmStatus: AssetStatus
  wasmLoadedBytes: number
  wasmTotalBytes: number
}

export function AssetLoadingBanner({
  soundfontStatus,
  soundfontLoadedBytes,
  soundfontTotalBytes,
  fontsStatus,
  fontsLoadedBytes,
  fontsTotalBytes,
  wasmStatus,
  wasmLoadedBytes,
  wasmTotalBytes,
}: AssetLoadingBannerProps) {
  const assets = [
    {
      name: 'Soundfont (choir audio)',
      status: soundfontStatus,
      loaded: soundfontLoadedBytes,
      total: soundfontTotalBytes,
    },
    {
      name: 'Fonts (PDF export)',
      status: fontsStatus,
      loaded: fontsLoadedBytes,
      total: fontsTotalBytes,
    },
    {
      name: 'WebAssembly module',
      status: wasmStatus,
      loaded: wasmLoadedBytes,
      total: wasmTotalBytes,
    },
  ]
  if (assets.every((asset) => asset.status === 'ready')) return null

  const failed = assets.filter((asset) => asset.status === 'error')
  const total = assets.reduce((sum, asset) => sum + asset.total, 0)
  const loaded = assets.reduce((sum, asset) => sum + asset.loaded, 0)
  const percent =
    failed.length > 0 || assets.some((asset) => asset.total <= 0)
      ? null
      : Math.min(100, Math.round((loaded / total) * 100))

  return (
    <>
      <style>{indeterminateStyle}</style>
      <div
        data-testid="asset-loading-banner"
        style={{
          flexShrink: 0,
          background: '#1e1e2e',
          borderBottom: '1px solid #313244',
          padding: '0.4rem 1rem',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '0.75rem' }}>
          <span
            style={{ minWidth: '10rem', fontSize: '0.85rem', color: '#cdd6f4' }}
          >
            Loading assets
          </span>
          <Progress.Root
            aria-label="Loading assets"
            value={percent}
            style={{
              flex: 1,
              height: '8px',
              background: '#313244',
              borderRadius: '4px',
              overflow: 'hidden',
            }}
          >
            <Progress.Indicator
              className={failed.length ? undefined : 'progress-indicator'}
              style={{
                height: '100%',
                width: failed.length ? '100%' : undefined,
                background: failed.length ? '#f38ba8' : '#89b4fa',
                borderRadius: '4px',
                transition:
                  percent !== null ? 'transform 100ms ease' : undefined,
                transform:
                  percent !== null
                    ? `translateX(-${100 - percent}%)`
                    : undefined,
              }}
            />
          </Progress.Root>
          <span
            style={{
              fontSize: '0.8rem',
              minWidth: '3rem',
              color: '#a6adc8',
              textAlign: 'right',
            }}
          >
            {failed.length ? 'Error' : percent !== null ? `${percent}%` : '…'}
          </span>
        </div>
        {failed.length > 0 && (
          <div role="alert" style={{ color: '#f38ba8', fontSize: '0.8rem' }}>
            Failed to load: {failed.map((asset) => asset.name).join(', ')}
          </div>
        )}
      </div>
    </>
  )
}
