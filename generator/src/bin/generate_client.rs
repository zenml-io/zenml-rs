//! Generates the zenml_client sources (`src/`) from the OpenAPI specs.
//!
//!   cargo run --manifest-path generator/Cargo.toml --bin generate_client
//!   cargo run --manifest-path generator/Cargo.toml --bin generate_client -- --skip-generate

fn main() {
    generator::exit_on_error(generator::run_client_generator());
}
