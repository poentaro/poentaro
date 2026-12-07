/** Wraps a handler so that, of the requests that arrive before it gets a
 * turn, only the newest one runs.
 *
 * A worker runs one message at a time, so while it renders, the next
 * requests wait in its queue. Each request only records itself here; the
 * handler runs on a later task, by which time the requests queued behind it
 * have replaced it. Every caller only wants the newest result (older ids
 * are ignored on arrival), so the skipped ones are never answered. The
 * newest request always runs: one that lands after the turn is taken
 * schedules a turn of its own. */
export function latestOnly<Request>(
  run: (request: Request) => void | Promise<void>,
): (request: Request) => void {
  let pending: { request: Request } | null = null
  return (request) => {
    const turnScheduled = pending !== null
    pending = { request }
    if (turnScheduled) return
    setTimeout(() => {
      const next = pending
      pending = null
      if (next) void run(next.request)
    }, 0)
  }
}
