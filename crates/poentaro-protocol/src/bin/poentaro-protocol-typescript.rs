//! Writes each audience's generated TypeScript client into the folder given
//! as the only argument, as `<audience>.ts`. The web app runs it before it
//! builds (`build:protocol` in `web/package.json`).

const CLIENTS: [(&str, &str); 3] = [
    ("app", include_str!(concat!(env!("OUT_DIR"), "/app.ts"))),
    (
        "public",
        include_str!(concat!(env!("OUT_DIR"), "/public.ts")),
    ),
    ("test", include_str!(concat!(env!("OUT_DIR"), "/test.ts"))),
];

fn main() {
    let folder = std::env::args_os()
        .nth(1)
        .expect("usage: poentaro-protocol-typescript <folder>");
    let folder = std::path::Path::new(&folder);
    std::fs::create_dir_all(folder).expect("the folder can be made");
    for (audience, client) in CLIENTS {
        write_if_changed(&folder.join(format!("{audience}.ts")), client)
            .unwrap_or_else(|error| panic!("{audience}.ts: {error}"));
    }
}

/// Writes `contents` to `path` only when they differ from what is there,
/// and then whole, by renaming a finished temporary file over it, so a
/// running Vite dev server never sees the client missing or half-written.
fn write_if_changed(path: &std::path::Path, contents: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|current| current == contents) {
        return Ok(());
    }
    let temporary = path.with_extension("ts.tmp");
    std::fs::write(&temporary, contents)?;
    std::fs::rename(&temporary, path)
}
