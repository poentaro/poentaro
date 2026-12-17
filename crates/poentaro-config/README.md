# poentaro-config

A trial: a score written as an [anyx config](https://github.com/wongjiahau/anyx/tree/feat/dependent-core-grammar/config)
file, checked by a schema, instead of through a grammar of its own. Nothing
in the app uses it.

- `poentaro.schema.anyx`: what a score may hold, and the rules between its
  parts, such as that the sequence names only declared parts.
- `src/generated.rs`: the Rust types and `read`, written from the schema by
  `just generate-config`.
- `src/convert/`: turns a `.poentaro` document into a config file, with its
  comments. `cargo run -p poentaro-config -- FILE.poentaro` prints it.
- `src/parser/config/` in the main crate reads the generated types into the
  `ReadDocument` the rest of Poentaro takes. Only its tests use it.

## What the trial found

- **The results are the same.** Every score in the repository but one, and
  one that uses every setting, reads to the same document both ways, with
  each note found at its own text.
- **A mistake hides the whole score.** This blocks adopting it. Today's
  reader skips a part it can't read and renders the rest, so a typo doesn't
  blank the preview. A config file with a problem has no value at all. The
  remaining score, `彌勒淨土鄉.poentaro`, shows it: one part is missing, and
  nothing of its config is read.
- **The editor's forms have no writer.** `source_edit` changes one field and
  leaves the rest of the file as it is. The config side generates a reader
  only.
- **"Left out" is read from a value's place.** A `follow` part without an
  octave takes its target's, unlike `octave 0`, and a preset may blank a
  title with `""`. The schema's defaults, `0` and `""`, can't tell these
  apart, so the reader asks whether the file writes the field.
- **It is fast enough to check on each edit, but not small.** In
  WebAssembly, size-optimized, under Node on a Mac laptop:

  | | today's grammar | config |
  |---|---|---|
  | code, gzipped | 88 KB | 666 KB |
  | first read | 0.3 to 4 ms | about 90 to 130 ms |
  | each later read | about 0.2 ms | about 7 ms, 17 ms for a 10 KB score |

## Moving saved scores, if it is adopted

Scores are saved in the database, in browsers, and in files people keep. The
old reader therefore stays after the move, to open what wasn't converted.

1. Ship a release that reads both forms and still writes today's. A config
   file's first word doesn't tell the two apart, since both start with
   `metadata` or `parts`, so decide how a file says which it is first.
2. Convert the database as `scripts/migrate-comments-d1.py` did the comments,
   with `convert` in place of `migrate_comments`: each rewritten file also
   gets its `file_versions` row with the patch back, both only if its
   `revision` is unchanged, so a save made meanwhile wins and a re-run picks
   the file up.
3. Write a file only when its config reads to the same document as the
   original, the comparison `compare_tests.rs` makes. Hold back the rest,
   and those `convert` refuses because they have a mistake: the app keeps
   opening them in today's form.
4. Convert a score in a browser, or opened from a file, when it is next
   saved. Old versions in History stay as they are, and are converted when
   restored.
5. Write the new form only, once no held files are left in the database.
