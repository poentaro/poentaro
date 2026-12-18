//! A score as an anyx config file. `poentaro.schema.anyx` is the schema,
//! `generated.rs` the types and the reader anyx writes from it (`just
//! generate-config` writes it again), and [`convert`] turns a `.poentaro`
//! document into one.

mod comments;
mod convert;
mod general_midi;
#[rustfmt::skip]
#[allow(dead_code, clippy::enum_variant_names, clippy::large_enum_variant)]
mod generated;

pub use anyx::Span;
pub use anyx_config::{Place, Problem, Written};
pub use convert::{convert, NotConverted};
pub use general_midi::{drum_number, program_number};
pub use generated::*;
