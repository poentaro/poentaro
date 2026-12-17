/** What a video export is busy with, in the order it happens. `singing` only
 * happens when the score has singing parts. */
export type VideoStage = 'singing' | 'sound' | 'frames' | 'finishing'

/** Only the `frames` stage can tell how far it is: `madeS` of the video's
 * `totalS` seconds. */
export type VideoProgress =
  | { stage: Exclude<VideoStage, 'frames'> }
  | { stage: 'frames'; madeS: number; totalS: number }
