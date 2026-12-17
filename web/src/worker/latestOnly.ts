export interface LatestOnly<Request> {
  request: (request: Request) => void
  rerunLatest: () => void
}

/** Wraps a handler so that, of the requests that arrive before it gets a
 * turn, only the newest one runs.
 *
 * A worker runs one message at a time, so while it renders, the next
 * requests wait in its queue. Each request only records itself here; the
 * handler runs on a later task, by which time the requests queued behind it
 * have replaced it. Every caller only wants the newest result (older ids
 * are ignored on arrival), so the skipped ones are never answered. The
 * newest request always runs: one that lands after the turn is taken
 * schedules a turn of its own.
 *
 * `rerunLatest` runs the newest finished request again, for when something
 * besides the request has changed its result. A request already waiting will
 * see that change itself, so then it does nothing. */
export function latestOnly<Request>(
  run: (request: Request) => void | Promise<void>,
): LatestOnly<Request> {
  let pending: { request: Request } | null = null
  let latest: { request: Request } | null = null
  const request = (request: Request) => {
    const turnScheduled = pending !== null
    pending = { request }
    if (turnScheduled) return
    setTimeout(() => {
      const next = pending
      pending = null
      latest = next
      if (next) void run(next.request)
    }, 0)
  }
  const rerunLatest = () => {
    if (!pending && latest) request(latest.request)
  }
  return { request, rerunLatest }
}
