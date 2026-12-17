//! `src/generated.rs` is written from `poentaro.schema.anyx`. Run with
//! `UPDATE_GENERATED=1` (`just generate-config`) to write it again.

const SCHEMA_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/poentaro.schema.anyx");
const GENERATED_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated.rs");

#[test]
fn the_types_are_generated_from_the_schema() {
    let schema = std::fs::read_to_string(SCHEMA_PATH).expect("the schema is readable");
    let expected = generate(&schema);
    if std::env::var_os("UPDATE_GENERATED").is_some() {
        std::fs::write(GENERATED_PATH, &expected).expect("generated.rs is writable");
    }
    let committed = std::fs::read_to_string(GENERATED_PATH).expect("generated.rs is readable");
    assert!(
        committed == expected,
        "src/generated.rs is not what poentaro.schema.anyx generates; run `just generate-config`"
    );
}

/// As `anyx-core-generate poentaro.schema.anyx --rust-config` prints it.
fn generate(source: &str) -> String {
    let file = "poentaro.schema.anyx";
    let schema = anyx_core_generate::load(source, file).expect("the schema checks");
    let files = vec![(file.to_owned(), source.to_owned())];
    anyx_core_generate::rust_config(&schema, file, &files).expect("the schema has Rust types")
}
