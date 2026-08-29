//! Generator for the ZenML workspace client.
//!
//! Pipeline:
//! 1. Runs the OpenAPI generator (rust/reqwest) on each spec and dumps the
//!    raw clients into `generated/` (git-ignored). Those directories are
//!    pristine snapshots of the generator output and must never be edited.
//! 2. Copies the sources into `src/workspace/` while applying cleanups:
//!    - single-value anyOf wrapper models (e.g. `ActionId`) are rewritten from
//!      broken empty structs into `#[serde(transparent)]` structs with a
//!      `pub value: T` field,
//!    - the per-function response-handling boilerplate is replaced by the
//!      shared `execute_request(configuration, req_builder).await` helper,
//!    - deprecated routes are dropped entirely (they are aliases of the
//!      canonical routes),
//!    - every function with optional parameters gets a generated
//!      `<FnName>Options` struct so callers only pass `configuration`, the
//!      required parameters and one options struct,
//!    - module paths are rewritten so the output lives at the
//!      `crate::workspace` module (`crate::models` -> `crate::workspace::models`).
//! 3. Generates `src/client.rs` — a high-level `ZenMLWorkspaceClient` with one
//!    short-named method per route — and `src/lib.rs`.
//!
//! Everything under the root crate's `src/` is generated and will be
//! overwritten by the next run.
//!
//! Usage (from the repo root):
//!   cargo run --manifest-path generator/Cargo.toml            # full run
//!   cargo run --manifest-path generator/Cargo.toml -- --skip-generate
//!                                                             # post-processing only
//!
//! The generator lives in its own standalone crate so it always builds, even
//! when the generated `src/` tree is broken or missing.
//!
//! Requirements for the generation step: node/npx and java (the
//! openapi-generator-cli version is pinned in `openapitools.json`).

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn exit_on_error(result: Result<()>) {
    if let Err(e) = result {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}

fn repo_root() -> Result<PathBuf> {
    // This crate lives at <repo root>/generator.
    Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("generator crate has no parent directory")?
        .to_path_buf())
}

/// One OpenAPI spec and where its generated client lives.
struct SpecConfig {
    /// Spec file at the repo root.
    spec_file: &'static str,
    /// Pristine generator dump, never edited.
    raw_dir: &'static str,
    /// Module under `src/` the post-processed client is written to.
    module: &'static str,
    package_name: &'static str,
    /// High-level client struct generated in `src/client.rs`.
    client_struct: &'static str,
}

const SPECS: &[SpecConfig] = &[
    SpecConfig {
        spec_file: "zenml-workspace.json",
        raw_dir: "generated/workspace-generated",
        module: "workspace",
        package_name: "zenml_workspace",
        client_struct: "ZenMLWorkspaceClient",
    },
    SpecConfig {
        spec_file: "zenml.json",
        raw_dir: "generated/admin-generated",
        module: "admin",
        package_name: "zenml_admin",
        client_struct: "ZenMLAdminClient",
    },
];

pub fn run_client_generator() -> Result<()> {
    let skip_generate = std::env::args().any(|a| a == "--skip-generate");

    let root = repo_root()?;
    let src_dir = root.join("src");

    let mut clients = String::new();
    let mut outputs: Vec<(PathBuf, Vec<(PathBuf, String)>)> = Vec::new();
    for spec in SPECS {
        if skip_generate {
            println!(
                "==> [{}] Skipping OpenAPI generation, reusing {}",
                spec.module, spec.raw_dir
            );
        } else {
            generate_raw(&root, spec)?;
        }
        let (files, methods, _) = postprocess_spec(&root.join(spec.raw_dir), &src_dir, spec)?;
        clients.push_str(&client_impl(spec, &methods));
        outputs.push((src_dir.join(spec.module), files));
    }

    // Nothing under src/ is touched until every spec post-processed cleanly,
    // so a failed run cannot leave a half-written tree behind.
    for (module_dir, files) in outputs {
        if module_dir.exists() {
            fs::remove_dir_all(&module_dir)?;
        }
        for (path, content) in files {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, content)?;
        }
    }
    fs::write(
        src_dir.join("client.rs"),
        format!("{}{}{}", CLIENT_RS_HEADER, clients, ZENML_PRO_CLIENT),
    )?;
    fs::write(src_dir.join("lib.rs"), LIB_RS)?;

    let mut generated = vec![src_dir.join("client.rs"), src_dir.join("lib.rs")];
    for spec in SPECS {
        collect_rs_files(&src_dir.join(spec.module), &mut generated)?;
    }
    rustfmt_files(&generated)?;

    println!("==> Done.");
    for spec in SPECS {
        println!(
            "    {} -> {}/ -> src/{}/",
            spec.spec_file, spec.raw_dir, spec.module
        );
    }
    Ok(())
}

/// Generate the read-only smoke tests: one `#[tokio::test]` per GET route,
/// calling the high-level clients against a live instance configured through
/// `ZENML_TEST_*` environment variables. Tests fail loudly when a needed
/// variable is unset. Reuses the client generator's post-processing (on the
/// raw dumps in `generated/`), so route metadata and method names never drift.
pub fn run_test_generator() -> Result<()> {
    let root = repo_root()?;
    let src_dir = root.join("src");
    let tests_dir = root.join("tests");

    // Everything lands in a single test binary (tests/read_smoke/main.rs +
    // submodules) so the whole suite performs exactly one login, no matter
    // how many tests run.
    let suite_dir = tests_dir.join("read_smoke");
    let mut staged: Vec<(PathBuf, String)> = Vec::new();
    // env variable -> tests that require it
    let mut env_vars: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut main_rs = String::from(
        "//! Generated read-only smoke tests. One binary for the whole suite so\n\
         //! login happens exactly once (see `common::context`).\n\
         //!\n\
         //! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests\n\n\
         // Options literals are generated with a trailing `..Default::default()`\n\
         // whether or not any field is left unset.\n\
         #![allow(clippy::needless_update)]\n\n\
         mod common;\n",
    );
    for spec in SPECS {
        let raw_dir = root.join(spec.raw_dir);
        if !raw_dir.exists() {
            return Err(format!(
                "{} not found — run the client generator first",
                raw_dir.display()
            )
            .into());
        }
        let (_files, methods, wrappers) = postprocess_spec(&raw_dir, &src_dir, spec)?;
        let (text, emitted, skipped) = test_file(spec, &methods, &wrappers, &mut env_vars);
        println!(
            "==> [{}] {} read-only tests generated ({} GET routes skipped: non-string required params)",
            spec.module, emitted, skipped
        );
        main_rs.push_str(&format!("mod {}_read;\n", spec.module));
        staged.push((suite_dir.join(format!("{}_read.rs", spec.module)), text));
    }
    staged.push((suite_dir.join("main.rs"), main_rs));
    staged.push((suite_dir.join("common.rs"), COMMON_RS.to_string()));
    staged.push((suite_dir.join("README.md"), tests_readme(&env_vars)));

    if suite_dir.exists() {
        fs::remove_dir_all(&suite_dir)?;
    }
    let mut rs_paths = Vec::new();
    for (path, content) in &staged {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)?;
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            rs_paths.push(path.clone());
        }
    }
    rustfmt_files(&rs_paths)?;

    println!(
        "==> Done. {} env variables documented in tests/read_smoke/README.md",
        env_vars.len() + 2
    );
    Ok(())
}

/// Expression assigning an env-var-backed `String` binding to an options
/// field, or `None` when the field cannot be built from a string — numbers,
/// enums (`ApiTokenType`), structs, and wrappers over non-string values all
/// lack a `new(String)` constructor.
fn option_fill_expr(
    field_ty: &str,
    binding: &str,
    module: &str,
    wrappers: &BTreeSet<String>,
) -> Option<String> {
    match field_ty {
        "Option<String>" => Some(format!("Some({})", binding)),
        ty => {
            // `Option<models::X>` single-value wrapper: build via its `new`.
            let model = ty.strip_prefix("Option<models::")?.strip_suffix('>')?;
            (wrappers.contains(model) && value_type_for(model) == "String")
                .then(|| format!("Some({}_models::{}::new({}))", module, model, binding))
        }
    }
}

/// GET routes kept in the client but excluded from the smoke tests: they are
/// not resource reads.
const TEST_EXCLUDED_ROUTES: &[&str] = &[
    // OAuth redirect callback — completing it needs a live IdP handshake.
    "oauth_openid_callback_auth_callback_get",
];

/// Per-test option overrides: methods whose options must be pinned to
/// literals instead of the generic env-var `*_id`/`*_type` fill. A listed
/// method fills exactly these options and leaves every other option unset.
fn option_overrides(method: &str) -> Option<&'static [(&'static str, &'static str)]> {
    match method {
        // The route rejects `source` combined with `logs_id`; a runner log
        // source always exists for a completed run, so query by source
        // instead of requiring a matching ZENML_TEST_LOGS_ID.
        "run_logs" => Some(&[("source", "runner")]),
        _ => None,
    }
}

/// Canonical resource for a path parameter, so flavors of the same resource
/// share one env variable: `service_account_id`, `service_account_name_or_id`
/// and `service_account_id_or_username` all accept an ID and collapse to
/// `service_account_id`. Pure-name parameters (e.g. `organization_name` for
/// name-validation routes) are left alone.
fn canonical_param(name: &str) -> String {
    if let Some(base) = name.strip_suffix("_name_or_id") {
        return format!("{}_id", base);
    }
    if let Some(base) = name.strip_suffix("_id_or_name") {
        return format!("{}_id", base);
    }
    // e.g. `service_account_id_or_username`, `device_id_or_user_code`
    if let Some((left, _)) = name.split_once("_or_") {
        if left.ends_with("_id") {
            return left.to_string();
        }
    }
    name.to_string()
}

/// `tests/read_smoke/README.md`: every env variable the suite needs.
fn tests_readme(env_vars: &BTreeMap<String, Vec<String>>) -> String {
    let mut out = String::from(
        "# Read-only smoke tests\n\n\
         Generated — do not edit by hand. Regenerate with:\n\n\
         ```bash\n\
         cargo run --manifest-path generator/Cargo.toml --bin generate_tests\n\
         ```\n\n\
         One test per GET route, run against a live ZenML Pro instance:\n\n\
         ```bash\n\
         cargo test\n\
         ```\n\n\
         A test fails with a message naming the variable if something it needs\n\
         is not set. Login happens once per run; API calls are spaced out\n\
         (default 100ms) to respect server rate limits.\n\n\
         ## Required for every test\n\n\
         | Variable | Purpose |\n\
         | --- | --- |\n\
         | `ZENML_TEST_API_KEY` | ZenML Pro API key used for the admin login |\n\
         | `ZENML_TEST_WORKSPACE_URL` | Workspace server URL for the workspace login |\n\n\
         ## Optional\n\n\
         | Variable | Purpose |\n\
         | --- | --- |\n\
         | `ZENML_TEST_ADMIN_URL` | Admin API base-path override (default `https://cloudapi.zenml.io`) |\n\
         | `ZENML_TEST_SPACING_MS` | Milliseconds between API calls (default `100`) |\n\n\
         ## Per-resource IDs\n\n\
         Each is required only by the tests listed next to it — set the ones\n\
         whose routes you want covered.\n\n\
         | Variable | Required by |\n\
         | --- | --- |\n",
    );
    for (var, tests) in env_vars {
        out.push_str(&format!("| `{}` | {} |\n", var, tests.join(", ")));
    }
    out
}

/// Emit one `tests/<module>_read.rs` file. Returns (text, emitted, skipped).
fn test_file(
    spec: &SpecConfig,
    methods: &[ClientMethod],
    wrappers: &BTreeSet<String>,
    env_vars: &mut BTreeMap<String, Vec<String>>,
) -> (String, usize, usize) {
    let mut out = format!(
        "//! Generated read-only smoke tests for the {module} API.\n\
         //!\n\
         //! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests\n\
         //! Do not edit by hand.\n\n\
         use crate::common;\n\n",
        module = spec.module
    );
    let mut emitted = 0;
    let mut skipped = 0;
    for (name, m) in assign_method_names(methods) {
        if !m.fn_name.ends_with("_get") || TEST_EXCLUDED_ROUTES.contains(&m.fn_name.as_str()) {
            continue;
        }

        // Required parameters come from ZENML_TEST_* env vars; anything we
        // cannot synthesize from a string skips the route.
        let mut param_lines = String::new();
        let mut args = Vec::new();
        let mut used_vars = Vec::new();
        let mut unsupported = false;
        for (pname, pty) in &m.required {
            if pty != "&str" {
                unsupported = true;
                break;
            }
            let plain = pname.trim_start_matches("r#");
            let var = format!("ZENML_TEST_{}", canonical_param(plain).to_uppercase());
            param_lines.push_str(&format!("    let {pname} = common::require(\"{var}\");\n"));
            args.push(format!("&{}", pname));
            used_vars.push(var);
        }
        if unsupported {
            skipped += 1;
            continue;
        }
        if let Some(options_struct) = &m.options_struct {
            // Fill options that identify data rather than filter it:
            //  - `project`, because several list routes reject requests
            //    without a project scope,
            //  - on single-resource reads, `*_id` / `*_type` options — they
            //    select what to fetch (`logs_id` on get_step_logs,
            //    `resource_type` on get_service_connector_client), whereas on
            //    list routes the same fields are just filters.
            // Other options stay unset: some routes reject mutually exclusive
            // combinations (e.g. get_step_logs' `source` with `logs_id`).
            let is_list = name.starts_with("list");
            let selects_resource =
                |p: &str| !is_list && (p.ends_with("_id") || p.ends_with("_type"));
            let overrides = option_overrides(&name);
            let mut inits: Vec<String> = Vec::new();
            for (pname, pty) in &m.optional {
                let plain = pname.trim_start_matches("r#").to_string();
                if let Some(pins) = overrides {
                    if let Some((_, value)) = pins.iter().find(|(o, _)| *o == plain) {
                        inits.push(format!("{}: Some(\"{}\".to_string())", pname, value));
                    }
                    continue;
                }
                if pname != "project" && !selects_resource(pname) {
                    continue;
                }
                let Some(expr) = option_fill_expr(pty, &plain, spec.module, wrappers) else {
                    continue; // not a string-ish option: leave it unset
                };
                let var = format!("ZENML_TEST_{}", canonical_param(&plain).to_uppercase());
                param_lines.push_str(&format!("    let {plain} = common::require(\"{var}\");\n"));
                used_vars.push(var);
                inits.push(format!("{}: {}", pname, expr));
            }
            if inits.is_empty() {
                args.push("Default::default()".to_string());
            } else {
                args.push(format!(
                    "zenml_client::{}::{} {{ {}, ..Default::default() }}",
                    spec.module,
                    options_struct,
                    inits.join(", ")
                ));
            }
        }
        for var in used_vars {
            env_vars
                .entry(var)
                .or_default()
                .push(format!("{}_read::{}", spec.module, name));
        }

        out.push_str(&format!(
            "/// Calls [`zenml_client::{client}::{name}`] ([`{fn_name}`]).\n\
             #[test]\n\
             fn {name}() {{\n\
             \x20   common::run(async {{\n\
             \x20   let ctx = common::context().await;\n\
             {param_lines}\
             \x20   common::throttle().await;\n\
             \x20   ctx.{accessor}\n\
             \x20       .{name}({args})\n\
             \x20       .await\n\
             \x20       .expect(\"{name} failed\");\n\
             \x20   }});\n\
             }}\n\n",
            client = spec.client_struct,
            fn_name = m.fn_name,
            accessor = spec.module,
            args = args.join(", "),
        ));
        emitted += 1;
    }
    // Wrapper-model option fills reference `<module>_models::`; give the file
    // the alias only when something in it does.
    let alias = format!("{}_models", spec.module);
    if out.contains(&format!("{}::", alias)) {
        out = out.replace(
            "use crate::common;\n\n",
            &format!(
                "use crate::common;\nuse zenml_client::{}::models as {};\n\n",
                spec.module, alias
            ),
        );
    }
    (out, emitted, skipped)
}

/// `tests/common/mod.rs`: one shared login per test binary.
const COMMON_RS: &str = r#"//! Generated shared helpers for the read-only smoke tests.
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
"#;

/// Step 1: dump a raw client into its `*-generated/` directory.
fn generate_raw(root: &Path, spec: &SpecConfig) -> Result<()> {
    let raw_dir = root.join(spec.raw_dir);
    println!(
        "==> [{}] Generating raw client into {}",
        spec.module,
        raw_dir.display()
    );
    if raw_dir.exists() {
        fs::remove_dir_all(&raw_dir)?;
    }
    if let Some(parent) = raw_dir.parent() {
        fs::create_dir_all(parent)?;
    }
    let status = Command::new("npx")
        .current_dir(root)
        .args([
            "-y",
            "@openapitools/openapi-generator-cli",
            "generate",
            "-i",
        ])
        .arg(root.join(spec.spec_file))
        .args(["-g", "rust", "-o"])
        .arg(&raw_dir)
        .arg(format!(
            "--additional-properties=packageName={},library=reqwest,supportAsync=true,avoidBoxedModels=true",
            spec.package_name
        ))
        .status()?;
    if !status.success() {
        return Err(format!("openapi-generator failed with {}", status).into());
    }
    Ok(())
}

/// Step 2: post-process one spec's sources for `src/<module>/`. Nothing is
/// written to disk here — the caller swaps the staged files in only after all
/// specs succeed. Returns the staged files plus the metadata for the
/// high-level client methods.
#[allow(clippy::type_complexity)]
fn postprocess_spec(
    raw_dir: &Path,
    src_dir: &Path,
    spec: &SpecConfig,
) -> Result<(Vec<(PathBuf, String)>, Vec<ClientMethod>, BTreeSet<String>)> {
    let out_dir = src_dir.join(spec.module);
    println!(
        "==> [{}] Post-processing for {}",
        spec.module,
        out_dir.display()
    );
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let final_dir = &out_dir;

    // Load raw sources.
    let raw_models = read_rs_files(&raw_dir.join("src/models"))?;
    let raw_apis = read_rs_files(&raw_dir.join("src/apis"))?;

    // `models::models::` is a generator artifact (refs with defaults); fix it
    // before any signature parsing. Deprecated routes are dropped up front so
    // that model conversion/consolidation only reflects surviving usage;
    // modules left with no functions are dropped entirely.
    let mut api_files: BTreeMap<String, String> = BTreeMap::new();
    let mut deprecated_skipped = 0;
    let mut ignored_dropped = 0;
    let mut duplicates_dropped = 0;
    let mut seen_route_fns: BTreeSet<String> = BTreeSet::new();
    for (name, text) in &raw_apis {
        if !name.ends_with("_api.rs") {
            continue;
        }
        let text = text.replace("models::models::", "models::");
        let text = dechrono(&text, "chrono::NaiveDateTime");
        let (text, ignored) = mark_ignored_routes(&text);
        ignored_dropped += ignored;
        let (text, dups) = mark_duplicate_fns(&text, &mut seen_route_fns);
        duplicates_dropped += dups;
        let (text, skipped) = strip_deprecated_fns(&text, name)?;
        deprecated_skipped += skipped - ignored - dups;
        if text.contains("pub async fn ") {
            api_files.insert(name.clone(), text);
        }
    }
    println!(
        "    {} deprecated routes skipped, {} ignored routes dropped, {} duplicate copies dropped",
        deprecated_skipped, ignored_dropped, duplicates_dropped
    );

    // Models with a broken empty struct body.
    let empty_structs = find_empty_structs(&raw_models);
    // Model names used directly as function parameter types in the APIs.
    let referenced = find_param_model_refs(api_files.values());
    // Rewrite wrappers that the APIs take as parameters. Conversion applies to
    // the whole name family (`Created`, `Created1`, ...) so that duplicates
    // become identical and can be consolidated below; other empty structs
    // (e.g. `Value`) are kept as generated.
    let referenced_families: BTreeSet<&str> = referenced.iter().map(|n| family(n)).collect();
    let to_convert: BTreeSet<String> = empty_structs
        .values()
        .filter(|name| referenced_families.contains(family(name)))
        .cloned()
        .collect();
    println!(
        "    {} empty structs, converting {} referenced as parameters",
        empty_structs.len(),
        to_convert.len()
    );

    // -- models: transform in memory --
    let mut models_out: BTreeMap<String, String> = BTreeMap::new();
    for (file_name, text) in &raw_models {
        if file_name == "mod.rs" {
            continue;
        }
        let mut text = dechrono(
            &text.replace("models::models::", "models::"),
            datetime_type_for(file_name),
        );
        if let Some(struct_name) = empty_structs.get(file_name.as_str()) {
            // Every empty anyOf wrapper becomes a transparent single-value
            // struct — an empty struct cannot deserialize the scalar the
            // server actually sends. The value type defaults to String;
            // `value_type_for` is the override table for specific structs.
            // (`XAnyOfInner` helpers are left for the String fold below.)
            if !struct_name.ends_with("AnyOfInner") {
                text = convert_empty_struct(
                    &text,
                    struct_name,
                    file_name,
                    value_type_for(struct_name),
                )?;
            }
        }
        // The generator references this phantom model (from an untitled anyOf)
        // but never emits it.
        text = replace_ident(&text, "models::AnyOfLessThanGreaterThan", "serde_json::Value");
        text = remove_duplicate_discriminants(&text);
        models_out.insert(file_name.clone(), text);
    }

    // Fold helper models to plain Rust types and drop their files:
    //  - `XAnyOfInner`: anyOf array items whose schema is a scalar union
    //    (e.g. enum-or-string), where the string branch subsumes the others,
    //  - anything listed in `TYPE_OVERRIDES`, where the generator flattened a
    //    union into one branch and the server sends the others.
    let mut anyof_remap: BTreeMap<String, String> = BTreeMap::new();
    models_out.retain(|_file, text| match model_type_name(text) {
        Some(name) if name.ends_with("AnyOfInner") && is_empty_struct(text, &name) => {
            anyof_remap.insert(format!("models::{}", name), "String".to_string());
            false
        }
        Some(name) => match type_override(&name) {
            Some(replacement) => {
                anyof_remap.insert(format!("models::{}", name), replacement.to_string());
                false
            }
            None => true,
        },
        _ => true,
    });
    println!(
        "    {} helper models folded to plain types",
        anyof_remap.len()
    );
    for text in models_out.values_mut().chain(api_files.values_mut()) {
        for (from, to) in &anyof_remap {
            *text = replace_ident(text, from, to);
        }
    }

    // Consolidate duplicate numbered models (`Active1` == `Active`, ...).
    let (remap, dropped) = consolidate_models(&models_out);
    println!(
        "    {} duplicate numbered models consolidated",
        dropped.len()
    );
    for file in &dropped {
        models_out.remove(file);
    }
    for text in models_out.values_mut().chain(api_files.values_mut()) {
        for (from, to) in &remap {
            *text = replace_ident(text, from, to);
        }
    }

    // Numbered models that survive consolidation are genuinely different
    // types sharing a spec title (e.g. the AWS/GCP/Vault `Settings` unions).
    // Give every family member with a single referencing parent model a
    // self-describing `{Parent}{Title}` name instead of a numeric suffix.
    let renames = plan_renames(&models_out);
    for (old, new) in &renames {
        println!("    renaming {} -> {}", old, new);
    }
    if !renames.is_empty() {
        let mut moved: Vec<(String, String)> = Vec::new(); // old file -> new file
        for (file, text) in &models_out {
            if let Some(name) = model_type_name(text) {
                if let Some(new_name) = renames.get(&name) {
                    moved.push((file.clone(), format!("{}.rs", snake_case(new_name))));
                }
            }
        }
        for text in models_out.values_mut().chain(api_files.values_mut()) {
            for (from, to) in &renames {
                *text = replace_ident(text, from, to);
            }
        }
        for (old_file, new_file) in moved {
            if let Some(text) = models_out.remove(&old_file) {
                models_out.insert(new_file, text);
            }
        }
    }

    // Dedupe the per-model single-variant discriminator enums (`Flavor`,
    // `Type`) into shared marker models (`PlatformEventFlavor`, ...), and
    // drop the copies orphaned by the oneOf union rewrite.
    let (hoisted, orphans) = hoist_discriminator_enums(&mut models_out);
    println!(
        "    {} discriminator enum copies deduped, {} orphaned copies dropped",
        hoisted, orphans
    );

    // `avoidBoxedModels=true` strips every Box the raw generator would have
    // emitted; re-box only the references that genuinely need one.
    let boxed = box_recursive_models(&mut models_out);
    println!("    {} cyclic model references re-boxed", boxed);

    let converted: BTreeSet<String> = to_convert
        .iter()
        .map(|n| {
            let n = remap.get(n).cloned().unwrap_or_else(|| n.clone());
            renames.get(&n).cloned().unwrap_or(n)
        })
        .collect();

    // -- models: stage --
    for (file_name, text) in &models_out {
        let text = text.replace(
            "use crate::models",
            &format!("use crate::{}::models", spec.module),
        );
        files.push((final_dir.join("models").join(file_name), text));
    }
    // Rebuild models/mod.rs from the final model set (drops + renames).
    // The allow covers generated module names with double underscores.
    let mut models_mod = String::from("#![allow(non_snake_case)]\n\n");
    for (file_name, text) in &models_out {
        let stem = file_name.trim_end_matches(".rs");
        // Underscore-prefixed modules exist only to host their re-exported
        // type; keep the module itself out of the public API.
        let vis = "pub(crate) mod";
        models_mod.push_str(&format!("{} {};\n", vis, stem));
        if let Some(name) = model_type_name(text) {
            models_mod.push_str(&format!("pub use self::{}::{};\n", stem, name));
        }
    }
    files.push((final_dir.join("models/mod.rs"), models_mod));

    // -- apis --
    let mut api_modules = Vec::new();
    let mut client_methods = Vec::new();
    for (file_name, text) in &api_files {
        let (mut transformed, methods) = transform_api(text, file_name, &converted, spec.module)?;
        if spec.module == "admin" && file_name == "auth_api.rs" {
            transformed.push_str(ADMIN_WORKSPACE_LOGIN);
        }
        files.push((final_dir.join("apis").join(file_name), transformed));
        api_modules.push(file_name.trim_end_matches(".rs").to_string());
        client_methods.extend(methods);
    }

    // Options structs are first named after the full route function
    // (`ListPendingInvitationsEndpointInvitationsGetOptions`); rename them to
    // match the short client method names (`ListPendingInvitationsOptions`),
    // which are only known once every module's methods are collected.
    let mut struct_renames: BTreeMap<String, String> = BTreeMap::new();
    for (method_name, m) in assign_method_names(&client_methods) {
        let Some(old) = &m.options_struct else {
            continue;
        };
        let new = format!("{}Options", camel_case(&method_name));
        if *old != new {
            struct_renames.insert(old.clone(), new);
        }
    }
    for m in &mut client_methods {
        if let Some(new) = m
            .options_struct
            .as_ref()
            .and_then(|old| struct_renames.get(old))
        {
            m.options_struct = Some(new.clone());
        }
    }
    // Longest first, so no old name can be clobbered inside a longer one.
    let mut ordered_renames: Vec<_> = struct_renames.iter().collect();
    ordered_renames.sort_by_key(|(old, _)| std::cmp::Reverse(old.len()));
    for (path, text) in &mut files {
        if path.parent().is_some_and(|p| p.ends_with("apis")) {
            for (old, new) in &ordered_renames {
                *text = text.replace(old.as_str(), new);
            }
        }
    }
    println!("    {} options structs renamed", struct_renames.len());

    // configuration.rs is used unchanged.
    files.push((
        final_dir.join("apis/configuration.rs"),
        raw_apis
            .get("configuration.rs")
            .ok_or("missing configuration.rs in raw output")?
            .clone(),
    ));
    files.push((
        final_dir.join("apis/utils.rs"),
        UTILS_RS.replace("crate::workspace", &format!("crate::{}", spec.module)),
    ));
    files.push((final_dir.join("apis/mod.rs"), apis_mod_rs(&api_modules)));

    // Re-export every options struct at the spec root — the only public path
    // to them, since `apis` stays crate-private: callers write
    // `use zenml_client::workspace::ListRunsOptions;`.
    let mut options_exports: BTreeMap<String, String> = BTreeMap::new();
    for (_, m) in assign_method_names(&client_methods) {
        if let Some(options) = &m.options_struct {
            options_exports
                .entry(options.clone())
                .or_insert_with(|| m.module.clone());
        }
    }
    let mut mod_rs = String::from(
        "// Everything under this module is generated; style lints are not\n\
         // actionable here. Correctness/suspicious lints stay active so real\n\
         // bug patterns in generated code still surface.\n\
         #![allow(clippy::style, clippy::complexity, clippy::perf, clippy::empty_docs)]\n\n\
         pub(crate) mod apis;\npub mod models;\n\n",
    );
    for (options, module) in &options_exports {
        mod_rs.push_str(&format!("pub use apis::{}::{};\n", module, options));
    }
    files.push((final_dir.join("mod.rs"), mod_rs));

    println!(
        "    {} API functions across {} modules",
        client_methods.len(),
        api_modules.len()
    );
    Ok((files, client_methods, converted))
}

fn read_rs_files(dir: &Path) -> Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("non-utf8 file name")?
                .to_string();
            files.insert(name, strip_spec_version(&fs::read_to_string(&path)?));
        }
    }
    Ok(files)
}

/// The spec version is baked into every generated file (the doc-comment
/// header and the default user agent), so a version bump alone rewrites the
/// whole tree. Drop it so regeneration only touches files with real changes.
fn strip_spec_version(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with(" * The version of the OpenAPI document:") {
            continue;
        }
        if line.trim_end() == " *" && lines.last().is_some_and(|prev| prev.trim_end() == " *") {
            continue;
        }
        if line
            .trim_start()
            .starts_with("user_agent: Some(\"OpenAPI-Generator/")
        {
            lines.push(
                "            user_agent: Some(\"OpenAPI-Generator/rust\".to_owned()),".to_string(),
            );
        } else {
            lines.push(line.to_string());
        }
    }
    let text = lines.join("\n");
    if text.ends_with('\n') {
        text
    } else {
        text + "\n"
    }
}

// ---------------------------------------------------------------------------
// Single-value struct fix
// ---------------------------------------------------------------------------

/// Map of model file name -> struct name for models generated as empty structs.
fn find_empty_structs(models: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    for (file_name, text) in models {
        if file_name == "mod.rs" {
            continue;
        }
        if let Some(pos) = text.find("pub struct ") {
            let rest = &text[pos + "pub struct ".len()..];
            if let Some(brace) = rest.find('{') {
                let name = rest[..brace].trim();
                let after = rest[brace + 1..].trim_start();
                if after.starts_with('}') {
                    result.insert(file_name.clone(), name.to_string());
                }
            }
        }
    }
    result
}

/// `Created1` -> `Created`: the family name shared by numbered duplicates of
/// the same inline schema title.
fn family(name: &str) -> &str {
    name.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// The struct or enum name defined in a model file.
fn model_type_name(text: &str) -> Option<String> {
    let pos = ["pub struct ", "pub enum "]
        .iter()
        .filter_map(|m| text.find(m).map(|p| p + m.len()))
        .min()?;
    let name: String = text[pos..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// The spec types datetimes as `format: date-time`, so the generator emits
/// `chrono::DateTime<FixedOffset>` — but its deserializer demands an RFC3339
/// timezone offset, and ZenML serializes naive UTC datetimes without one
/// ("2026-07-20T06:11:21"). `NaiveDateTime` matches what the server sends.
fn dechrono(text: &str, datetime_ty: &str) -> String {
    text.replace("chrono::DateTime<chrono::FixedOffset>", datetime_ty)
}

/// Per-model datetime override. Log entries are the one exception to ZenML's
/// naive datetimes: the log store writes timestamps with an explicit UTC
/// offset ("2026-03-05T12:03:41.266706Z"), which `NaiveDateTime` rejects as
/// trailing input.
fn datetime_type_for(file_name: &str) -> &'static str {
    match file_name {
        "log_entry.rs" => "chrono::DateTime<chrono::Utc>",
        _ => "chrono::NaiveDateTime",
    }
}

/// Does the (unformatted) model file still define `name` as an empty struct?
fn is_empty_struct(text: &str, name: &str) -> bool {
    text.contains(&format!("pub struct {} {{\n}}", name))
}

/// Whole-identifier containment test.
fn has_ident(text: &str, needle: &str) -> bool {
    let bytes = text.as_bytes();
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut i = 0;
    while let Some(pos) = text[i..].find(needle) {
        let start = i + pos;
        let end = start + needle.len();
        if (start == 0 || !is_ident(bytes[start - 1]))
            && (end == text.len() || !is_ident(bytes[end]))
        {
            return true;
        }
        i = end;
    }
    false
}

/// `GcpSecretsStoreConfigurationInputSettings` -> file stem
/// `gcp_secrets_store_configuration_input_settings`.
fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// For families where numbered members survived consolidation (genuinely
/// different types sharing a spec title, e.g. the AWS/GCP/Vault `Settings`
/// unions), plan `{Parent}{Title}` names for every member — including the
/// equally ambiguous unnumbered base — that is referenced by exactly one
/// other model. Members referenced from several models (real component
/// schemas like `Model`) or only from API parameters keep their name.
fn plan_renames(models: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut file_of: BTreeMap<String, String> = BTreeMap::new(); // type -> file
    for (file, text) in models {
        if let Some(name) = model_type_name(text) {
            file_of.insert(name, file.clone());
        }
    }
    let families: BTreeSet<String> = file_of
        .keys()
        .filter(|n| family(n).len() < n.len())
        .map(|n| family(n).to_string())
        .collect();

    let mut taken: BTreeSet<String> = file_of.keys().cloned().collect();
    let mut renames = BTreeMap::new();
    for (name, file) in &file_of {
        if !families.contains(family(name)) {
            continue;
        }
        let referencing: Vec<&String> = models
            .iter()
            .filter(|(f, text)| *f != file && has_ident(text, &format!("models::{}", name)))
            .map(|(f, _)| f)
            .collect();
        if referencing.len() != 1 {
            continue;
        }
        let Some(parent) = model_type_name(&models[referencing[0]]) else {
            continue;
        };
        let new_name = format!("{}{}", parent, family(name));
        if !taken.insert(new_name.clone()) {
            continue; // collision: keep the numbered name
        }
        renames.insert(name.clone(), new_name);
    }
    renames
}

/// Replace whole-identifier occurrences of `from` with `to`.
fn replace_ident(text: &str, from: &str, to: &str) -> String {
    let bytes = text.as_bytes();
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut result = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(pos) = text[i..].find(from) {
        let start = i + pos;
        let end = start + from.len();
        result.push_str(&text[i..start]);
        let bounded = (start == 0 || !is_ident(bytes[start - 1]))
            && (end == text.len() || !is_ident(bytes[end]));
        result.push_str(if bounded { to } else { from });
        i = end;
    }
    result.push_str(&text[i..]);
    result
}

// ---------------------------------------------------------------------------
// Discriminator enum fold
// ---------------------------------------------------------------------------

/// Variants of the enum `name` defined in `text`: (ident, serde rename).
fn enum_variants(text: &str, name: &str) -> Option<Vec<(String, String)>> {
    let decl = format!("pub enum {} {{", name);
    let mut lines = text.lines().skip_while(|l| l.trim_end() != decl);
    lines.next()?;
    let mut variants = Vec::new();
    let mut rename: Option<String> = None;
    for line in lines {
        let trimmed = line.trim();
        if line.starts_with('}') {
            return Some(variants);
        }
        if let Some(rest) = trimmed.strip_prefix("#[serde(rename = \"") {
            rename = rest.split('"').next().map(str::to_string);
        } else if trimmed.starts_with('#') {
            continue;
        } else if trimmed
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase())
        {
            let ident: String = trimmed
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let rename = rename.take().unwrap_or_else(|| ident.clone());
            variants.push((ident, rename));
        }
    }
    None
}

/// Split the declaration of the auxiliary enum `name` out of `text` — the
/// doc/attribute lines and enum block plus any `impl ... for name` / inherent
/// `impl name` blocks — returning (remaining source, removed declaration).
fn split_aux_enum(text: &str, name: &str) -> (String, String) {
    let lines: Vec<&str> = text.lines().collect();
    let mut keep = vec![true; lines.len()];
    let decl = format!("pub enum {} {{", name);
    let impl_for = format!(" for {} {{", name);
    let impl_inherent = format!("impl {} {{", name);
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_end();
        let is_decl = line == decl;
        let is_impl =
            line.starts_with("impl ") && (line.ends_with(&impl_for) || line == impl_inherent);
        if !(is_decl || is_impl) {
            i += 1;
            continue;
        }
        // Attributes and docs directly above belong to the block.
        let mut start = i;
        while start > 0 {
            let above = lines[start - 1].trim();
            if above.starts_with("#[") || above.starts_with("///") {
                start -= 1;
            } else {
                break;
            }
        }
        let mut end = i;
        while end < lines.len() && lines[end].trim_end() != "}" {
            end += 1;
        }
        for flag in &mut keep[start..=end.min(lines.len() - 1)] {
            *flag = false;
        }
        i = end + 1;
    }
    let mut kept = String::with_capacity(text.len());
    let mut removed = String::new();
    let mut blank_run = 0;
    let mut last_removed_line = usize::MAX;
    for (idx, (line, keep)) in lines.iter().zip(keep).enumerate() {
        if !keep {
            if !removed.is_empty() && last_removed_line + 1 != idx {
                removed.push('\n');
            }
            removed.push_str(line.trim_end());
            removed.push('\n');
            last_removed_line = idx;
            continue;
        }
        blank_run = if line.trim().is_empty() {
            blank_run + 1
        } else {
            0
        };
        if blank_run <= 1 {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    (kept, removed)
}

/// Whole-identifier replacement of a bare (unqualified) type name — skips
/// path-qualified occurrences like `models::Flavor`, which name a different
/// spec-level type.
fn replace_bare_ident(text: &str, from: &str, to: &str) -> String {
    let bytes = text.as_bytes();
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut result = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(pos) = text[i..].find(from) {
        let start = i + pos;
        let end = start + from.len();
        result.push_str(&text[i..start]);
        let bounded = (start == 0 || !is_ident(bytes[start - 1]))
            && (end == text.len() || !is_ident(bytes[end]));
        let qualified = start >= 2 && &text[start - 2..start] == "::";
        result.push_str(if bounded && !qualified { to } else { from });
        i = end;
    }
    result.push_str(&text[i..]);
    result
}

/// Every model that pins a oneOf discriminator gets its own copy of the same
/// single-variant enum (`Flavor { PlatformEvent }`, `Type { Schedule }`).
/// Hoist each (name, variants) group that repeats across model files into one
/// shared marker model named `{Variant}{Name}` (`PlatformEventFlavor`,
/// `ScheduleType`). The single variant is kept as-is, so the type still
/// guarantees which discriminator value each model can carry. Copies left
/// completely unreferenced by the oneOf union rewrite are dropped outright.
fn hoist_discriminator_enums(models_out: &mut BTreeMap<String, String>) -> (usize, usize) {
    // Group inline auxiliary enums by (name, variants); drop orphaned copies.
    type EnumShape = (String, Vec<(String, String)>);
    let mut groups: BTreeMap<EnumShape, Vec<String>> = BTreeMap::new();
    let mut orphans = 0;
    let files: Vec<String> = models_out.keys().cloned().collect();
    for file in &files {
        let text = models_out.get_mut(file).unwrap();
        let Some(primary) = model_type_name(text) else {
            continue;
        };
        let aux_names: Vec<String> = text
            .lines()
            .filter_map(|l| {
                let name = l.trim_end().strip_prefix("pub enum ")?.strip_suffix(" {")?;
                (name != primary).then(|| name.to_string())
            })
            .collect();
        for aux in aux_names {
            let Some(variants) = enum_variants(text, &aux) else {
                continue;
            };
            let (kept, _) = split_aux_enum(text, &aux);
            if !has_ident(&kept, &aux) {
                *text = kept;
                orphans += 1;
            } else {
                groups
                    .entry((aux, variants))
                    .or_default()
                    .push(file.clone());
            }
        }
    }

    let mut taken: BTreeSet<String> = models_out
        .values()
        .filter_map(|text| model_type_name(text))
        .collect();
    let mut hoisted = 0;
    for ((aux, variants), group) in groups {
        // Only marker enums duplicated across several models are worth a
        // shared type; multi-variant or one-off inline enums stay local.
        let [(variant, rename)] = &variants[..] else {
            continue;
        };
        if group.len() < 2 {
            continue;
        }
        let shared_name = format!("{}{}", variant, aux);
        if !taken.insert(shared_name.clone()) {
            println!(
                "    NOT hoisting {} -> {}: name already taken",
                aux, shared_name
            );
            continue;
        }
        // The shared model file: the donor's spec header plus its enum
        // declaration, renamed and given a real doc line.
        let donor = &models_out[&group[0]];
        let header = donor.split_inclusive("*/").next().unwrap_or_default();
        let (_, block) = split_aux_enum(donor, &aux);
        let block = replace_bare_ident(&block, &aux, &shared_name);
        let block = block
            .trim_start_matches("///\n")
            .trim_start_matches("/// \n");
        let doc = format!(
            "/// {} : the `{}` discriminator value, shared by every model pinned to it.",
            shared_name, rename
        );
        let shared_text = format!(
            "{}\n\nuse serde::{{Deserialize, Serialize}};\n\n{}\n{}",
            header, doc, block
        );
        for file in &group {
            let text = models_out.get_mut(file).unwrap();
            let (kept, _) = split_aux_enum(text, &aux);
            *text = replace_bare_ident(&kept, &aux, &format!("models::{}", shared_name));
        }
        println!(
            "    hoisting {} -> {} ({} models)",
            aux,
            shared_name,
            group.len()
        );
        models_out.insert(format!("{}.rs", snake_case(&shared_name)), shared_text);
        hoisted += group.len();
    }
    (hoisted, orphans)
}

// ---------------------------------------------------------------------------
// Recursive model boxing
// ---------------------------------------------------------------------------

/// With `avoidBoxedModels=true` the raw generator emits models without any
/// `Box`, so a reference cycle in the spec (e.g. `DeploymentResponse` ↔
/// `PipelineSnapshotResponse` via their `*Resources` wrappers) produces an
/// infinite-size type. Rebuild the inline-containment graph — `Box`, `Vec`,
/// and `HashMap` already give indirection; `Option` does not — and box every
/// reference that sits on a cycle (each edge whose target can reach back to
/// its source). Returns the number of references boxed.
fn box_recursive_models(models_out: &mut BTreeMap<String, String>) -> usize {
    // Type name -> file, for every primary model type.
    let mut file_of: BTreeMap<String, String> = BTreeMap::new();
    for (file, text) in models_out.iter() {
        if let Some(name) = model_type_name(text) {
            file_of.insert(name, file.clone());
        }
    }

    // Inline (indirection-free) reference edges: type -> referenced types.
    let inline_refs = |text: &str| -> BTreeSet<String> {
        let mut refs = BTreeSet::new();
        for line in text.lines() {
            let mut rest = line;
            let mut offset = 0;
            while let Some(pos) = rest.find("models::") {
                let start = offset + pos;
                let ident: String = line[start + "models::".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                // Anything already behind a heap wrapper on this line is fine.
                let prefix = &line[..start];
                let wrapped = prefix.contains("Box<")
                    || prefix.contains("Vec<")
                    || prefix.contains("HashMap<");
                if !wrapped && file_of.contains_key(&ident) {
                    refs.insert(ident);
                }
                offset = start + "models::".len();
                rest = &line[offset..];
            }
        }
        refs
    };
    let graph: BTreeMap<String, BTreeSet<String>> = file_of
        .iter()
        .map(|(name, file)| (name.clone(), inline_refs(&models_out[file])))
        .collect();

    // reaches(from, to) over the inline graph.
    let reaches = |from: &str, to: &str| -> bool {
        let mut stack = vec![from];
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        while let Some(node) = stack.pop() {
            if node == to {
                return true;
            }
            if !seen.insert(node) {
                continue;
            }
            if let Some(next) = graph.get(node) {
                stack.extend(next.iter().map(String::as_str));
            }
        }
        false
    };

    let mut boxed = 0;
    for (name, refs) in &graph {
        for target in refs {
            if !reaches(target, name) {
                continue;
            }
            let file = &file_of[name];
            let text = models_out.get_mut(file).unwrap();
            *text = replace_ident(
                text,
                &format!("models::{}", target),
                &format!("Box<models::{}>", target),
            );
            println!("    boxing {} -> {}", name, target);
            boxed += 1;
        }
    }
    boxed
}

/// The generator emits numbered duplicates when the same inline schema title
/// appears on several routes (`Active`, `Active1`, ...). After the wrapper
/// conversion most of them are structurally identical; fold each numbered
/// model into the lowest equivalent member of its family and drop its file.
/// Genuinely different types sharing a title (e.g. the `Model` config struct
/// vs the `Model1` filter wrapper) are kept apart.
fn consolidate_models(
    models: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let mut file_of: BTreeMap<String, String> = BTreeMap::new(); // type name -> file
    for (file, text) in models {
        if let Some(name) = model_type_name(text) {
            file_of.insert(name, file.clone());
        }
    }

    // Numbered names, lowest number first so canonical targets settle early.
    let mut numbered: Vec<(String, u32)> = file_of
        .keys()
        .filter_map(|name| {
            let base = family(name);
            (base.len() < name.len())
                .then(|| (name.clone(), name[base.len()..].parse().unwrap_or(0)))
        })
        .collect();
    numbered.sort_by(|a, b| (family(&a.0), a.1).cmp(&(family(&b.0), b.1)));

    // Compare with doc comments stripped: duplicates of the same schema often
    // differ only in the description attached to one occurrence.
    let canonical = |text: &str, name: &str| {
        let stripped: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("///"))
            .collect::<Vec<_>>()
            .join("\n");
        replace_ident(&stripped, name, "__TYPE__")
    };
    let mut remap: BTreeMap<String, String> = BTreeMap::new();
    let mut dropped: BTreeSet<String> = BTreeSet::new();

    for (name, number) in numbered {
        let base = family(&name).to_string();
        let this_canon = canonical(&models[&file_of[&name]], &name);
        // Candidate targets: the base name, then lower-numbered siblings.
        let candidates =
            std::iter::once(base.clone()).chain((1..number).map(|n| format!("{}{}", base, n)));
        for candidate in candidates {
            // Only merge into a surviving model.
            if remap.contains_key(&candidate) {
                continue;
            }
            let Some(candidate_file) = file_of.get(&candidate) else {
                continue;
            };
            if canonical(&models[candidate_file], &candidate) == this_canon {
                remap.insert(name.clone(), candidate);
                dropped.insert(file_of[&name].clone());
                break;
            }
        }
    }
    (remap, dropped)
}

/// Models the generator flattened into a single branch of a spec union, or
/// typed too strictly for what the server actually sends. Each is deleted and
/// every reference replaced with the given Rust type.
///
/// Add an entry when a live response fails to deserialize with
/// "invalid type: X, expected Y" and Y is a generated model.
fn type_override(name: &str) -> Option<&'static str> {
    match name {
        // spec: `anyOf[string, Tag]` — flattened to the `Tag` struct, but
        // pipelines commonly carry plain string tags.
        "DeploymentRequestTagsInner" => Some("serde_json::Value"),
        // Free-form run/artifact metadata: values are arbitrary JSON
        // (strings, numbers, nested objects).
        "ArtifactVersionRequestMetadataValue" | "ArtifactConfigRunMetadataValue" => {
            Some("serde_json::Value")
        }
        // Step spec inputs: spec is `anyOf[InputSpec, array of InputSpec]`,
        // flattened to the single-object form, but a step input that fans in
        // from several outputs is sent as an array.
        "InputsValue" => Some("serde_json::Value"),
        _ => None,
    }
}

/// The inner value type for a wrapper model: String unless overridden here.
/// This is the place to adjust specific structs whose payload is not a
/// string (booleans, integers, `Option<String>` for nullable values, or
/// `serde_json::Value` for arbitrary JSON).
fn value_type_for(struct_name: &str) -> &'static str {
    // `Active1`, `Duration1`, ... are duplicate inline schemas of the same
    // titles, so match on the digit-stripped base name.
    let base = struct_name.trim_end_matches(|c: char| c.is_ascii_digit());
    match base {
        "Active" | "EmailOptedIn" | "TrustedDevice" => "bool",
        "Duration" | "FailedAuthAttempts" => "u32",
        "VersionNumber" => "i32",
        // spec: `anyOf[string, null]` — secret values read back as null when
        // the caller may not see them.
        "TheValuesStoredInThisSecretValue" => "Option<String>",
        _ => "String",
    }
}

/// Rewrites a broken empty struct
///     pub struct ActionId {
///     }
/// into a serde-transparent single-value struct
///     pub struct ActionId {
///         pub value: <value_ty>,
///     }
/// with a matching `new(value: ...)` constructor.
fn convert_empty_struct(
    text: &str,
    struct_name: &str,
    file_name: &str,
    value_ty: &str,
) -> Result<String> {
    let old_struct = format!("pub struct {} {{\n}}", struct_name);
    let new_struct = format!(
        "#[serde(transparent)]\npub struct {} {{\n    pub value: {},\n}}",
        struct_name, value_ty
    );
    // Match only the `new()` body — some models carry a doc comment between
    // `impl X {` and the constructor.
    let old_impl = format!(
        "pub fn new() -> {n} {{\n        {n} {{\n        }}\n    }}",
        n = struct_name
    );
    let new_impl = format!(
        "pub fn new(value: {t}) -> {n} {{\n        {n} {{ value }}\n    }}",
        n = struct_name,
        t = value_ty
    );

    if !text.contains(&old_struct) || !text.contains(&old_impl) {
        return Err(format!(
            "unexpected empty-struct layout in {} (generator template changed?)",
            file_name
        )
        .into());
    }
    Ok(text
        .replace(&old_struct, &new_struct)
        .replace(&old_impl, &new_impl))
}

/// The generator sometimes emits `#[repr(..)]` enums with the same
/// discriminant twice (e.g. `LoggingLevels::Variant302 = 30`), which does not
/// compile. Drop the duplicate variants and their `Display` match arms.
fn remove_duplicate_discriminants(text: &str) -> String {
    if !text.contains("#[repr(") {
        return text.to_string();
    }
    let mut seen = BTreeSet::new();
    let mut dropped: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((variant, value)) = trimmed.strip_suffix(',').and_then(|l| l.split_once(" = "))
        {
            if variant.starts_with("Variant")
                && value.chars().all(|c| c.is_ascii_digit())
                && !seen.insert(value.to_string())
            {
                dropped.push(variant.to_string());
                continue;
            }
        }
        if dropped
            .iter()
            .any(|v| trimmed.starts_with(&format!("Self::{} =>", v)))
        {
            continue;
        }
        out.push(line);
    }
    out.join("\n") + "\n"
}

// ---------------------------------------------------------------------------
// API transformation
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Param {
    name: String,
    ty: String,
}

/// Everything needed to emit one high-level client method for an API function.
#[derive(Debug)]
struct ClientMethod {
    /// API module the function lives in, e.g. `actions_api`.
    module: String,
    /// Full generated function name.
    fn_name: String,
    /// Required parameters (excluding `configuration`), as `(name, type)`.
    required: Vec<(String, String)>,
    /// Name of the generated options struct, when the function has one.
    options_struct: Option<String>,
    /// Optional parameters as `(name, options-struct field type)`.
    optional: Vec<(String, String)>,
    /// Success type of the function's `Result`.
    ok_ty: String,
    deprecated: bool,
}

/// Collect `models::X` names used as (possibly `Option`-wrapped) function
/// parameter types across all API files.
fn find_param_model_refs<'a>(api_texts: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    let mut refs = BTreeSet::new();
    for text in api_texts {
        for sig in fn_signatures(text) {
            let (_, params, _) = parse_signature(&sig).unwrap_or_default();
            for p in params {
                let ty =
                    p.ty.strip_prefix("Option<")
                        .and_then(|t| t.strip_suffix('>'))
                        .unwrap_or(&p.ty);
                if let Some(name) = ty.strip_prefix("models::") {
                    if !name.contains('<') {
                        refs.insert(name.to_string());
                    }
                }
            }
        }
    }
    refs
}

/// All single-line `pub async fn ...` signature lines in a raw API file.
fn fn_signatures(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with("pub async fn "))
        .map(|l| l.to_string())
        .collect()
}

/// Parse `pub async fn name(params) -> Ret {` into (name, params, return type).
fn parse_signature(sig: &str) -> Option<(String, Vec<Param>, String)> {
    let rest = sig.strip_prefix("pub async fn ")?;
    let open = rest.find('(')?;
    let name = rest[..open].to_string();
    let arrow = rest.rfind(") -> ")?;
    let params_str = &rest[open + 1..arrow];
    let ret = rest[arrow + ") -> ".len()..]
        .trim_end_matches('{')
        .trim()
        .to_string();

    let mut params = Vec::new();
    for part in split_top_level(params_str) {
        let (pname, pty) = part.split_once(": ")?;
        params.push(Param {
            name: pname.trim().to_string(),
            ty: pty.trim().to_string(),
        });
    }
    Some((name, params, ret))
}

/// Split a parameter list on commas that are not nested in `<...>` or `(...)`.
fn split_top_level(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in s.chars() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                if !current.trim().is_empty() {
                    parts.push(current.trim().to_string());
                }
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

/// `list_actions_api_v1_actions_get` -> `ListActionsApiV1ActionsGet`
fn camel_case(snake: &str) -> String {
    snake
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

/// Routes dropped from the client wholesale, exactly like deprecated ones:
/// redundant aliases of another surviving route.
const IGNORED_ROUTES: &[&str] = &[
    // Nested duplicate of `list_model_versions_api_v1_model_versions_get`
    // (would surface as `list_model_versions_2` on the client).
    "list_model_versions_api_v1_models_model_name_or_id_model_versions_get",
];

/// Mark copies of a route function already emitted by an earlier module (the
/// same operation exposed under several tags) so `strip_deprecated_fns`
/// removes them: only the first module's copy is reachable through the client,
/// and `apis` is crate-private, so the rest would be dead code.
fn mark_duplicate_fns(text: &str, seen: &mut BTreeSet<String>) -> (String, usize) {
    let mut positions = Vec::new();
    let mut i = 0;
    while let Some(pos) = text[i..].find("\npub async fn ") {
        let line_start = i + pos + 1;
        let name_start = line_start + "pub async fn ".len();
        let name: String = text[name_start..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        // Already-deprecated copies are stripped regardless; marking them
        // twice would separate the attribute from its function.
        if !seen.insert(name) && !text[..line_start].ends_with("#[deprecated]\n") {
            positions.push(line_start);
        }
        i = name_start;
    }
    let mut out = text.to_string();
    for p in positions.iter().rev() {
        out.insert_str(*p, "#[deprecated]\n");
    }
    (out, positions.len())
}

/// Mark every `IGNORED_ROUTES` function in a raw API file as `#[deprecated]`
/// so `strip_deprecated_fns` removes it along with the genuinely deprecated
/// ones. Returns how many were marked.
fn mark_ignored_routes(text: &str) -> (String, usize) {
    let mut text = text.to_string();
    let mut marked = 0;
    for route in IGNORED_ROUTES {
        let needle = format!("\npub async fn {}(", route);
        if let Some(pos) = text.find(&needle) {
            text.insert_str(pos + 1, "#[deprecated]\n");
            marked += 1;
        }
    }
    (text, marked)
}

/// Remove every `#[deprecated]` function (with its doc comment) and the
/// matching typed-error enum from a raw API file. Returns the stripped text
/// and how many functions were removed.
fn strip_deprecated_fns(text: &str, file_name: &str) -> Result<(String, usize)> {
    let mut text = text.to_string();
    let mut removed: Vec<String> = Vec::new();

    while let Some(attr_pos) = text.find("\n#[deprecated]\n") {
        let fn_start = attr_pos + "\n#[deprecated]\n".len();
        let sig_end = fn_start
            + text[fn_start..]
                .find('\n')
                .ok_or("unterminated line after #[deprecated]")?;
        let name = text[fn_start..sig_end]
            .strip_prefix("pub async fn ")
            .and_then(|rest| rest.split('(').next())
            .ok_or_else(|| format!("#[deprecated] not followed by a function in {}", file_name))?
            .to_string();
        let block_end = sig_end
            + text[sig_end..]
                .find("\n}")
                .ok_or("unterminated deprecated function body")?
            + "\n}".len();

        // Walk back over the doc comment above the attribute.
        let mut start = attr_pos + 1;
        loop {
            let prev = text[..start.saturating_sub(1)]
                .rfind('\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            if prev < start && text[prev..].starts_with("///") {
                start = prev;
            } else {
                break;
            }
        }
        text.replace_range(start..block_end, "");
        removed.push(name);
    }

    // Drop the now-unused typed-error enums of the removed functions.
    for name in &removed {
        let doc = format!("/// struct for typed errors of method [`{}`]", name);
        if let Some(pos) = text.find(&doc) {
            let end =
                pos + text[pos..].find("\n}\n").ok_or("unterminated error enum")? + "\n}\n".len();
            text.replace_range(pos..end, "");
        }
    }
    Ok((text, removed.len()))
}

const USER_AGENT_MARKER: &str = "    if let Some(ref user_agent) = configuration.user_agent {";
const USER_AGENT_BLOCK: &str = "    if let Some(ref user_agent) = configuration.user_agent {\n        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());\n    }\n";
const TOKEN_BLOCK: &str = "    if let Some(ref token) = configuration.oauth_access_token {\n        req_builder = req_builder.bearer_auth(token.to_owned());\n    };\n";
const BUILD_MARKER: &str = "    let req = req_builder.build()?;";

/// How a query parameter value is turned into a string.
enum ParamSerialization {
    /// Converted single-value wrapper models: serialize the inner value.
    WrapperValue,
    /// `std::path::PathBuf` has no `Display`.
    PathLossy,
    /// Everything else formats through `Display`.
    Display,
}

fn param_serialization(ty: &str, converted: &BTreeSet<String>) -> ParamSerialization {
    let core = ty
        .strip_prefix("Option<")
        .and_then(|t| t.strip_suffix('>'))
        .unwrap_or(ty);
    if let Some(name) = core.strip_prefix("models::") {
        if converted.contains(name) {
            return ParamSerialization::WrapperValue;
        }
    }
    if core == "std::path::PathBuf" {
        return ParamSerialization::PathLossy;
    }
    ParamSerialization::Display
}

/// Apply all cleanups to one raw `*_api.rs` file, returning the transformed
/// source plus the client-method metadata for each function (in file order).
fn transform_api(
    text: &str,
    file_name: &str,
    converted: &BTreeSet<String>,
    module: &str,
) -> Result<(String, Vec<ClientMethod>)> {
    let mut text = text.to_string();

    // Imports: route everything through the spec's module and pull in the
    // shared request helper.
    let old_import = "use crate::{apis::ResponseContent, models};";
    let new_import = format!(
        "use crate::{}::{{apis::{{utils::execute_request, ResponseContent}}, models}};",
        module
    );
    if !text.contains(old_import) {
        return Err(format!("expected import line not found in {}", file_name).into());
    }
    text = text.replace(old_import, &new_import);
    text = text.replace(
        "crate::apis::urlencode",
        &format!("crate::{}::apis::urlencode", module),
    );

    // Locate every function (start of doc comment .. closing brace) and
    // rewrite them back to front so indices stay valid.
    let mut fn_starts: Vec<usize> = Vec::new();
    let mut search = 0;
    while let Some(pos) = text[search..].find("\npub async fn ") {
        fn_starts.push(search + pos + 1);
        search += pos + 1;
    }

    let mut methods = Vec::new();
    for &fn_start in fn_starts.iter().rev() {
        let sig_end = fn_start
            + text[fn_start..]
                .find('\n')
                .ok_or("unterminated signature")?;
        let sig = text[fn_start..sig_end].to_string();
        let (name, params, ret) = parse_signature(&sig)
            .ok_or_else(|| format!("cannot parse signature in {}: {}", file_name, sig))?;

        // Body runs to the first closing brace at column 0.
        let body_close = sig_end
            + text[sig_end..]
                .find("\n}")
                .ok_or("unterminated function body")?;
        let fn_end = body_close + "\n}".len();
        let mut body = text[sig_end + 1..body_close].to_string();

        // 1. Swap the auth/response boilerplate for the shared helper. Any
        // other line between the user-agent block and `.build()` (some
        // functions attach the JSON body there) must be preserved.
        let marker = body
            .find(USER_AGENT_MARKER)
            .ok_or_else(|| format!("user-agent marker not found in {}::{}", file_name, name))?;
        let build = body
            .find(BUILD_MARKER)
            .filter(|&b| b > marker)
            .ok_or_else(|| format!("build marker not found in {}::{}", file_name, name))?;
        let preserved: String = body[marker..build]
            .replace(USER_AGENT_BLOCK, "")
            .replace(TOKEN_BLOCK, "")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| format!("{}\n", l))
            .collect();
        body.truncate(marker);
        body.push_str(&preserved);
        body.push_str("\n    execute_request(configuration, req_builder).await");

        // 1b. Optional path parameters are de-facto required — the generator
        // interpolates them into the URI with `.unwrap()`, which panics on
        // `None`. Make them required and drop the unwrap.
        let params: Vec<Param> = params
            .into_iter()
            .map(|p| {
                let stripped = p.name.trim_start_matches("r#").to_string();
                let inner =
                    p.ty.strip_prefix("Option<")
                        .and_then(|t| t.strip_suffix('>'));
                match inner {
                    Some(inner) if body.contains(&format!("let p_path_{} = ", stripped)) => {
                        body = body.replace(
                            &format!("p_path_{}.unwrap()", stripped),
                            &format!("p_path_{}", stripped),
                        );
                        Param {
                            name: p.name,
                            ty: inner.to_string(),
                        }
                    }
                    _ => p,
                }
            })
            .collect();

        // 2. Fix up query serialization per parameter: wrapper models expose
        // their inner value, `PathBuf` has no `Display`, and raw
        // `serde_json::to_string` would add JSON quoting.
        for p in &params {
            let stripped = p.name.trim_start_matches("r#");
            let (optional_expr, required_expr, path_expr) =
                match param_serialization(&p.ty, converted) {
                    ParamSerialization::WrapperValue => (
                        "param_value.value.to_string()".to_string(),
                        format!("p_query_{}.value.to_string()", stripped),
                        format!("p_path_{}.unwrap().value.to_string()", stripped),
                    ),
                    ParamSerialization::PathLossy => (
                        "&param_value.to_string_lossy()".to_string(),
                        format!("&p_query_{}.to_string_lossy()", stripped),
                        format!("p_path_{}.unwrap().to_string_lossy()", stripped),
                    ),
                    ParamSerialization::Display => (
                        "&param_value.to_string()".to_string(),
                        format!("&p_query_{}.to_string()", stripped),
                        format!("p_path_{}.unwrap().to_string()", stripped),
                    ),
                };
            // Optional query params: `("<key>", <expr>)` inside an if-let.
            for old_expr in [
                "&serde_json::to_string(param_value)?",
                "&param_value.to_string()",
            ] {
                let from = format!("(\"{}\", {})", stripped, old_expr);
                let to = format!("(\"{}\", {})", stripped, optional_expr);
                if from != to && body.contains(&from) {
                    body = body.replace(&from, &to);
                }
            }
            // Required query params serialize the binding directly.
            for old_expr in [
                format!("&serde_json::to_string(p_query_{})?", stripped),
                format!("&p_query_{}.to_string()", stripped),
            ] {
                let from = format!("(\"{}\", {})", stripped, old_expr);
                let to = format!("(\"{}\", {})", stripped, required_expr);
                if from != to && body.contains(&from) {
                    body = body.replace(&from, &to);
                }
            }
            // Optional path params (deprecated aliased routes).
            let from = format!("p_path_{}.unwrap().to_string()", stripped);
            if from != path_expr && body.contains(&from) {
                body = body.replace(&from, &path_expr);
            }
            // Required path params (including formerly-optional ones).
            let from = format!("p_path_{}.to_string()", stripped);
            let to = match param_serialization(&p.ty, converted) {
                ParamSerialization::WrapperValue => {
                    format!("p_path_{}.value.to_string()", stripped)
                }
                ParamSerialization::PathLossy => format!("p_path_{}.to_string_lossy()", stripped),
                ParamSerialization::Display => from.clone(),
            };
            if from != to && body.contains(&from) {
                body = body.replace(&from, &to);
            }
        }
        if body.contains("serde_json::to_string(") {
            return Err(format!(
                "unhandled serde_json::to_string serialization left in {}::{}",
                file_name, name
            )
            .into());
        }

        // 3. Move optional parameters into a generated options struct.
        let (required, optional): (Vec<&Param>, Vec<&Param>) =
            params.iter().partition(|p| !p.ty.starts_with("Option<"));
        let mut options_struct = String::new();
        let mut new_sig = sig.clone();
        if !optional.is_empty() {
            let struct_name = format!("{}Options", camel_case(&name));

            options_struct.push_str(&format!("/// Optional parameters for [`{}`]\n", name));
            options_struct.push_str("#[derive(Clone, Debug, Default)]\n");
            options_struct.push_str(&format!("pub struct {} {{\n", struct_name));
            for p in &optional {
                let field_ty = if p.ty == "Option<&str>" {
                    "Option<String>".to_string()
                } else {
                    p.ty.clone()
                };
                options_struct.push_str(&format!("    pub {}: {},\n", p.name, field_ty));

                // `let p_query_x = x;` -> `let p_query_x = options.x;`
                let stripped = p.name.trim_start_matches("r#");
                let mut rewritten = false;
                for kind in ["query", "path", "body", "form", "header"] {
                    let from = format!("let p_{}_{} = {};", kind, stripped, p.name);
                    let to = format!("let p_{}_{} = options.{};", kind, stripped, p.name);
                    if body.contains(&from) {
                        body = body.replace(&from, &to);
                        rewritten = true;
                    }
                }
                if !rewritten {
                    return Err(format!(
                        "no prefixed binding found for optional parameter `{}` in {}::{}",
                        p.name, file_name, name
                    )
                    .into());
                }
            }
            options_struct.push_str("}\n\n");

            let required_sig = required
                .iter()
                .map(|p| format!("{}: {}", p.name, p.ty))
                .collect::<Vec<_>>()
                .join(", ");
            new_sig = format!(
                "pub async fn {}({}, options: {}) -> {} {{",
                name, required_sig, struct_name, ret
            );
        }

        // 4. Without the boilerplate some builders are never reassigned.
        if !body.contains("req_builder = req_builder") && !body.contains("req_builder = match") {
            body = body.replace("let mut req_builder", "let req_builder");
        }

        // Include doc comments and attributes (e.g. `#[deprecated]`) directly
        // above the function so the options struct lands before them.
        let mut doc_start = fn_start;
        loop {
            let prev_line_start = text[..doc_start.saturating_sub(1)]
                .rfind('\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            if prev_line_start < doc_start
                && (text[prev_line_start..].starts_with("///")
                    || text[prev_line_start..].starts_with("#["))
            {
                doc_start = prev_line_start;
            } else {
                break;
            }
        }
        let doc = text[doc_start..fn_start].to_string();

        methods.push(ClientMethod {
            module: file_name.trim_end_matches(".rs").to_string(),
            fn_name: name.clone(),
            required: required
                .iter()
                .filter(|p| p.name != "configuration")
                .map(|p| (p.name.clone(), p.ty.clone()))
                .collect(),
            options_struct: (!optional.is_empty()).then(|| format!("{}Options", camel_case(&name))),
            optional: optional
                .iter()
                .map(|p| {
                    let ty = if p.ty == "Option<&str>" {
                        "Option<String>".to_string()
                    } else {
                        p.ty.clone()
                    };
                    (p.name.clone(), ty)
                })
                .collect(),
            ok_ty: result_ok_type(&ret).ok_or_else(|| {
                format!(
                    "cannot parse return type in {}::{}: {}",
                    file_name, name, ret
                )
            })?,
            deprecated: doc.contains("#[deprecated]"),
        });

        let replacement = format!("{}{}{}\n{}\n}}", options_struct, doc, new_sig, body);
        text.replace_range(doc_start..fn_end, &replacement);
    }
    methods.reverse();

    Ok((text, methods))
}

/// Extract `T` from `Result<T, Error<E>>`.
fn result_ok_type(ret: &str) -> Option<String> {
    let inner = ret.strip_prefix("Result<")?.strip_suffix('>')?;
    split_top_level(inner).into_iter().next()
}

// ---------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------

fn rustfmt_files(files: &[PathBuf]) -> Result<()> {
    println!("==> Formatting {} generated files", files.len());
    for chunk in files.chunks(50) {
        let status = Command::new("rustfmt")
            .args(["--edition", "2021"])
            .args(chunk)
            .status()?;
        if !status.success() {
            return Err("rustfmt failed".into());
        }
    }
    Ok(())
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// High-level client generation
// ---------------------------------------------------------------------------

/// Assign each client method its unique short name: duplicate operations
/// (same function exposed under several tags) are dropped, non-deprecated
/// routes claim short names first, and collisions get a numeric suffix.
/// Shared by the client and test generators so names always agree.
fn assign_method_names(methods: &[ClientMethod]) -> Vec<(String, &ClientMethod)> {
    let mut seen_fns = BTreeSet::new();
    let mut used_names = BTreeSet::new();
    let mut named = Vec::new();
    let ordered = methods
        .iter()
        .filter(|m| !m.deprecated)
        .chain(methods.iter().filter(|m| m.deprecated));
    for m in ordered {
        if !seen_fns.insert(m.fn_name.clone()) {
            continue;
        }
        let base = short_method_name(&m.fn_name);
        let mut method_name = base.clone();
        let mut n = 2;
        while !used_names.insert(method_name.clone()) {
            method_name = format!("{}_{}", base, n);
            n += 1;
        }
        named.push((method_name, m));
    }
    named
}

/// `fn_name` without the `_api_v1_<path>_<verb>` (workspace) or
/// `_endpoint_<path>_<verb>` (admin) route suffix.
fn short_method_name(fn_name: &str) -> String {
    for marker in ["_api_v1_", "_endpoint_"] {
        if let Some((short, _)) = fn_name.split_once(marker) {
            return short.to_string();
        }
    }
    fn_name.to_string()
}

/// Generate one client struct + impl for `src/client.rs`, with one method per
/// route.
///
/// Functions duplicated across API modules (same operation exposed under
/// several tags) are emitted once. Deprecated aliases keep their `#[deprecated]`
/// marker and never steal a short name from a canonical route; colliding short
/// names get a numeric suffix.
fn client_impl(spec: &SpecConfig, methods: &[ClientMethod]) -> String {
    let apis_alias = format!("{}_apis", spec.module);
    let models_alias = format!("{}_models", spec.module);
    let config_alias = format!(
        "{}{}Configuration",
        spec.module[..1].to_ascii_uppercase(),
        &spec.module[1..]
    );

    let mut emitted = String::new();
    for (method_name, m) in assign_method_names(methods) {
        let mut sig_params = vec!["&self".to_string()];
        let mut call_args = vec!["&self.configuration".to_string()];
        for (pname, pty) in &m.required {
            let pty = pty.replace("models::", &format!("{}::", models_alias));
            sig_params.push(format!("{}: {}", pname, pty));
            call_args.push(pname.clone());
        }
        if let Some(options) = &m.options_struct {
            sig_params.push(format!(
                "options: {}::{}::{}",
                apis_alias, m.module, options
            ));
            call_args.push("options".to_string());
        }

        emitted.push_str(&format!(
            "    /// Calls [`{apis}::{module}::{fn_name}`].\n",
            apis = apis_alias,
            module = m.module,
            fn_name = m.fn_name
        ));
        if m.deprecated {
            // `allow` because the deprecation lint still fires inside the
            // async body despite the method itself being deprecated.
            emitted.push_str("    #[deprecated]\n    #[allow(deprecated)]\n");
        }
        emitted.push_str(&format!(
            "    pub async fn {name}({params}) -> ZenMLClientResult<{ok}> {{\n\
             \x20       {apis}::{module}::{fn_name}({args})\n\
             \x20           .await\n\
             \x20           .map_err(|error| ZenMlClientError::Api(format!(\"{{:?}}\", error)))\n\
             \x20   }}\n\n",
            name = method_name,
            params = sig_params.join(", "),
            ok = m.ok_ty.replace("models::", &format!("{}::", models_alias)),
            apis = apis_alias,
            module = m.module,
            fn_name = m.fn_name,
            args = call_args.join(", "),
        ));
    }

    format!(
        "#[derive(Debug, Clone)]\n\
         pub struct {client} {{\n\
         \x20   pub configuration: {config},\n\
         }}\n\n\
         impl {client} {{\n\
         \x20   pub fn new(configuration: {config}) -> Self {{\n\
         \x20       Self {{ configuration }}\n\
         \x20   }}\n\n\
         \x20   /// Client for a server at `base_path` with a bearer token already\n\
         \x20   /// in hand.\n\
         \x20   pub fn from_url_and_token(base_path: String, bearer_access_token: String) -> Self {{\n\
         \x20       let mut configuration = {config}::new();\n\
         \x20       configuration.base_path = base_path;\n\
         \x20       configuration.user_agent = Some(\"ZenML Pro Rust Client\".to_string());\n\
         \x20       configuration.bearer_access_token = Some(bearer_access_token);\n\
         \x20       Self {{ configuration }}\n\
         \x20   }}\n\n\
         {methods}}}\n\n",
        client = spec.client_struct,
        config = config_alias,
        methods = emitted,
    )
}

const CLIENT_RS_HEADER: &str = r#"//! Generated high-level clients for the ZenML APIs.
//!
//! One method per route. Required parameters are positional; optional
//! parameters ride in the per-route `*Options` structs defined next to each
//! API function. `ZenMLProClient` adds the admin login / workspace login flow
//! on top.

use crate::admin::apis as admin_apis;
use crate::admin::apis::configuration::Configuration as AdminConfiguration;
use crate::admin::models as admin_models;
use crate::workspace::apis as workspace_apis;
use crate::workspace::apis::configuration::Configuration as WorkspaceConfiguration;
use crate::workspace::models as workspace_models;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZenMlClientError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("Invalid URL: {0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("API error: {0}")]
    Api(String),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type ZenMLClientResult<T> = std::result::Result<T, ZenMlClientError>;

"#;

/// The hand-maintained ZenML Pro login flow, emitted verbatim: authenticates
/// against the admin API with an API key, then opens workspace clients.
const ZENML_PRO_CLIENT: &str = r#"#[derive(Debug, Clone)]
pub struct ZenMLProClient {
    configuration: AdminConfiguration,
    api_key: String,
    organization_id: Option<String>,
}

impl ZenMLProClient {
    pub fn new(api_key: String) -> Self {
        let mut configuration = AdminConfiguration::new();
        configuration.base_path = "https://cloudapi.zenml.io".to_string();
        configuration.user_agent = Some("ZenML Pro Rust Client".to_string());
        Self {
            configuration,
            api_key,
            organization_id: None,
        }
    }

    async fn get_current_user(&self) -> ZenMLClientResult<admin_models::UserRead> {
        admin_apis::users_api::get_current_user_endpoint_users_me_get(&self.configuration)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
    }

    pub async fn list_workspaces(&self) -> ZenMLClientResult<Vec<admin_models::WorkspaceRead>> {
        match &self.organization_id {
            Some(organization_id) => {
                admin_apis::organizations_api::list_organization_workspaces_endpoint_organizations_organization_id_workspaces_get(
                    &self.configuration,
                    organization_id,
                    Default::default(),
                )
                .await
                .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))
            }
            None => Err(ZenMlClientError::Api(
                "Organization ID not set in client".to_string(),
            )),
        }
    }

    /// Override the admin API base path (defaults to https://cloudapi.zenml.io).
    pub fn with_base_path(mut self, base_path: String) -> Self {
        self.configuration.base_path = base_path;
        self
    }

    /// An admin API client sharing this client's authenticated session.
    pub fn admin_client(&self) -> ZenMLAdminClient {
        ZenMLAdminClient::new(self.configuration.clone())
    }

    pub async fn login(&mut self) -> ZenMLClientResult<()> {
        let options = admin_apis::auth_api::OauthLoginAuthLoginPostOptions {
            password: Some(self.api_key.clone()),
            ..Default::default()
        };
        let response = admin_apis::auth_api::oauth_login_auth_login_post(&self.configuration, options)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))?;
        self.configuration.bearer_access_token = Some(response.access_token);
        let current_user = self.get_current_user().await?;
        if let Some(organization_id) = current_user.organization_id.flatten() {
            self.organization_id = Some(organization_id.to_string());
        }
        Ok(())
    }

    /// Exchange the admin session for a workspace session and return a client
    /// for that workspace.
    pub async fn workspace_login(
        &self,
        workspace_url: String,
    ) -> ZenMLClientResult<ZenMLWorkspaceClient> {
        let response = admin_apis::auth_api::workspace_login(&self.configuration, &workspace_url)
            .await
            .map_err(|error| ZenMlClientError::Api(format!("{:?}", error)))?;
        let client =
            ZenMLWorkspaceClient::from_url_and_token(workspace_url, response.access_token);
        let info = client.server_info().await?;
        if info.pro_workspace_id.flatten().is_none() {
            return Err(ZenMlClientError::Api("Workspace ID not found".to_string()));
        }
        Ok(client)
    }
}
"#;

/// Appended to the generated admin `auth_api.rs`. Not part of the admin
/// OpenAPI spec: a workspace server exchanges the admin bearer token for its
/// own access token.
const ADMIN_WORKSPACE_LOGIN: &str = r#"
/// Log in to a workspace server using the admin bearer token.
pub async fn workspace_login(
    configuration: &configuration::Configuration,
    workspace_url: &str,
) -> Result<models::OAuth2LoginResponse, Error<OauthLoginAuthLoginPostError>> {
    let uri_str = format!("{}/api/v1/login", workspace_url);
    let req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    execute_request(configuration, req_builder).await
}
"#;

const LIB_RS: &str = r#"#![allow(unused_imports)]
#![allow(clippy::too_many_arguments)]

pub mod admin;
pub mod client;
pub mod workspace;

pub(crate) use admin::models as admin_models;
pub use client::*;
pub(crate) use workspace::models as workspace_models;
"#;

// ---------------------------------------------------------------------------
// Static file templates
// ---------------------------------------------------------------------------

/// `apis/mod.rs`: the upstream template plus a structured `SerdeError` (with
/// the raw response attached) and the shared `utils` module.
fn apis_mod_rs(api_modules: &[String]) -> String {
    let mut modules = String::new();
    for module in api_modules {
        modules.push_str(&format!("pub mod {};\n", module));
    }
    format!(
        "{}\n{}\npub mod configuration;\n\npub mod utils;\n",
        APIS_MOD_PREAMBLE, modules
    )
}

const APIS_MOD_PREAMBLE: &str = r#"use std::error;
use std::fmt;

// Some error fields are only ever read through the derived `Debug` output
// that `client.rs` folds into `ZenMlClientError::Api`, which the dead-code
// lint does not count as a use now that `apis` is crate-private.
#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    #[allow(dead_code)]
    pub content: String,
    #[allow(dead_code)]
    pub entity: Option<T>,
}

#[derive(Debug)]
pub struct SerdeError {
    pub error: serde_json::Error,
    #[allow(dead_code)]
    pub raw_response: Option<String>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(SerdeError),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.error.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl<T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => &e.error,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl<T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl<T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(SerdeError {
            error: e,
            raw_response: None,
        })
    }
}

impl<T> From<(serde_json::Error, Option<String>)> for Error<T> {
    fn from((e, content): (serde_json::Error, Option<String>)) -> Self {
        Error::Serde(SerdeError {
            error: e,
            raw_response: content,
        })
    }
}

impl<T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

// Upstream template helper; neither spec currently emits a deepObject param.
#[allow(dead_code)]
pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                }
                serde_json::Value::String(s) => {
                    params.push((format!("{}[{}]", prefix, key), s.clone()))
                }
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

/// Internal use only
/// A content type supported by this client.
#[allow(dead_code)]
enum ContentType {
    Json,
    Text,
    Unsupported(String),
}

impl From<&str> for ContentType {
    fn from(content_type: &str) -> Self {
        if content_type.starts_with("application") && content_type.contains("json") {
            Self::Json
        } else if content_type.starts_with("text/plain") {
            Self::Text
        } else {
            Self::Unsupported(content_type.to_string())
        }
    }
}
"#;

/// `apis/utils.rs`: the shared request executor every API function delegates to.
const UTILS_RS: &str = r#"use crate::workspace::apis::Error as ApiError;
use reqwest::RequestBuilder;
use serde::de::{DeserializeOwned, Error};

use crate::workspace::apis::{configuration::Configuration, ContentType, ResponseContent};
pub async fn execute_request<A: DeserializeOwned, E: DeserializeOwned>(
    configuration: &Configuration,
    mut req_builder: RequestBuilder,
) -> Result<A, ApiError<E>> {
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }

    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;

    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(|e| ApiError::from((e, Some(content)))),
            // Plain-text bodies (e.g. /health, /ready — the spec declares JSON
            // but the server sends text/plain) deserialize via a JSON string
            // value: succeeds when the expected model is `String`, and yields
            // a type error naming the mismatch otherwise.
            ContentType::Text => serde_json::from_value(serde_json::Value::String(content.clone())).map_err(|e| ApiError::from((e, Some(content)))),
            ContentType::Unsupported(unknown_type) => Err(ApiError::from(serde_json::Error::custom(format!("Received `{unknown_type}` content type response that cannot be converted to the expected model")))),
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<E> = serde_json::from_str(&content).ok();
        Err(ApiError::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}
"#;
