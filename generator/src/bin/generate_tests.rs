//! Generates the read-only smoke tests (`tests/`) for every GET route,
//! driven by ZENML_TEST_* environment variables at test time.
//!
//!   cargo run --manifest-path generator/Cargo.toml --bin generate_tests

fn main() {
    generator::exit_on_error(generator::run_test_generator());
}
