//! Count the route-backed methods on the ZenML high-level clients.
//!
//! This is a standalone dev tool, NOT part of the `zenml_client` crate. It is
//! excluded from the package (see `exclude` in Cargo.toml) so it never ships to
//! users and is never built by `cargo build`. Run it via `scripts/route-coverage.sh`,
//! which compiles it with `rustc` on demand.
//!
//! A "route method" is any `pub async fn` on one of the high-level clients in
//! `src/client.rs` whose body calls an underlying generated route function
//! (`workspace_apis::<module>::<fn>(...)` or `admin_apis::<module>::<fn>(...)`).
//! Plumbing like `new` / `from_url_and_token` / the login flow is ignored
//! because it never touches a generated route.
//!
//! The generated `src/{workspace,admin}/apis/*_api.rs` files enumerate every
//! route the SDK exposes, so we also report how much surface the clients wrap.
//!
//! The crate root is taken from argv[1] if given (the wrapper passes it),
//! otherwise found by walking up from the current directory to a `Cargo.toml`.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// One high-level client: the `impl` block name, a human label, and the
/// `*_apis` prefix its route calls use (`None` for the login-only Pro client).
struct Client {
    impl_name: &'static str,
    label: &'static str,
    prefix: Option<&'static str>,
}

const CLIENTS: &[Client] = &[
    Client { impl_name: "ZenMLWorkspaceClient", label: "Workspace client", prefix: Some("workspace_apis") },
    Client { impl_name: "ZenMLAdminClient", label: "Admin client", prefix: Some("admin_apis") },
    Client { impl_name: "ZenMLProClient", label: "Pro client", prefix: None },
];

/// A route-backed method wrapped by a client: the wrapper name plus the
/// generated `module::route_fn` it calls.
struct RouteMethod {
    module: String,
    #[allow(dead_code)]
    route_fn: String,
}

/// Locate the crate root: argv[1] if provided, else walk up from cwd looking
/// for a directory containing `Cargo.toml`.
fn crate_root() -> PathBuf {
    if let Some(arg) = env::args().nth(1) {
        return PathBuf::from(arg);
    }
    let mut dir = env::current_dir().expect("cwd");
    loop {
        if dir.join("Cargo.toml").exists() {
            return dir;
        }
        if !dir.pop() {
            eprintln!("error: could not find Cargo.toml above the current directory");
            std::process::exit(1);
        }
    }
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
}

/// Extract `(prefix, module, fn)` from the first `*_apis::module::fn(` call on
/// a line, if any.
fn parse_route_call(line: &str) -> Option<(String, String, String)> {
    for prefix in ["workspace_apis", "admin_apis"] {
        let needle = format!("{prefix}::");
        if let Some(idx) = line.find(&needle) {
            let rest = &line[idx + needle.len()..];
            let module: String = rest.chars().take_while(|&c| is_ident_char(c)).collect();
            let after_module = &rest[module.len()..];
            if !module.is_empty() && after_module.starts_with("::") {
                let after = &after_module[2..];
                let func: String = after.chars().take_while(|&c| is_ident_char(c)).collect();
                let after_fn = &after[func.len()..];
                if !func.is_empty() && after_fn.trim_start().starts_with('(') {
                    return Some((prefix.to_string(), module, func));
                }
            }
        }
    }
    None
}

/// `pub async fn name` / `pub fn name` -> `name`.
fn parse_method_name(line: &str) -> Option<String> {
    let t = line.trim_start();
    let t = t.strip_prefix("pub ")?;
    let t = t.strip_prefix("async ").unwrap_or(t);
    let t = t.strip_prefix("fn ")?;
    let name: String = t.chars().take_while(|&c| is_ident_char(c)).collect();
    if name.is_empty() { None } else { Some(name) }
}

/// `impl SomeName` -> `SomeName`.
fn parse_impl_name(line: &str) -> Option<String> {
    let t = line.strip_prefix("impl ")?;
    let name: String = t.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    if name.is_empty() { None } else { Some(name) }
}

/// Walk client.rs, attributing each route-backed method to its impl block by
/// tracking brace depth. Returns impl_name -> its route methods.
fn parse_client_methods(client_rs: &Path) -> BTreeMap<String, Vec<RouteMethod>> {
    let src = fs::read_to_string(client_rs).expect("read client.rs");

    let mut methods: BTreeMap<String, Vec<RouteMethod>> = BTreeMap::new();
    let mut current_impl: Option<String> = None;
    let mut impl_depth = 0i32;
    let mut depth = 0i32;
    let mut pending_method: Option<String> = None;

    for line in src.lines() {
        if current_impl.is_none() {
            if let Some(name) = parse_impl_name(line) {
                current_impl = Some(name);
                impl_depth = depth;
            }
        }

        if current_impl.is_some() {
            if let Some(name) = parse_method_name(line) {
                pending_method = Some(name);
            }
            if pending_method.is_some() {
                if let Some((_prefix, module, route_fn)) = parse_route_call(line) {
                    let entry = methods.entry(current_impl.clone().unwrap()).or_default();
                    entry.push(RouteMethod { module, route_fn });
                    pending_method = None; // first route call binds the method
                }
            }
        }

        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        if current_impl.is_some() && depth <= impl_depth {
            current_impl = None;
            pending_method = None;
        }
    }
    methods
}

/// module -> count of generated `pub async fn` routes, for one SDK's apis dir.
fn available_routes(apis_dir: &Path) -> BTreeMap<String, usize> {
    let mut routes: BTreeMap<String, usize> = BTreeMap::new();
    let mut entries: Vec<PathBuf> = fs::read_dir(apis_dir)
        .expect("read apis dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).map(|n| n.ends_with("_api.rs")).unwrap_or(false))
        .collect();
    entries.sort();

    for path in entries {
        let module = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = fs::read_to_string(&path).expect("read api module");
        let count = text.lines().filter(|l| l.starts_with("pub async fn ")).count();
        routes.insert(module, count);
    }
    routes
}

fn apis_dir_for(prefix: &str, root: &Path) -> PathBuf {
    match prefix {
        "workspace_apis" => root.join("src/workspace/apis"),
        "admin_apis" => root.join("src/admin/apis"),
        other => panic!("unknown api prefix: {other}"),
    }
}

fn main() {
    let root = crate_root();
    let client_rs = root.join("src/client.rs");
    if !client_rs.exists() {
        eprintln!("error: {} not found", client_rs.display());
        std::process::exit(1);
    }

    let methods = parse_client_methods(&client_rs);

    let mut grand_wrapped = 0usize;
    let mut grand_available = 0usize;

    println!("{}", "=".repeat(68));
    println!("ZenML client route coverage");
    println!("{}", "=".repeat(68));

    for client in CLIENTS {
        let wrapped = methods.get(client.impl_name).map(|v| v.as_slice()).unwrap_or(&[]);
        println!("\n{}  ({})", client.label, client.impl_name);
        println!("{}", "-".repeat(68));

        let Some(prefix) = client.prefix else {
            println!("  {} methods, none route-backed (login/plumbing only)", wrapped.len());
            continue;
        };

        // Wrapped count per module.
        let mut per_module: BTreeMap<String, usize> = BTreeMap::new();
        for m in wrapped {
            *per_module.entry(m.module.clone()).or_insert(0) += 1;
        }

        let available = available_routes(&apis_dir_for(prefix, &root));

        // Union of module names, sorted.
        let mut module_names: Vec<String> =
            per_module.keys().chain(available.keys()).cloned().collect();
        module_names.sort();
        module_names.dedup();

        println!("  {:<34}{:>9}{:>7}{:>11}", "module", "wrapped", "total", "coverage");
        let mut total_wrapped = 0usize;
        let mut total_available = 0usize;
        for module in &module_names {
            let w = *per_module.get(module).unwrap_or(&0);
            let t = *available.get(module).unwrap_or(&0);
            total_wrapped += w;
            total_available += t;
            let pct = if t > 0 {
                format!("{:.0}%", w as f64 / t as f64 * 100.0)
            } else {
                "n/a".to_string()
            };
            let flag = if t > 0 && w >= t { "" } else { "  <" };
            println!("  {module:<34}{w:>9}{t:>7}{pct:>11}{flag}");
        }

        let pct = if total_available > 0 {
            format!("{:.1}%", total_wrapped as f64 / total_available as f64 * 100.0)
        } else {
            "n/a".to_string()
        };
        println!("{}", "-".repeat(68));
        println!("  {:<34}{:>9}{:>7}{:>11}", "TOTAL", total_wrapped, total_available, pct);

        grand_wrapped += total_wrapped;
        grand_available += total_available;
    }

    let ws = methods.get("ZenMLWorkspaceClient").map(|v| v.len()).unwrap_or(0);
    let ad = methods.get("ZenMLAdminClient").map(|v| v.len()).unwrap_or(0);

    println!("\n{}", "=".repeat(68));
    println!("Summary");
    println!("{}", "=".repeat(68));
    println!("  Workspace route methods : {ws}");
    println!("  Admin route methods     : {ad}");
    println!("  Total route methods     : {}", ws + ad);
    if grand_available > 0 {
        let pct = grand_wrapped as f64 / grand_available as f64 * 100.0;
        println!("  Routes available (SDK)  : {grand_available}");
        println!("  Overall route coverage  : {grand_wrapped}/{grand_available} ({pct:.1}%)");
    }
    println!();
}
