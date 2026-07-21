# Rust API client for ZenML

A client for interacting with the pro version of ZenML


## Getting Started
The following is an example of how to login and run a snapshot pipeline that has already been set up.

```rust
use std::env;
use zenml_client::workspace::models as workspace_models;
use zenml_client::ZenMLProClient;

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut zenml_client = ZenMLProClient::new(env::var("ZENML_API_KEY")?);
    zenml_client.login().await?;
    let workspace_client = zenml_client
        .workspace_login("<WORKSPACE_URL>".to_string())
        .await?;
    let run_configuration = workspace_models::PipelineRunConfiguration::new();
    let request = workspace_models::PipelineSnapshotRunRequest {
        run_configuration: Some(Some(Box::new(run_configuration))),
        step_run: None,
    };
    let run = workspace_client
        .create_snapshot_run("<SNAPSHOT_ID>", request)
        .await?;
    println!("started pipeline run {}", run.id);
    Ok(())
}
```

## Regenerating the client

Everything under `src/` is generated from the OpenAPI specs at the repo root
(`zenml-workspace.json` and `zenml.json`) by the standalone crate in
`generator/`. To regenerate after updating a spec:

```bash
cargo run --manifest-path generator/Cargo.toml --bin generate_client
```

To re-run only the post-processing, reusing the raw dumps in `generated/`:

```bash
cargo run --manifest-path generator/Cargo.toml --bin generate_client -- --skip-generate
```

### Smoke tests

A second generator emits read-only integration tests (`tests/`) — one test per
GET route, calling the live instance configured via environment variables:

```bash
cargo run --manifest-path generator/Cargo.toml --bin generate_tests
```

Run them with the test instance's credentials. Missing or empty variables
fail the affected tests with a message naming the variable:

```bash
export ZENML_TEST_API_KEY=...        # ZenML Pro API key (all tests)
export ZENML_TEST_WORKSPACE_URL=...  # workspace server URL (all tests)
export ZENML_TEST_ADMIN_URL=...      # optional: admin base-path override
export ZENML_TEST_PIPELINE_ID=...    # per-resource IDs, needed by the
                                     # get_* tests that read that resource
cargo test
```

The full `ZENML_TEST_*` variable list — including which tests need which
per-resource ID — is generated into
[`tests/read_smoke/README.md`](tests/read_smoke/README.md).

The suite is a single test binary (`tests/read_smoke/`), so login happens
exactly once per run regardless of test count (a failed login is cached and
fails the rest without re-hitting the auth endpoint). API calls are
automatically spaced 100ms apart to stay under server rate limits — tune with
`ZENML_TEST_SPACING_MS`.

### Prerequisites

| Tool | Why | macOS | Debian/Ubuntu |
| --- | --- | --- | --- |
| Rust toolchain (`cargo`, `rustfmt`) | Builds the generator and formats its output | `curl https://sh.rustup.rs -sSf \| sh` (rustfmt ships with rustup) | same |
| Node.js / `npx` | The generator shells out to `npx -y @openapitools/openapi-generator-cli` | `brew install node` | `sudo apt install nodejs npm` |
| Java 11+ (JDK) | The OpenAPI generator itself is a Java jar run by the npx wrapper | `brew install temurin` | `sudo apt install default-jre` |

The generator runs npx with the repo root as working directory, so
`openapitools.json` at the repo root is picked up and pins the
openapi-generator version (currently 7.23.0) — keep that file where it is.

Verify with:

```bash
cargo --version && rustfmt --version && npx --version && java -version
```

Do not edit `src/` or `generated/` by hand — changes belong in
`generator/src/main.rs`.

### Api Reference
https://cloudapi.zenml.io/openapi.json



