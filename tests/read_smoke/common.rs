//! Generated shared helpers for the read-only smoke tests.
//! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests
#![allow(dead_code)]

use std::future::Future;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::OnceCell;
use zenml_client::{ZenMLAdminClient, ZenMLProClient, ZenMLWorkspaceClient};

/// One runtime for the whole suite: the logged-in HTTP client always runs on
/// a live reactor, no matter which test uses it.
static RUNTIME: LazyLock<tokio::runtime::Runtime> =
    LazyLock::new(|| tokio::runtime::Runtime::new().expect("failed to build test runtime"));

/// Entry point every generated test goes through.
pub fn run<F: Future>(future: F) -> F::Output {
    RUNTIME.block_on(future)
}

static NEXT_SLOT: Mutex<Option<Instant>> = Mutex::new(None);

/// Space API calls out (default 100ms, override with `ZENML_TEST_SPACING_MS`)
/// so the suite stays under the server's rate limits even with parallel test
/// threads. Called after the skip gates, so skipped tests never wait.
pub async fn throttle() {
    let spacing = Duration::from_millis(
        env("ZENML_TEST_SPACING_MS")
            .and_then(|v| v.parse().ok())
            .unwrap_or(100),
    );
    let wait = {
        let mut next = NEXT_SLOT.lock().unwrap();
        let now = Instant::now();
        let start = next.map_or(now, |n| n.max(now));
        *next = Some(start + spacing);
        start - now
    };
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
}

pub struct TestContext {
    pub workspace: ZenMLWorkspaceClient,
    pub admin: ZenMLAdminClient,
}

static CONTEXT: OnceCell<Result<TestContext, String>> = OnceCell::const_new();

/// Logs in once per suite using `ZENML_TEST_API_KEY` and
/// `ZENML_TEST_WORKSPACE_URL` (plus the optional `ZENML_TEST_ADMIN_URL`
/// base-path override). Panics — failing the test — when a variable is
/// missing or login fails; a login failure is cached so the auth endpoint is
/// only hit once per run.
pub async fn context() -> &'static TestContext {
    let result = CONTEXT
        .get_or_init(|| async {
            let api_key = require("ZENML_TEST_API_KEY");
            let workspace_url = require("ZENML_TEST_WORKSPACE_URL");
            let mut pro = ZenMLProClient::new(api_key);
            if let Some(admin_url) = env("ZENML_TEST_ADMIN_URL") {
                pro = pro.with_base_path(admin_url);
            }
            if let Err(e) = pro.login().await {
                return Err(format!("admin login failed: {e:?}"));
            }
            match pro.workspace_login(workspace_url).await {
                Ok(workspace) => Ok(TestContext {
                    workspace,
                    admin: pro.admin_client(),
                }),
                Err(e) => Err(format!("workspace login failed: {e:?}")),
            }
        })
        .await;
    match result {
        Ok(ctx) => ctx,
        Err(e) => panic!("{e}"),
    }
}

pub fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Read a required env variable, failing the test with a clear message if it
/// is unset or empty.
pub fn require(name: &str) -> String {
    env(name).unwrap_or_else(|| panic!("required env variable {name} is not set"))
}
