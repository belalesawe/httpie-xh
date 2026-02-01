pub mod colors;
pub mod writer;

pub use colors::{validate_output_file_colors, ColorMode, PrettyMode};
pub use writer::OutputWriter;
